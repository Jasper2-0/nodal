//! Editor scope and main entry point.
//!
//! Contains the `editor()` function which is the main entry point for rendering
//! a node editor each frame, and the `EditorScope` struct for adding nodes and links.

use dear_imgui_rs::Ui;
use crate::context::EditorContext;
use crate::interaction;
use crate::model::{GraphModel, MutableGraphModel, NodeData as ModelNodeData, LinkData as ModelLinkData};
use crate::render;
use crate::state::{LinkData, NodeData};
use crate::style::ColorStyle;
use crate::types::*;
use super::node::NodeScope;
use super::outer::OuterScope;
use super::render_all::render_all;

/// Default title bar height in pixels (one grid unit).
pub(crate) const TITLE_BAR_HEIGHT: f32 = 24.0;

/// Default attribute height in pixels (one grid unit).
pub(crate) const ATTRIBUTE_HEIGHT: f32 = 24.0;

/// Minimum node width in pixels.
pub const MIN_NODE_WIDTH: f32 = 96.0;

/// Minimum node body height (excluding title bar) in pixels.
pub(crate) const MIN_NODE_BODY: f32 = 24.0;

/// Default grid unit for snapping node sizes.
pub(crate) const GRID_UNIT: f32 = 24.0;

/// Pin area width (space for pin shape + padding on each side).
pub(crate) const PIN_AREA_WIDTH: f32 = 16.0;

/// Text padding inside node (horizontal).
pub(crate) const TEXT_PADDING: f32 = 8.0;

/// Calculates the height of a node based on its pin counts.
///
/// The height is determined by the maximum number of input or output pins,
/// ensuring both sides have enough space. Result is snapped to grid units (24px).
///
/// # Arguments
/// * `num_inputs` - Number of input pins
/// * `num_outputs` - Number of output pins
///
/// # Returns
/// Height in pixels, snapped to grid units
#[inline]
pub fn calculate_node_height(num_inputs: usize, num_outputs: usize) -> f32 {
    let max_attrs = num_inputs.max(num_outputs);
    let raw_height = TITLE_BAR_HEIGHT + (max_attrs as f32 * ATTRIBUTE_HEIGHT).max(MIN_NODE_BODY);
    snap_to_grid(raw_height)
}

/// Snaps a dimension to the nearest grid unit.
#[inline]
pub(crate) fn snap_to_grid(value: f32) -> f32 {
    (value / GRID_UNIT).ceil() * GRID_UNIT
}

/// Calculates node width from content.
///
/// Takes into account:
/// - Title text width
/// - Input label widths (left side)
/// - Output label widths (right side)
/// - Pin areas on both sides
/// - Padding
///
/// Result is snapped to grid units (24px).
///
/// # Arguments
/// * `title_width` - Measured width of title text
/// * `max_input_label_width` - Maximum width of input pin labels
/// * `max_output_label_width` - Maximum width of output pin labels
///
/// # Returns
/// Width in pixels, snapped to grid units
#[inline]
pub fn calculate_node_width(
    title_width: f32,
    max_input_label_width: f32,
    max_output_label_width: f32,
) -> f32 {
    // Title needs to fit with padding
    let title_space = title_width + TEXT_PADDING * 2.0;

    // Body needs: left pin area + left labels + gap + right labels + right pin area
    let body_space = PIN_AREA_WIDTH + max_input_label_width + TEXT_PADDING * 2.0
        + max_output_label_width + PIN_AREA_WIDTH;

    let raw_width = title_space.max(body_space).max(MIN_NODE_WIDTH);
    snap_to_grid(raw_width)
}

/// Begins a node editor and returns an [`OuterScope`] for querying events.
///
/// This is the main entry point for rendering a node editor each frame. The function:
/// 1. Initializes the canvas and captures input
/// 2. Executes your closure to build the graph
/// 3. Handles user interaction (dragging, selection, link creation)
/// 4. Renders all elements (grid, nodes, pins, links)
/// 5. Returns an [`OuterScope`] for querying events
///
/// # Parameters
///
/// - `ui`: The imgui UI context from your frame
/// - `ctx`: Your [`EditorContext`] (stores persistent state)
/// - `f`: A closure that receives an [`EditorScope`] for building the graph
///
/// # Returns
///
/// An [`OuterScope`] that provides methods to query events that occurred this frame.
///
/// # Example
///
/// ```ignore
/// // Call this each frame inside your imgui window
/// let outer = imnodes::editor(ui, &mut editor_ctx, |mut scope| {
///     // Add nodes
///     scope.add_node(node_id, |mut node| {
///         node.add_titlebar_text("My Node");
///         node.add_input(in_id, PinShape::CircleFilled, || ui.text("in"));
///         node.add_output(out_id, PinShape::CircleFilled, || ui.text("out"));
///     });
///
///     // Draw links
///     for link in &my_links {
///         scope.add_link(link.id, link.start, link.end);
///     }
/// });
///
/// // Handle events
/// if let Some(link) = outer.links_created() {
///     // User connected two pins
/// }
/// ```
///
/// # Interaction
///
/// The editor handles these interactions automatically:
/// - **Left click + drag** on node: Move node (and selection)
/// - **Left click + drag** on canvas: Box selection
/// - **Left click + drag** from pin: Create link
/// - **Middle mouse drag**: Pan canvas
/// - **Delete/Backspace**: Delete selected nodes and links
/// - **Shift + click**: Add to selection
/// - **Cmd/Ctrl + C/X/V/D**: Copy, cut, paste, duplicate
/// - **Cmd/Ctrl + Z/Y**: Undo/redo detection
pub fn editor<'a, F>(ui: &Ui, ctx: &'a mut EditorContext, f: F) -> OuterScope<'a>
where
    F: FnOnce(EditorScope),
{
    // Get canvas region
    let canvas_pos = ui.cursor_screen_pos();
    let canvas_size = ui.content_region_avail();

    // Initialize frame state
    ctx.state.begin_frame(canvas_pos, canvas_size);

    // Create invisible button to capture input
    let _id = ui.push_id("imnodes_canvas");
    ui.invisible_button("canvas", canvas_size);
    let is_canvas_hovered = ui.is_item_hovered();
    let _is_canvas_active = ui.is_item_active();

    // Execute user's node building code first (before getting draw list)
    // Pin positions are computed eagerly in NodeScope::finalize() as each node is built
    f(EditorScope { ui, ctx });

    // Handle interaction (after all nodes are submitted and pins are positioned)
    interaction::handle_interaction(ui, ctx, is_canvas_hovered);

    // Get draw list ONCE and do all rendering
    let draw_list = ui.get_window_draw_list();

    // Draw background
    let bg_color = ctx.style.get_color(ColorStyle::GridBackground);
    draw_list.add_rect_filled_multicolor(
        canvas_pos,
        [canvas_pos[0] + canvas_size[0], canvas_pos[1] + canvas_size[1]],
        bg_color, bg_color, bg_color, bg_color,
    );

    // Draw grid
    render::draw_grid(&draw_list, &ctx.style, canvas_pos, canvas_size, ctx.state.panning);

    // Render all nodes, pins, and links
    render_all(&draw_list, ui, ctx);

    OuterScope::new(ctx)
}

/// Scope for adding nodes and links to the editor.
///
/// This scope is active during the `editor()` call and provides methods
/// to construct the node graph.
pub struct EditorScope<'a> {
    pub(crate) ui: &'a Ui,
    pub(crate) ctx: &'a mut EditorContext,
}

#[allow(clippy::needless_lifetimes)]
impl<'a> EditorScope<'a> {
    /// Adds a node to the editor.
    ///
    /// # Parameters
    ///
    /// - `id`: Unique identifier for this node
    /// - `f`: Closure that receives a [`NodeScope`] for building the node's content
    ///
    /// # Example
    ///
    /// ```ignore
    /// scope.add_node(node_id, |node| {
    ///     node.add_titlebar_text("My Node");
    ///     node.add_input(in_pin, PinShape::CircleFilled, || {});
    ///     node.add_output(out_pin, PinShape::CircleFilled, || {});
    /// });
    /// ```
    pub fn add_node<F>(&mut self, id: NodeId, f: F)
    where
        F: FnOnce(&mut NodeScope),
    {
        // Ensure node data exists
        self.ctx.state.nodes.entry(id).or_insert_with(|| NodeData::new([100.0, 100.0]));

        // Set current node for attribute building
        self.ctx.state.current_node = Some(id);
        self.ctx.state.input_y_offset = TITLE_BAR_HEIGHT;
        self.ctx.state.output_y_offset = TITLE_BAR_HEIGHT;

        // Clear previous pin lists and labels
        if let Some(node) = self.ctx.state.nodes.get_mut(&id) {
            node.input_pins.clear();
            node.output_pins.clear();
            node.title_label.clear();
            node.attribute_labels.clear();
        }

        // Add to render order
        self.ctx.state.node_order.push(id);

        // Execute node content
        let mut node_scope = NodeScope::new(self.ui, self.ctx, id);
        f(&mut node_scope);

        // Finalize: compute node size from content
        node_scope.finalize();

        self.ctx.state.current_node = None;
    }

    /// Adds a link between two pins with default (bezier) style.
    ///
    /// # Parameters
    ///
    /// - `id`: Unique identifier for this link
    /// - `start_pin`: Output pin ID (source)
    /// - `end_pin`: Input pin ID (destination)
    pub fn add_link(&mut self, id: LinkId, start_pin: OutputPinId, end_pin: InputPinId) {
        self.add_link_styled(id, start_pin, end_pin, LinkStyle::default());
    }

    /// Adds a link between two pins with a specific rendering style.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Use straight lines for this connection
    /// scope.add_link_styled(link_id, out_pin, in_pin, LinkStyle::Straight);
    ///
    /// // Use step routing
    /// scope.add_link_styled(link_id, out_pin, in_pin, LinkStyle::StepHorizontal);
    /// ```
    pub fn add_link_styled(
        &mut self,
        id: LinkId,
        start_pin: OutputPinId,
        end_pin: InputPinId,
        style: LinkStyle,
    ) {
        // Store link for rendering (with style, no label)
        self.ctx.state.frame_links.push((id, start_pin, end_pin, style, None));

        // Ensure link data exists
        self.ctx.state.links.entry(id).or_insert(LinkData {
            start_pin,
            end_pin,
            color: None,
        });
    }

    /// Adds a link with a text label displayed at the midpoint.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Show type information on the link
    /// scope.add_link_labeled(link_id, out_pin, in_pin, "f32");
    /// ```
    pub fn add_link_labeled(
        &mut self,
        id: LinkId,
        start_pin: OutputPinId,
        end_pin: InputPinId,
        label: &str,
    ) {
        self.add_link_full(id, start_pin, end_pin, LinkStyle::default(), Some(label));
    }

    /// Adds a link with full control over style and label.
    ///
    /// # Example
    ///
    /// ```ignore
    /// scope.add_link_full(link_id, out_pin, in_pin, LinkStyle::Smoothstep, Some("data"));
    /// ```
    pub fn add_link_full(
        &mut self,
        id: LinkId,
        start_pin: OutputPinId,
        end_pin: InputPinId,
        style: LinkStyle,
        label: Option<&str>,
    ) {
        // Store link for rendering
        self.ctx.state.frame_links.push((id, start_pin, end_pin, style, label.map(String::from)));

        // Ensure link data exists
        self.ctx.state.links.entry(id).or_insert(LinkData {
            start_pin,
            end_pin,
            color: None,
        });
    }

    /// Adds a mini-map to the editor.
    ///
    /// The mini-map shows a scaled-down view of all nodes and links.
    ///
    /// # Parameters
    ///
    /// - `size_fraction`: Size as a fraction of the canvas (0.1 to 0.5 recommended)
    /// - `location`: Which corner to place the mini-map
    ///
    /// **Preferred**: Use [`add_mini_map()`](Self::add_mini_map) for consistency with other `add_*` methods.
    pub fn mini_map(&mut self, size_fraction: f32, location: crate::style::MiniMapLocation) {
        self.ctx.state.show_mini_map = true;
        self.ctx.state.mini_map_size_fraction = size_fraction.clamp(0.05, 0.5);
        self.ctx.state.mini_map_location = location;
    }

    /// Adds a mini-map to the editor.
    ///
    /// The mini-map shows a scaled-down view of all nodes and links.
    ///
    /// # Parameters
    ///
    /// - `size_fraction`: Size as a fraction of the canvas (0.1 to 0.5 recommended)
    /// - `location`: Which corner to place the mini-map
    #[inline]
    pub fn add_mini_map(&mut self, size_fraction: f32, location: crate::style::MiniMapLocation) {
        self.mini_map(size_fraction, location);
    }

    /// Adds a mini-map to the editor with a hover callback.
    ///
    /// The mini-map shows a scaled-down view of all nodes and links.
    /// The callback is invoked when hovering over a node in the mini-map.
    ///
    /// # Parameters
    ///
    /// - `size_fraction`: Size as a fraction of the canvas (0.1 to 0.5 recommended)
    /// - `location`: Which corner to place the mini-map
    /// - `hover_callback`: Called with the hovered node ID when hovering over a node
    ///
    /// # Example
    ///
    /// ```ignore
    /// scope.mini_map_with_callback(0.2, MiniMapLocation::BottomRight, |node_id| {
    ///     // Show tooltip or highlight the node
    ///     ui.tooltip_text(format!("Node: {:?}", node_id));
    /// });
    /// ```
    pub fn mini_map_with_callback<F>(
        &mut self,
        size_fraction: f32,
        location: crate::style::MiniMapLocation,
        hover_callback: F,
    ) where
        F: FnOnce(NodeId),
    {
        self.ctx.state.show_mini_map = true;
        self.ctx.state.mini_map_size_fraction = size_fraction.clamp(0.05, 0.5);
        self.ctx.state.mini_map_location = location;

        // If a node is being hovered in the mini-map, call the callback
        if let Some(hovered_node) = self.ctx.state.mini_map_hovered_node {
            hover_callback(hovered_node);
        }
    }

    /// Returns whether the editor canvas is currently hovered.
    ///
    /// Returns `true` if the mouse is over the canvas but not over any
    /// node, pin, or link.
    pub fn is_hovered(&self) -> bool {
        self.ctx.state.hovered_node.is_none()
            && self.ctx.state.hovered_pin.is_none()
            && self.ctx.state.hovered_link.is_none()
    }
}

/// Renders a node editor using a [`GraphModel`] for automatic node/link iteration.
///
/// This is a convenience function that eliminates the boilerplate of iterating
/// over nodes and links manually. The model's nodes and links are rendered
/// automatically before calling your closure, which can add additional elements
/// like mini-maps.
///
/// # Parameters
///
/// - `ui`: The imgui UI context from your frame
/// - `ctx`: Your [`EditorContext`] (stores persistent state)
/// - `model`: A reference to your graph model implementing [`GraphModel`]
/// - `f`: A closure for additional editor content (mini-map, etc.)
///
/// # Returns
///
/// An [`OuterScope`] that provides methods to query events that occurred this frame.
///
/// # Example
///
/// ```ignore
/// // Nodes and links are rendered automatically from the model
/// let outer = imnodes::editor_with_model(ui, &mut editor, &my_graph, |scope| {
///     scope.add_mini_map(0.15, MiniMapLocation::BottomRight);
/// });
///
/// // Handle events
/// if let Some(link) = outer.links_created() {
///     // User connected two pins - update your model
/// }
/// ```
pub fn editor_with_model<'a, M, F>(
    ui: &Ui,
    ctx: &'a mut EditorContext,
    model: &M,
    f: F,
) -> OuterScope<'a>
where
    M: GraphModel,
    F: FnOnce(&mut EditorScope),
{
    editor(ui, ctx, |mut scope| {
        // Render all nodes from the model
        for (node_id, node_data) in model.nodes() {
            render_node_from_model(&mut scope, node_id, node_data);
        }

        // Render all links from the model
        for (link_id, link_data) in model.links() {
            scope.add_link(link_id, link_data.start_pin(), link_data.end_pin());
        }

        // Call user's closure for additional content
        f(&mut scope);
    })
}

/// Renders a node editor using a [`MutableGraphModel`] with automatic event handling.
///
/// This extends [`editor_with_model`] with automatic event dispatching. When the user
/// creates or destroys links, or deletes nodes, the corresponding methods on the
/// mutable model are called automatically.
///
/// # Parameters
///
/// - `ui`: The imgui UI context from your frame
/// - `ctx`: Your [`EditorContext`] (stores persistent state)
/// - `model`: A mutable reference to your graph model implementing [`MutableGraphModel`]
/// - `f`: A closure for additional editor content (mini-map, etc.)
///
/// # Returns
///
/// An [`OuterScope`] that provides methods to query events that occurred this frame.
/// Note: Event handling is done automatically, but you can still query the events
/// for logging or additional processing.
///
/// # Example
///
/// ```ignore
/// // Nodes and links are rendered automatically, events are handled automatically
/// let outer = imnodes::editor_with_mutable_model(ui, &mut editor, &mut my_graph, |scope| {
///     scope.add_mini_map(0.15, MiniMapLocation::BottomRight);
/// });
///
/// // Events have already been dispatched to the model
/// // You can still query them for logging:
/// if outer.links_created().is_some() {
///     log::info!("Link was created and added to model");
/// }
/// ```
pub fn editor_with_mutable_model<'a, M, F>(
    ui: &Ui,
    ctx: &'a mut EditorContext,
    model: &mut M,
    f: F,
) -> OuterScope<'a>
where
    M: MutableGraphModel,
    F: FnOnce(&mut EditorScope),
{
    // First, render the editor with the current model state
    let outer = editor(ui, ctx, |mut scope| {
        // Render all nodes from the model
        for (node_id, node_data) in model.nodes() {
            render_node_from_model(&mut scope, node_id, node_data);
        }

        // Render all links from the model
        for (link_id, link_data) in model.links() {
            scope.add_link(link_id, link_data.start_pin(), link_data.end_pin());
        }

        // Call user's closure for additional content
        f(&mut scope);
    });

    // Handle events by dispatching to the mutable model
    // Note: We need to handle events after the editor call returns,
    // using the OuterScope's query methods.

    // Link creation
    if let Some(link) = outer.links_created() {
        let _ = model.on_link_created(link.start_pin, link.end_pin);
    }

    // Link destruction
    for link_id in outer.get_destroyed_links() {
        model.on_link_destroyed(*link_id);
    }

    // Node destruction
    for node_id in outer.get_destroyed_nodes() {
        model.on_node_destroyed(*node_id);
    }

    outer
}

/// Helper function to render a single node from model data.
fn render_node_from_model<N: ModelNodeData>(scope: &mut EditorScope, node_id: NodeId, node_data: &N) {
    scope.add_node(node_id, |node_scope| {
        // Add titlebar
        node_scope.add_titlebar_text(node_data.title());

        // Add input pins
        for i in 0..node_data.input_count() {
            if let Some(pin_info) = node_data.input(i) {
                let pin_id = InputPinId::new(pin_info.id);
                node_scope.add_input_text(pin_id, pin_info.shape, &pin_info.label);
            }
        }

        // Add output pins
        for i in 0..node_data.output_count() {
            if let Some(pin_info) = node_data.output(i) {
                let pin_id = OutputPinId::new(pin_info.id);
                node_scope.add_output_text(pin_id, pin_info.shape, &pin_info.label);
            }
        }
    });
}
