//! Node scope for building individual nodes.
//!
//! The `NodeScope` provides methods for adding content to a node, including:
//! - Title bar
//! - Input pins (stacked vertically on the left side)
//! - Output pins (stacked vertically on the right side)
//! - Static attributes (non-connectable content)

use dear_imgui_rs::Ui;
use crate::context::EditorContext;
use crate::state::PinData;
use crate::style::PinShape;
use crate::types::*;
use super::editor::{
    ATTRIBUTE_HEIGHT, calculate_node_height, calculate_node_width,
};

/// Minimum label width to prevent node jitter when values change.
///
/// Without this, a node would resize when a label changes from "0.15" to "-0.15"
/// (gaining a minus sign). This minimum ensures labels like "-00.00" always fit,
/// preventing visual instability.
const MIN_LABEL_WIDTH: f32 = 32.0;

/// Scope for building a single node's content.
///
/// Obtained from [`EditorScope::add_node`](super::EditorScope::add_node).
/// Use this to add pins, title, and content to a node.
///
/// When the scope is dropped, the node's size is computed from its content.
pub struct NodeScope<'a> {
    ui: &'a Ui,
    ctx: &'a mut EditorContext,
    node_id: NodeId,
    /// Measured title text width.
    title_width: f32,
    /// Maximum measured input label width.
    max_input_width: f32,
    /// Maximum measured output label width.
    max_output_width: f32,
}

impl<'a> NodeScope<'a> {
    /// Creates a new NodeScope.
    pub(crate) fn new(ui: &'a Ui, ctx: &'a mut EditorContext, node_id: NodeId) -> Self {
        Self {
            ui,
            ctx,
            node_id,
            title_width: 0.0,
            max_input_width: 0.0,
            max_output_width: 0.0,
        }
    }

    /// Measures text width using imgui.
    fn measure_text(&self, text: &str) -> f32 {
        let font_size = self.ui.current_font_size();
        self.ui.current_font().calc_text_size(font_size, f32::MAX, f32::MAX, text)[0]
    }

    /// Finalizes the node by computing its size and pin positions.
    ///
    /// This is called automatically when the node closure exits. It:
    /// 1. Computes the node's width and height from its content
    /// 2. Calculates screen positions for all pins on this node
    ///
    /// Pin positions are computed eagerly here (rather than in a separate pass)
    /// to ensure they're always valid before interaction handling.
    pub(crate) fn finalize(self) {
        let num_inputs = self.ctx.state.nodes.get(&self.node_id)
            .map(|n| n.input_pins.len())
            .unwrap_or(0);
        let num_outputs = self.ctx.state.nodes.get(&self.node_id)
            .map(|n| n.output_pins.len())
            .unwrap_or(0);

        let width = calculate_node_width(
            self.title_width,
            self.max_input_width,
            self.max_output_width,
        );
        let height = calculate_node_height(num_inputs, num_outputs);

        // Store computed size and get info needed for pin positions
        let (origin, input_pins, output_pins) = {
            if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
                node.computed_size = Some([width, height]);
                (node.origin, node.input_pins.clone(), node.output_pins.clone())
            } else {
                return;
            }
        };

        // Calculate screen position after releasing the mutable borrow
        let screen_pos = self.ctx.state.grid_to_screen(origin);

        // Update input pin positions (left side)
        for (i, pin_id) in input_pins.iter().enumerate() {
            if let Some(pin) = self.ctx.state.pins.get_mut(&(*pin_id).into()) {
                pin.pos = [
                    screen_pos[0],
                    screen_pos[1] + ATTRIBUTE_HEIGHT + (i as f32 + 0.5) * ATTRIBUTE_HEIGHT,
                ];
            }
        }
        // Update output pin positions (right side)
        for (i, pin_id) in output_pins.iter().enumerate() {
            if let Some(pin) = self.ctx.state.pins.get_mut(&(*pin_id).into()) {
                pin.pos = [
                    screen_pos[0] + width,
                    screen_pos[1] + ATTRIBUTE_HEIGHT + (i as f32 + 0.5) * ATTRIBUTE_HEIGHT,
                ];
            }
        }

        #[cfg(debug_assertions)]
        {
            self.ctx.state.mark_pins_valid();
        }
    }

    /// Adds a title bar to the node with custom content.
    ///
    /// The title bar is always at the top of the node.
    ///
    /// **Note**: Custom content from the closure is NOT measured for layout.
    /// Use [`set_titlebar()`](Self::set_titlebar) for the simple case.
    ///
    /// **Preferred**: Use [`add_titlebar_custom()`](Self::add_titlebar_custom) for clarity.
    pub fn add_titlebar<F>(&mut self, f: F)
    where
        F: FnOnce(),
    {
        // Title bar is implicitly at the top
        // Execute the content (for any side effects)
        f();
    }

    /// Adds a title bar to the node with custom content.
    ///
    /// The title bar is always at the top of the node.
    ///
    /// **Note**: Custom content from the closure is NOT measured for layout.
    /// Use [`set_titlebar()`](Self::set_titlebar) for the simple case.
    #[inline]
    pub fn add_titlebar_custom<F>(&mut self, f: F)
    where
        F: FnOnce(),
    {
        self.add_titlebar(f);
    }

    /// Adds a title bar with a simple text label.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_titlebar_text("My Node");
    /// ```
    ///
    /// **Preferred**: Use [`set_titlebar()`](Self::set_titlebar) for clarity.
    pub fn add_titlebar_text(&mut self, label: &str) {
        // Measure title text width
        self.title_width = self.measure_text(label);

        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.title_label = label.to_string();
        }
    }

    /// Sets the title bar text for the node.
    ///
    /// This is the preferred way to set a simple text title.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.set_titlebar("My Node");
    /// ```
    #[inline]
    pub fn set_titlebar(&mut self, label: &str) {
        self.add_titlebar_text(label);
    }

    //=========================================================================
    // Standard Pin Methods (Auto positioning)
    //=========================================================================

    /// Adds an input pin (left side) with associated UI content.
    ///
    /// Input pins are stacked vertically on the left edge of the node.
    ///
    /// # Parameters
    ///
    /// - `id`: Unique identifier for this pin
    /// - `shape`: Visual shape of the pin
    /// - `f`: Closure for any additional UI content
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_input(input_id, PinShape::CircleFilled, || {
    ///     ui.text("Value");
    /// });
    /// ```
    pub fn add_input<F>(&mut self, id: InputPinId, shape: PinShape, f: F)
    where
        F: FnOnce(),
    {
        self.add_attribute(id.into(), true, shape, f);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.input_pins.push(id);
        }
    }

    /// Adds an input pin with a simple text label.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_input_text(input_id, PinShape::CircleFilled, "Value");
    /// ```
    pub fn add_input_text(&mut self, id: InputPinId, shape: PinShape, label: &str) {
        self.add_attribute_with_label(id.into(), true, shape, label);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.input_pins.push(id);
        }
    }

    /// Adds an output pin (right side) with associated UI content.
    ///
    /// Output pins are stacked vertically on the right edge of the node.
    ///
    /// # Parameters
    ///
    /// - `id`: Unique identifier for this pin
    /// - `shape`: Visual shape of the pin
    /// - `f`: Closure for any additional UI content
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_output(output_id, PinShape::TriangleFilled, || {
    ///     ui.text("Result");
    /// });
    /// ```
    pub fn add_output<F>(&mut self, id: OutputPinId, shape: PinShape, f: F)
    where
        F: FnOnce(),
    {
        self.add_attribute(id.into(), false, shape, f);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.output_pins.push(id);
        }
    }

    /// Adds an output pin with a simple text label.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_output_text(output_id, PinShape::TriangleFilled, "Result");
    /// ```
    pub fn add_output_text(&mut self, id: OutputPinId, shape: PinShape, label: &str) {
        self.add_attribute_with_label(id.into(), false, shape, label);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.output_pins.push(id);
        }
    }

    //=========================================================================
    // Unlabeled Pin Methods
    //=========================================================================

    /// Adds an input pin without a label.
    ///
    /// This creates a connectable pin on the left side without displaying
    /// any text. Useful for nodes where the pin's purpose is clear from context
    /// or when you want minimal visual clutter.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // A "pass-through" node with no visible labels
    /// node.add_input_unlabeled(in_id, PinShape::CircleFilled);
    /// node.add_output_unlabeled(out_id, PinShape::CircleFilled);
    /// ```
    pub fn add_input_unlabeled(&mut self, id: InputPinId, shape: PinShape) {
        self.add_attribute_core(id.into(), true, shape, None);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.input_pins.push(id);
        }
    }

    /// Adds an output pin without a label.
    ///
    /// This creates a connectable pin on the right side without displaying
    /// any text. Useful for nodes where the pin's purpose is clear from context.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_output_unlabeled(out_id, PinShape::TriangleFilled);
    /// ```
    pub fn add_output_unlabeled(&mut self, id: OutputPinId, shape: PinShape) {
        self.add_attribute_core(id.into(), false, shape, None);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.output_pins.push(id);
        }
    }

    //=========================================================================
    // Content-Based Pin Methods
    //=========================================================================

    /// Adds an input pin with custom imgui content instead of a simple label.
    ///
    /// This allows you to render widgets (sliders, color pickers, etc.) next to
    /// the pin. The content is rendered but **not measured for layout** - consider
    /// using fixed-width widgets or `add_input_text` for consistent sizing.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_input_with_content(val_id, PinShape::CircleFilled, || {
    ///     ui.set_next_item_width(80.0);
    ///     ui.slider("##val", 0.0, 1.0, &mut value);
    /// });
    /// ```
    pub fn add_input_with_content<F>(&mut self, id: InputPinId, shape: PinShape, f: F)
    where
        F: FnOnce(),
    {
        self.add_attribute(id.into(), true, shape, f);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.input_pins.push(id);
        }
    }

    /// Adds an output pin with custom imgui content instead of a simple label.
    ///
    /// This allows you to render widgets (value displays, mini previews, etc.)
    /// next to the pin. The content is rendered but **not measured for layout**.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_output_with_content(result_id, PinShape::TriangleFilled, || {
    ///     ui.text(format!("{:.2}", computed_value));
    /// });
    /// ```
    pub fn add_output_with_content<F>(&mut self, id: OutputPinId, shape: PinShape, f: F)
    where
        F: FnOnce(),
    {
        self.add_attribute(id.into(), false, shape, f);

        // Register pin with node
        if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
            node.output_pins.push(id);
        }
    }

    /// Adds a static attribute (no pin) with UI content.
    ///
    /// Static attributes are content rows that don't have connection pins.
    /// They take up vertical space but can't be connected.
    ///
    /// # Example
    ///
    /// ```ignore
    /// node.add_static_attribute(attr_id, || {
    ///     ui.slider("Value", 0.0, 100.0, &mut value);
    /// });
    /// ```
    pub fn add_static_attribute<F>(&mut self, id: AttributeId, f: F)
    where
        F: FnOnce(),
    {
        // Just track the attribute position - advances both offsets
        let _ = id;
        f();
        self.ctx.state.input_y_offset += ATTRIBUTE_HEIGHT;
        self.ctx.state.output_y_offset += ATTRIBUTE_HEIGHT;
    }

    //=========================================================================
    // Internal Helpers
    //=========================================================================

    /// Core method for adding an attribute (pin) with optional label.
    fn add_attribute_core(&mut self, id: PinId, is_input: bool, shape: PinShape, label: Option<&str>) {
        // Measure and track label width (with minimum to prevent jitter)
        if let Some(label_text) = label {
            let label_width = self.measure_text(label_text).max(MIN_LABEL_WIDTH);
            if is_input {
                self.max_input_width = self.max_input_width.max(label_width);
            } else {
                self.max_output_width = self.max_output_width.max(label_width);
            }

            // Store label in node data with alignment and width info
            if let Some(node) = self.ctx.state.nodes.get_mut(&self.node_id) {
                node.attribute_labels.push((label_text.to_string(), is_input, label_width));
            }
        }

        // Advance the appropriate Y offset (used for pin index tracking)
        if is_input {
            self.ctx.state.input_y_offset += ATTRIBUTE_HEIGHT;
        } else {
            self.ctx.state.output_y_offset += ATTRIBUTE_HEIGHT;
        }

        // Store pin with placeholder position (actual position computed in finalize())
        self.ctx.state.pins.insert(id, PinData {
            node_id: self.node_id,
            is_input,
            shape,
            pos: [0.0, 0.0], // Updated in finalize() after node size is known
            color: None,
        });
    }

    fn add_attribute_with_label(&mut self, id: PinId, is_input: bool, shape: PinShape, label: &str) {
        self.add_attribute_core(id, is_input, shape, Some(label));
    }

    fn add_attribute<F>(&mut self, id: PinId, is_input: bool, shape: PinShape, f: F)
    where
        F: FnOnce(),
    {
        self.add_attribute_core(id, is_input, shape, None);
        // Execute attribute content (for side effects like custom ImGui widgets)
        f();
    }
}
