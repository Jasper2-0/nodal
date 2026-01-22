//! Context management for the node editor.
//!
//! This module provides the context types that manage editor state and configuration.
//! The architecture mirrors the original imnodes library with two context levels:
//!
//! # Context Hierarchy
//!
//! - [`Context`]: Global context (one per application)
//! - [`EditorContext`]: Per-editor context (one per node editor widget)
//!
//! # Usage Pattern
//!
//! ```ignore
//! // At application startup
//! let imnodes_ctx = imnodes::Context::new();
//! let mut editor = imnodes_ctx.create_editor();
//!
//! // Configure input handling
//! let io = editor.get_io();
//! io.emulate_three_button_mouse = true;  // For laptops
//!
//! // Customize appearance
//! let style = editor.get_style();
//! *style = Style::dark();
//! ```
//!
//! # Multiple Editors
//!
//! Each [`EditorContext`] maintains independent state, so you can have multiple
//! node editor widgets in your application, each with their own panning, selection,
//! and styling.

use crate::debug::DebugOptions;
use crate::error::Result;
use crate::state::EditorState;
use crate::style::Style;
use crate::types::*;

/// IO configuration for the node editor.
///
/// Controls input behavior such as modifier keys for multi-select and mouse button
/// emulation. Access via [`EditorContext::get_io`].
///
/// # Example
///
/// ```ignore
/// let io = editor.get_io();
///
/// // Enable middle mouse emulation for laptops (Alt + Left Click = Pan)
/// io.emulate_three_button_mouse = true;
///
/// // Change multi-select from Shift to Ctrl
/// io.multi_select_modifier = ModifierKey::Ctrl;
/// ```
///
/// # Default Configuration
///
/// | Setting | Default | Description |
/// |---------|---------|-------------|
/// | `multi_select_modifier` | Shift | Key to hold for adding to selection |
/// | `link_detach_modifier` | Ctrl | Key to hold when detaching links |
/// | `emulate_three_button_mouse` | false | Alt+Left Click emulates middle mouse |
/// | `scroll_to_pan` | true | Scroll wheel / trackpad pans the canvas |
/// | `space_to_pan` | true | Space + Left drag pans the canvas |
/// | `scroll_pan_speed` | 8.0 | Scroll sensitivity multiplier |
/// | `bounded_panning` | true | Constrain panning to keep nodes visible |
/// | `pan_bounds_margin` | 0.25 | Max viewport offset from content center (fraction of canvas) |
#[derive(Debug, Clone)]
pub struct IO {
    /// Modifier key for multi-select (default: Shift).
    ///
    /// When held while clicking a node or link, the item is added to the
    /// current selection instead of replacing it.
    pub multi_select_modifier: ModifierKey,

    /// Modifier key for link detachment (default: Ctrl).
    ///
    /// When held while clicking a connected pin, the link is detached
    /// and can be reconnected elsewhere.
    pub link_detach_modifier: ModifierKey,

    /// Whether link detachment with modifier click is enabled.
    ///
    /// Set to `false` to disable the ability to detach links by
    /// modifier-clicking on pins.
    pub link_detach_with_modifier_click: bool,

    /// Emulate middle mouse button using Alt+Left click for panning.
    ///
    /// Enable this for laptops or devices without a middle mouse button.
    /// When enabled, holding Alt and left-clicking allows canvas panning.
    pub emulate_three_button_mouse: bool,

    /// The modifier key used to emulate middle mouse (default: Alt).
    ///
    /// Only used when `emulate_three_button_mouse` is `true`.
    pub alt_mouse_button: ModifierKey,

    /// Enable panning via scroll wheel / trackpad two-finger scroll.
    ///
    /// When enabled, scrolling (or two-finger swiping on a trackpad) will
    /// pan the canvas. This is especially useful on macOS with trackpads.
    ///
    /// Default: `true`
    pub scroll_to_pan: bool,

    /// Enable panning via holding Space + Left mouse drag.
    ///
    /// When enabled, holding the spacebar and dragging with the left mouse
    /// button will pan the canvas. This is a common convention in design tools.
    ///
    /// Default: `true`
    pub space_to_pan: bool,

    /// Scroll sensitivity multiplier for panning.
    ///
    /// Higher values make scrolling pan faster. The scroll delta is multiplied
    /// by this value to determine the panning amount.
    ///
    /// Default: `8.0`
    pub scroll_pan_speed: f32,

    /// Enable bounded panning to prevent getting lost.
    ///
    /// When enabled, panning is constrained so that nodes remain visible
    /// within the canvas. Uses `pan_bounds_margin` to add extra space.
    ///
    /// Default: `true`
    pub bounded_panning: bool,

    /// Maximum viewport offset from content center for bounded panning.
    ///
    /// Expressed as a fraction of the canvas size. A value of 0.25 means
    /// the viewport center can move up to 25% of the canvas width/height
    /// away from the content center.
    /// Only used when `bounded_panning` is `true`.
    ///
    /// Default: `0.25`
    pub pan_bounds_margin: f32,
}

impl Default for IO {
    fn default() -> Self {
        Self {
            multi_select_modifier: ModifierKey::Shift,
            link_detach_modifier: ModifierKey::Ctrl,
            link_detach_with_modifier_click: true,
            emulate_three_button_mouse: false,
            alt_mouse_button: ModifierKey::Alt,
            scroll_to_pan: true,
            space_to_pan: true,
            scroll_pan_speed: 8.0,
            bounded_panning: true,
            pan_bounds_margin: 0.25,
        }
    }
}

/// Modifier keys for input configuration.
///
/// Used with [`IO`] to configure which keyboard modifiers trigger
/// special behaviors like multi-select or panning.
///
/// # Platform Notes
///
/// - `Ctrl` maps to Command on macOS
/// - `Alt` maps to Option on macOS
/// - `Super` is the Windows key or Command on macOS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifierKey {
    /// No modifier required (action always triggers).
    None,
    /// Ctrl key (Command on macOS).
    Ctrl,
    /// Shift key.
    Shift,
    /// Alt key (Option on macOS).
    Alt,
    /// Super/Windows/Command key.
    Super,
}

/// Attribute flags that modify pin/attribute behavior.
///
/// Push these flags before creating attributes to modify their behavior.
/// Use [`EditorContext::push_attribute_flag`] and [`EditorContext::pop_attribute_flag`].
///
/// # Example
///
/// ```ignore
/// // Make the next pin detachable with drag-click
/// editor.push_attribute_flag(AttributeFlags::EnableLinkDetachWithDragClick);
/// node.add_input(pin_id, PinShape::Circle, || ui.text("in"));
/// editor.pop_attribute_flag();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttributeFlags {
    /// No special behavior (default).
    #[default]
    None,
    /// Allows links to be detached by clicking and dragging from this pin.
    EnableLinkDetachWithDragClick,
    /// Automatically creates links when hovering over compatible pins.
    EnableLinkCreationOnSnap,
}

/// Global context for nodal.
///
/// The `Context` is the top-level container for the node editor library.
/// Create one instance at application startup and use it to create
/// [`EditorContext`] instances for each node editor widget.
///
/// # Lifetime
///
/// The `Context` should live for the duration of your application, similar
/// to how `imgui::Context` is managed.
///
/// # Example
///
/// ```ignore
/// // One-time setup at application start
/// let imnodes_ctx = imnodes::Context::new();
///
/// // Create editors as needed
/// let mut graph_editor = imnodes_ctx.create_editor();
/// let mut material_editor = imnodes_ctx.create_editor();
/// ```
#[derive(Debug)]
pub struct Context {
    _private: (),
}

impl Context {
    /// Creates a new global context.
    ///
    /// Call this once at application startup, typically alongside your
    /// `imgui::Context` initialization.
    ///
    /// # Returns
    ///
    /// A new `Context` instance.
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Creates a new editor context for a single node editor instance.
    ///
    /// Each editor context maintains its own state (panning, selection, nodes)
    /// and can be styled independently.
    ///
    /// # Returns
    ///
    /// A new [`EditorContext`] ready for use.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let ctx = imnodes::Context::new();
    /// let mut editor = ctx.create_editor();
    ///
    /// // Configure the editor
    /// editor.get_io().emulate_three_button_mouse = true;
    /// ```
    pub fn create_editor(&self) -> EditorContext {
        EditorContext::new()
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

/// Callback type for connection validation.
pub type ConnectionValidator =
    Box<dyn Fn(OutputPinId, InputPinId) -> crate::types::ConnectionResult>;

/// Context for a single node editor instance.
///
/// The `EditorContext` is the main interface for interacting with a node editor.
/// Each editor widget in your application should have its own `EditorContext` to
/// maintain independent state.
///
/// # Overview
///
/// The `EditorContext` manages:
/// - Node positions and persistent state
/// - User selection (nodes and links)
/// - Panning offset
/// - Style and IO configuration
/// - State serialization for save/load
///
/// # Creating an Editor
///
/// ```ignore
/// let ctx = imnodes::Context::new();
/// let mut editor = ctx.create_editor();
/// ```
///
/// # Rendering
///
/// Pass the `EditorContext` to the [`editor`] function each frame:
///
/// ```ignore
/// let outer = imnodes::editor(ui, &mut editor, |mut scope| {
///     // Build your node graph here
/// });
/// ```
///
/// # Configuration
///
/// Access configuration through these methods:
/// - [`get_io`](Self::get_io) - Input configuration (modifier keys, mouse emulation)
/// - [`get_style`](Self::get_style) - Visual styling (colors, dimensions)
///
/// # State Management
///
/// Query and modify editor state:
/// - [`get_node_position`](Self::get_node_position) / [`set_node_position`](Self::set_node_position)
/// - [`get_panning`](Self::get_panning) / [`set_panning`](Self::set_panning)
/// - [`select_node`](Self::select_node) / [`clear_node_selection`](Self::clear_node_selection)
/// - [`save_to_ini_string`](Self::save_to_ini_string) / [`load_from_ini_string`](Self::load_from_ini_string)
///
/// [`editor`]: crate::editor
pub struct EditorContext {
    /// Internal editor state (nodes, pins, links, selection).
    ///
    /// This field is public for advanced usage and testing. Most users should
    /// interact through the scope-based API instead.
    pub state: EditorState,
    /// Visual styling configuration.
    pub(crate) style: Style,
    /// Input/output configuration.
    pub(crate) io: IO,
    /// Stack for temporary color overrides (push/pop pattern).
    pub(crate) color_stack: Vec<(crate::style::ColorStyle, Color)>,
    /// Stack for temporary style variable overrides.
    pub(crate) style_var_stack: Vec<(crate::style::StyleVar, f32)>,
    /// Stack for temporary attribute flag overrides.
    pub(crate) attribute_flags_stack: Vec<AttributeFlags>,
    /// Current attribute flags (top of stack or default).
    pub(crate) current_attribute_flags: AttributeFlags,
    /// Optional connection validator callback.
    pub(crate) connection_validator: Option<ConnectionValidator>,
    /// Debug visualization options.
    pub debug: DebugOptions,
}

impl EditorContext {
    /// Creates a new editor context with default settings.
    ///
    /// The editor starts with:
    /// - Default dark theme styling
    /// - Standard input configuration
    /// - No nodes, links, or selection
    /// - Centered panning at `[50, 50]`
    ///
    /// # Returns
    ///
    /// A new `EditorContext` ready for use.
    pub fn new() -> Self {
        Self {
            state: EditorState::new(),
            style: Style::default(),
            io: IO::default(),
            color_stack: Vec::new(),
            style_var_stack: Vec::new(),
            attribute_flags_stack: Vec::new(),
            current_attribute_flags: AttributeFlags::default(),
            connection_validator: None,
            debug: DebugOptions::default(),
        }
    }

    /// Returns a mutable reference to the IO configuration.
    ///
    /// Use this to configure input behavior such as modifier keys.
    ///
    /// # Example
    /// ```ignore
    /// let io = editor.get_io();
    /// io.emulate_three_button_mouse = true;
    /// io.multi_select_modifier = ModifierKey::Ctrl;
    /// ```
    pub fn get_io(&mut self) -> &mut IO {
        &mut self.io
    }

    /// Returns a reference to the IO configuration.
    pub fn io(&self) -> &IO {
        &self.io
    }

    /// Creates a new identifier generator for this editor.
    pub fn new_identifier_generator(&self) -> IdentifierGenerator {
        IdentifierGenerator::new()
    }

    /// Returns a mutable reference to the style.
    pub fn get_style(&mut self) -> &mut Style {
        &mut self.style
    }

    /// Gets the current panning offset.
    pub fn get_panning(&self) -> Vec2 {
        self.state.panning
    }

    /// Resets panning to the origin.
    pub fn reset_panning(&mut self) {
        self.state.panning = [0.0, 0.0];
    }

    /// Sets the panning offset.
    pub fn set_panning(&mut self, panning: Vec2) {
        self.state.panning = panning;
    }

    /// Pushes a color style override.
    pub fn push_color_style(&mut self, var: crate::style::ColorStyle, color: Color) {
        let old = self.style.get_color(var);
        self.color_stack.push((var, old));
        self.style.set_color(var, color);
    }

    /// Pops the most recent color style override.
    pub fn pop_color_style(&mut self) {
        if let Some((var, color)) = self.color_stack.pop() {
            self.style.set_color(var, color);
        }
    }

    /// Gets a node's position in the specified coordinate system.
    ///
    /// Note: For `ScreenSpace`, this uses the canvas origin from the most recent
    /// frame. If called before the first frame, it will return the same as `EditorSpace`.
    pub fn get_node_position(&self, node_id: NodeId, coord: CoordinateSystem) -> Option<Vec2> {
        self.state.nodes.get(&node_id).map(|node| {
            match coord {
                CoordinateSystem::GridSpace => node.origin,
                CoordinateSystem::EditorSpace => {
                    [
                        node.origin[0] + self.state.panning[0],
                        node.origin[1] + self.state.panning[1],
                    ]
                }
                CoordinateSystem::ScreenSpace => {
                    // Convert grid -> editor -> screen
                    self.state.grid_to_screen(node.origin)
                }
            }
        })
    }

    /// Gets a node's computed size (width, height).
    ///
    /// Returns `None` if the node hasn't been rendered yet this frame,
    /// or falls back to a default size if the computed size isn't available.
    pub fn get_node_size(&self, node_id: NodeId) -> Option<Vec2> {
        self.state
            .nodes
            .get(&node_id)
            .map(|node| node.computed_size.unwrap_or([120.0, 60.0]))
    }

    /// Sets a node's position in the specified coordinate system.
    ///
    /// Note: For `ScreenSpace`, this uses the canvas origin from the most recent
    /// frame. If called before the first frame, it will behave the same as `EditorSpace`.
    pub fn set_node_position(&mut self, node_id: NodeId, pos: Vec2, coord: CoordinateSystem) {
        let grid_pos = match coord {
            CoordinateSystem::GridSpace => pos,
            CoordinateSystem::EditorSpace => {
                [
                    pos[0] - self.state.panning[0],
                    pos[1] - self.state.panning[1],
                ]
            }
            CoordinateSystem::ScreenSpace => {
                // Convert screen -> grid
                self.state.screen_to_grid(pos)
            }
        };

        if let Some(node) = self.state.nodes.get_mut(&node_id) {
            node.origin = grid_pos;
        } else {
            // Node doesn't exist yet - create placeholder
            self.state.nodes.insert(node_id, crate::state::NodeData {
                origin: grid_pos,
                ..Default::default()
            });
        }
    }

    /// Clears all node selections.
    pub fn clear_node_selection(&mut self) {
        self.state.selected_nodes.clear();
    }

    /// Clears all link selections.
    pub fn clear_link_selection(&mut self) {
        self.state.selected_links.clear();
    }

    /// Selects a node.
    pub fn select_node(&mut self, node_id: NodeId) {
        if !self.state.selected_nodes.contains(&node_id) {
            self.state.selected_nodes.push(node_id);
        }
    }

    /// Deselects a specific node.
    pub fn deselect_node(&mut self, node_id: NodeId) {
        self.state.selected_nodes.retain(|&id| id != node_id);
    }

    /// Checks if a node is selected.
    pub fn is_node_selected(&self, node_id: NodeId) -> bool {
        self.state.selected_nodes.contains(&node_id)
    }

    /// Returns the number of selected nodes.
    pub fn num_selected_nodes(&self) -> usize {
        self.state.selected_nodes.len()
    }

    /// Returns the selected node IDs.
    pub fn get_selected_nodes(&self) -> &[NodeId] {
        &self.state.selected_nodes
    }

    /// Selects a link.
    pub fn select_link(&mut self, link_id: LinkId) {
        if !self.state.selected_links.contains(&link_id) {
            self.state.selected_links.push(link_id);
        }
    }

    /// Deselects a specific link.
    pub fn deselect_link(&mut self, link_id: LinkId) {
        self.state.selected_links.retain(|&id| id != link_id);
    }

    /// Checks if a link is selected.
    pub fn is_link_selected(&self, link_id: LinkId) -> bool {
        self.state.selected_links.contains(&link_id)
    }

    /// Returns the number of selected links.
    pub fn num_selected_links(&self) -> usize {
        self.state.selected_links.len()
    }

    /// Returns the selected link IDs.
    pub fn get_selected_links(&self) -> &[LinkId] {
        &self.state.selected_links
    }

    /// Snaps a position to the grid if snapping is enabled.
    ///
    /// Uses the configured `grid_spacing` and `snap_threshold`.
    /// If `snap_threshold` is 0 or negative, always snaps.
    /// Otherwise, only snaps when within the threshold distance.
    pub fn snap_position(&self, pos: Vec2) -> Vec2 {
        if !self.style.flags.grid_snapping {
            return pos;
        }

        let grid = self.style.grid_spacing;
        let threshold = self.style.snap_threshold;

        let snap = |v: f32| {
            let rounded = (v / grid).round() * grid;
            if threshold <= 0.0 || (v - rounded).abs() < threshold {
                rounded
            } else {
                v
            }
        };

        [snap(pos[0]), snap(pos[1])]
    }

    /// Snaps a node's position to the grid.
    pub fn snap_node_to_grid(&mut self, node_id: NodeId) {
        let grid = self.style.grid_spacing;
        if let Some(node) = self.state.nodes.get_mut(&node_id) {
            node.origin[0] = (node.origin[0] / grid).round() * grid;
            node.origin[1] = (node.origin[1] / grid).round() * grid;
        }
    }

    /// Snaps all nodes to the grid.
    pub fn snap_all_nodes_to_grid(&mut self) {
        let grid = self.style.grid_spacing;
        let node_ids: Vec<_> = self.state.nodes.keys().copied().collect();
        for node_id in node_ids {
            if let Some(node) = self.state.nodes.get_mut(&node_id) {
                node.origin[0] = (node.origin[0] / grid).round() * grid;
                node.origin[1] = (node.origin[1] / grid).round() * grid;
            }
        }
    }

    /// Snaps all selected nodes to the grid.
    pub fn snap_selected_nodes_to_grid(&mut self) {
        let grid = self.style.grid_spacing;
        let selected = self.state.selected_nodes.clone();
        for node_id in selected {
            if let Some(node) = self.state.nodes.get_mut(&node_id) {
                node.origin[0] = (node.origin[0] / grid).round() * grid;
                node.origin[1] = (node.origin[1] / grid).round() * grid;
            }
        }
    }

    /// Saves the editor state to an INI-format string.
    ///
    /// The saved state includes:
    /// - Panning offset
    /// - Node positions
    ///
    /// # Example
    /// ```ignore
    /// let ini = editor.save_to_ini_string();
    /// // ... later ...
    /// editor.load_from_ini_string(&ini);
    /// ```
    pub fn save_to_ini_string(&self) -> String {
        crate::serialize::save_to_ini_string(&self.state)
    }

    /// Loads editor state from an INI-format string.
    ///
    /// Returns `true` if parsing succeeded, `false` otherwise.
    /// On failure, the editor state is unchanged.
    pub fn load_from_ini_string(&mut self, ini: &str) -> bool {
        crate::serialize::load_from_ini_string(&mut self.state, ini)
    }

    /// Saves the editor state to a file.
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Io`] if the file cannot be created or written.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if let Err(e) = editor.save_to_ini_file(std::path::Path::new("state.ini")) {
    ///     eprintln!("Failed to save: {}", e);
    /// }
    /// ```
    pub fn save_to_ini_file(&self, path: &std::path::Path) -> Result<()> {
        let ini = self.save_to_ini_string();
        std::fs::write(path, ini)?;
        Ok(())
    }

    /// Loads editor state from a file (lenient mode).
    ///
    /// This uses lenient parsing which silently skips invalid lines.
    /// For strict parsing with error reporting, use [`load_from_ini_file_strict`](Self::load_from_ini_file_strict).
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Io`] if the file cannot be read.
    ///
    /// # Returns
    ///
    /// Returns `Ok(true)` on success. The boolean is kept for backward compatibility
    /// but will always be `true` if no I/O error occurs.
    pub fn load_from_ini_file(&mut self, path: &std::path::Path) -> Result<bool> {
        let ini = std::fs::read_to_string(path)?;
        Ok(self.load_from_ini_string(&ini))
    }

    /// Loads editor state from a file (strict mode).
    ///
    /// Unlike [`load_from_ini_file`](Self::load_from_ini_file), this returns an error
    /// if the file contains invalid syntax or malformed data.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The file cannot be read ([`Error::Io`])
    /// - The INI format is invalid ([`Error::Parse`])
    ///
    /// # Example
    ///
    /// ```ignore
    /// match editor.load_from_ini_file_strict(std::path::Path::new("state.ini")) {
    ///     Ok(()) => println!("State loaded successfully"),
    ///     Err(Error::Io(e)) => eprintln!("File error: {}", e),
    ///     Err(Error::Parse(e)) => eprintln!("Parse error at line {}: {}", e.line, e.message),
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn load_from_ini_file_strict(&mut self, path: &std::path::Path) -> Result<()> {
        let ini = std::fs::read_to_string(path)?;
        self.load_from_ini_string_strict(&ini)
    }

    /// Loads editor state from an INI-format string (strict mode).
    ///
    /// # Errors
    ///
    /// Returns an [`Error::Parse`] if the INI format is invalid.
    pub fn load_from_ini_string_strict(&mut self, ini: &str) -> Result<()> {
        crate::serialize::load_from_ini_string_strict(&mut self.state, ini)
    }

    /// Gets the dimensions of a node.
    ///
    /// Returns the width and height of the node's bounding box,
    /// or `None` if the node doesn't exist.
    ///
    /// Note: This returns an approximate size based on the number of
    /// pins/attributes.
    pub fn get_node_dimensions(&self, node_id: NodeId) -> Option<Vec2> {
        self.state.nodes.get(&node_id).map(|_node| {
            // Count pins for this node (inputs and outputs separately)
            let num_inputs = self.state.pins.values()
                .filter(|p| p.node_id == node_id && p.is_input)
                .count();
            let num_outputs = self.state.pins.values()
                .filter(|p| p.node_id == node_id && !p.is_input)
                .count();

            // Approximate dimensions
            // Title bar: 22px, each attribute: 20px, minimum body: 20px
            let max_attrs = num_inputs.max(num_outputs);
            let height = 22.0 + (max_attrs as f32 * 20.0).max(20.0);
            let width = 120.0; // Minimum node width

            [width, height]
        })
    }

    /// Pushes a style variable override (float).
    pub fn push_style_var(&mut self, var: crate::style::StyleVar, value: f32) {
        let old = self.get_style_var_value(var);
        self.style_var_stack.push((var, old));
        self.set_style_var_value(var, value);
    }

    /// Pops the most recent style variable override.
    pub fn pop_style_var(&mut self) {
        if let Some((var, value)) = self.style_var_stack.pop() {
            self.set_style_var_value(var, value);
        }
    }

    fn get_style_var_value(&self, var: crate::style::StyleVar) -> f32 {
        use crate::style::StyleVar;
        match var {
            StyleVar::GridSpacing => self.style.grid_spacing,
            StyleVar::NodeCornerRounding => self.style.node_corner_rounding,
            StyleVar::NodePadding => self.style.node_padding[0],
            StyleVar::NodeBorderThickness => self.style.node_border_thickness,
            StyleVar::LinkThickness => self.style.link_thickness,
            StyleVar::LinkLineSegmentsPerLength => self.style.link_line_segments_per_length,
            StyleVar::LinkHoverDistance => self.style.link_hover_distance,
            StyleVar::PinCircleRadius => self.style.pin_circle_radius,
            StyleVar::PinQuadSideLength => self.style.pin_quad_side_length,
            StyleVar::PinTriangleSideLength => self.style.pin_triangle_side_length,
            StyleVar::PinLineThickness => self.style.pin_line_thickness,
            StyleVar::PinHoverRadius => self.style.pin_hover_radius,
            StyleVar::PinOffset => self.style.pin_offset,
            StyleVar::MiniMapPadding => self.style.mini_map_padding,
            StyleVar::MiniMapOffset => self.style.mini_map_offset[0],
        }
    }

    fn set_style_var_value(&mut self, var: crate::style::StyleVar, value: f32) {
        use crate::style::StyleVar;
        match var {
            StyleVar::GridSpacing => self.style.grid_spacing = value,
            StyleVar::NodeCornerRounding => self.style.node_corner_rounding = value,
            StyleVar::NodePadding => self.style.node_padding = [value, value],
            StyleVar::NodeBorderThickness => self.style.node_border_thickness = value,
            StyleVar::LinkThickness => self.style.link_thickness = value,
            StyleVar::LinkLineSegmentsPerLength => self.style.link_line_segments_per_length = value,
            StyleVar::LinkHoverDistance => self.style.link_hover_distance = value,
            StyleVar::PinCircleRadius => self.style.pin_circle_radius = value,
            StyleVar::PinQuadSideLength => self.style.pin_quad_side_length = value,
            StyleVar::PinTriangleSideLength => self.style.pin_triangle_side_length = value,
            StyleVar::PinLineThickness => self.style.pin_line_thickness = value,
            StyleVar::PinHoverRadius => self.style.pin_hover_radius = value,
            StyleVar::PinOffset => self.style.pin_offset = value,
            StyleVar::MiniMapPadding => self.style.mini_map_padding = value,
            StyleVar::MiniMapOffset => self.style.mini_map_offset = [value, value],
        }
    }

    /// Pushes an attribute flag onto the stack.
    ///
    /// The flag affects all attributes created until `pop_attribute_flag()` is called.
    pub fn push_attribute_flag(&mut self, flag: AttributeFlags) {
        self.attribute_flags_stack.push(self.current_attribute_flags);
        self.current_attribute_flags = flag;
    }

    /// Pops the most recent attribute flag from the stack.
    pub fn pop_attribute_flag(&mut self) {
        if let Some(flag) = self.attribute_flags_stack.pop() {
            self.current_attribute_flags = flag;
        }
    }

    /// Returns the current attribute flags.
    pub fn get_current_attribute_flags(&self) -> AttributeFlags {
        self.current_attribute_flags
    }

    /// Returns whether any attribute (ImGui widget inside a node) is currently active.
    ///
    /// An attribute is active when the user is interacting with a widget inside it,
    /// such as dragging a slider or typing in an input field.
    pub fn is_any_attribute_active(&self) -> bool {
        self.state.active_attribute.is_some()
    }

    /// Returns the ID of the currently active attribute, if any.
    pub fn get_active_attribute(&self) -> Option<AttributeId> {
        self.state.active_attribute
    }

    /// Returns whether a specific attribute is currently active.
    pub fn is_attribute_active(&self, attr_id: AttributeId) -> bool {
        self.state.active_attribute == Some(attr_id)
    }

    /// Sets a callback to validate connections before creation.
    ///
    /// The callback receives the output and input pin IDs and returns
    /// whether the connection should be allowed.
    ///
    /// # Example
    ///
    /// ```ignore
    /// use imnodes::ConnectionResult;
    ///
    /// editor.set_connection_validator(|output, input| {
    ///     // Check pin types from your graph data
    ///     if compatible_types(output, input) {
    ///         ConnectionResult::Allow
    ///     } else {
    ///         ConnectionResult::DenyWithFeedback
    ///     }
    /// });
    /// ```
    pub fn set_connection_validator<F>(&mut self, validator: F)
    where
        F: Fn(OutputPinId, InputPinId) -> crate::types::ConnectionResult + 'static,
    {
        self.connection_validator = Some(Box::new(validator));
    }

    /// Clears the connection validator.
    ///
    /// After clearing, all connections will be allowed (default behavior).
    pub fn clear_connection_validator(&mut self) {
        self.connection_validator = None;
    }

    /// Returns whether a connection validator is set.
    pub fn has_connection_validator(&self) -> bool {
        self.connection_validator.is_some()
    }

    /// Validates a potential connection using the current validator.
    ///
    /// Returns `Allow` if no validator is set.
    pub fn validate_connection(
        &self,
        output: OutputPinId,
        input: InputPinId,
    ) -> crate::types::ConnectionResult {
        self.connection_validator
            .as_ref()
            .map(|v| v(output, input))
            .unwrap_or(crate::types::ConnectionResult::Allow)
    }

    /// Gets the bounding box of all nodes (in grid space).
    ///
    /// Returns `None` if there are no nodes.
    ///
    /// # Returns
    ///
    /// A tuple of (min, max) coordinates where min is the top-left and max is the bottom-right.
    pub fn get_nodes_bounds(&self) -> Option<(Vec2, Vec2)> {
        self.calculate_bounds(&self.state.nodes.keys().copied().collect::<Vec<_>>())
    }

    /// Gets the bounding box of specific nodes (in grid space).
    ///
    /// Returns `None` if the node list is empty or no nodes exist.
    pub fn get_bounds_for_nodes(&self, nodes: &[NodeId]) -> Option<(Vec2, Vec2)> {
        self.calculate_bounds(nodes)
    }

    /// Internal bounds calculation.
    fn calculate_bounds(&self, node_ids: &[NodeId]) -> Option<(Vec2, Vec2)> {
        if node_ids.is_empty() {
            return None;
        }

        let mut min = [f32::MAX, f32::MAX];
        let mut max = [f32::MIN, f32::MIN];
        let mut found = false;

        for node_id in node_ids {
            if let Some(node) = self.state.nodes.get(node_id) {
                found = true;
                let origin = node.origin;
                // Get node dimensions
                let dims = self.get_node_dimensions(*node_id)
                    .unwrap_or([120.0, 60.0]); // Default size

                min[0] = min[0].min(origin[0]);
                min[1] = min[1].min(origin[1]);
                max[0] = max[0].max(origin[0] + dims[0]);
                max[1] = max[1].max(origin[1] + dims[1]);
            }
        }

        if found { Some((min, max)) } else { None }
    }

    /// Fits all nodes within the visible viewport.
    ///
    /// Adjusts panning so all nodes (or selected nodes) are visible.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if ui.button("Fit All") {
    ///     editor.fit_view(FitViewOptions::default());
    /// }
    /// ```
    pub fn fit_view(&mut self, options: crate::types::FitViewOptions) {
        let node_ids: Vec<_> = if options.selected_only {
            self.state.selected_nodes.clone()
        } else {
            self.state.nodes.keys().copied().collect()
        };

        if node_ids.is_empty() {
            return;
        }

        self.fit_nodes(&node_ids, options);
    }

    /// Fits specific nodes within the visible viewport.
    pub fn fit_nodes(&mut self, nodes: &[NodeId], options: crate::types::FitViewOptions) {
        let Some((min, max)) = self.calculate_bounds(nodes) else {
            return;
        };

        let padding = options.padding;

        // Calculate bounds center
        let bounds_width = max[0] - min[0];
        let bounds_height = max[1] - min[1];
        let bounds_center = [
            min[0] + bounds_width / 2.0,
            min[1] + bounds_height / 2.0,
        ];

        // Calculate target panning to center the nodes
        // In grid space, panning shifts everything by panning amount
        // So if bounds_center is at (100, 100) and canvas is 800x600,
        // we want to pan so bounds_center ends up at canvas center
        let canvas_center = [
            (self.state.canvas_size[0] - padding * 2.0) / 2.0 + padding,
            (self.state.canvas_size[1] - padding * 2.0) / 2.0 + padding,
        ];

        let target_panning = [
            canvas_center[0] - bounds_center[0],
            canvas_center[1] - bounds_center[1],
        ];

        self.state.panning = target_panning;
    }

    /// Centers the viewport on a specific node.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Center on the selected node
    /// if let Some(&node) = editor.get_selected_nodes().first() {
    ///     editor.center_on_node(node);
    /// }
    /// ```
    pub fn center_on_node(&mut self, node_id: NodeId) {
        if let Some(node) = self.state.nodes.get(&node_id) {
            let dims = self.get_node_dimensions(node_id)
                .unwrap_or([120.0, 60.0]);
            let node_center = [
                node.origin[0] + dims[0] / 2.0,
                node.origin[1] + dims[1] / 2.0,
            ];
            self.center_on_position(node_center);
        }
    }

    /// Centers the viewport on specific coordinates (grid space).
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Center on origin
    /// editor.center_on_position([0.0, 0.0]);
    /// ```
    pub fn center_on_position(&mut self, pos: Vec2) {
        let canvas_center = [
            self.state.canvas_size[0] / 2.0,
            self.state.canvas_size[1] / 2.0,
        ];

        self.state.panning = [
            canvas_center[0] - pos[0],
            canvas_center[1] - pos[1],
        ];
    }

    // ============================================================
    // Overlap Prevention API
    // ============================================================

    /// Enables or disables node overlap prevention.
    ///
    /// When enabled, nodes cannot be dragged over other nodes.
    /// They will be blocked at the boundary of other nodes.
    ///
    /// # Example
    ///
    /// ```ignore
    /// editor.set_prevent_overlap(true);
    /// ```
    pub fn set_prevent_overlap(&mut self, enabled: bool) {
        self.style.flags.prevent_node_overlap = enabled;
    }

    /// Returns whether overlap prevention is enabled.
    pub fn is_prevent_overlap_enabled(&self) -> bool {
        self.style.flags.prevent_node_overlap
    }

    /// Returns whether the last drag movement was blocked by a collision.
    ///
    /// This can be used to provide visual feedback when a node hits a boundary.
    pub fn was_movement_blocked(&self) -> bool {
        self.state.collision.movement_blocked
    }

    /// Checks if placing a node at the given position would overlap with existing nodes.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to check (grid space)
    /// * `size` - The size of the node
    /// * `exclude` - Optional node ID to exclude from collision check (e.g., when moving an existing node)
    ///
    /// # Returns
    ///
    /// `true` if the position would overlap with another node, `false` otherwise.
    pub fn would_overlap(&self, pos: Vec2, size: Vec2, exclude: Option<NodeId>) -> bool {
        use std::collections::HashSet;
        use crate::interaction::collision;

        let mut exclude_set = HashSet::new();
        if let Some(id) = exclude {
            exclude_set.insert(id);
        }

        let static_bounds = collision::collect_static_node_bounds(self, &exclude_set);
        collision::would_overlap(pos, size, &static_bounds, self.style.node_overlap_padding)
    }

    /// Finds a non-overlapping position for a node.
    ///
    /// If the target position overlaps with existing nodes, searches outward
    /// in a spiral pattern until finding a clear spot.
    ///
    /// # Arguments
    ///
    /// * `target` - The desired position (grid space)
    /// * `size` - The size of the node
    /// * `exclude` - Optional node ID to exclude from collision check
    ///
    /// # Returns
    ///
    /// A position that doesn't overlap with any other nodes.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let target = [100.0, 100.0];
    /// let size = [150.0, 80.0];
    /// let safe_pos = editor.find_non_overlapping_position(target, size, None);
    /// ```
    pub fn find_non_overlapping_position(
        &self,
        target: Vec2,
        size: Vec2,
        exclude: Option<NodeId>,
    ) -> Vec2 {
        use std::collections::HashSet;
        use crate::interaction::collision;

        let mut exclude_set = HashSet::new();
        if let Some(id) = exclude {
            exclude_set.insert(id);
        }

        let static_bounds = collision::collect_static_node_bounds(self, &exclude_set);
        let step_size = if self.style.flags.grid_snapping {
            self.style.grid_spacing
        } else {
            20.0
        };

        collision::find_non_overlapping_position(
            target,
            size,
            &static_bounds,
            self.style.node_overlap_padding,
            step_size,
        )
    }

    /// Finds non-overlapping positions for a group of nodes being pasted/duplicated.
    ///
    /// Maintains the relative positions of nodes within the group while finding
    /// a location where none of them overlap with existing nodes.
    ///
    /// # Arguments
    ///
    /// * `positions_and_sizes` - Vec of (position, size) pairs for each node in the group
    ///
    /// # Returns
    ///
    /// A Vec of adjusted positions that don't overlap with existing nodes.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let group = vec![
    ///     ([0.0, 0.0], [150.0, 80.0]),
    ///     ([200.0, 0.0], [150.0, 80.0]),
    /// ];
    /// let safe_positions = editor.find_non_overlapping_positions_for_group(&group);
    /// ```
    pub fn find_non_overlapping_positions_for_group(
        &self,
        positions_and_sizes: &[(Vec2, Vec2)],
    ) -> Vec<Vec2> {
        use std::collections::HashSet;
        use crate::interaction::collision;

        let static_bounds = collision::collect_static_node_bounds(self, &HashSet::new());
        let step_size = if self.style.flags.grid_snapping {
            self.style.grid_spacing
        } else {
            20.0
        };

        collision::find_non_overlapping_positions_for_group(
            positions_and_sizes,
            &static_bounds,
            self.style.node_overlap_padding,
            step_size,
        )
    }

    /// Sets the minimum padding between nodes when overlap prevention is enabled.
    ///
    /// Default is 0.0 (nodes can touch but not overlap).
    ///
    /// # Example
    ///
    /// ```ignore
    /// editor.set_node_overlap_padding(10.0); // 10 pixel gap between nodes
    /// ```
    pub fn set_node_overlap_padding(&mut self, padding: f32) {
        self.style.node_overlap_padding = padding;
    }

    /// Returns the current node overlap padding.
    pub fn get_node_overlap_padding(&self) -> f32 {
        self.style.node_overlap_padding
    }

    /// Starts dragging a node programmatically.
    ///
    /// This is typically used after creating a duplicate node via Alt+drag
    /// to immediately start dragging the new node. This clears the current
    /// selection and selects only the dragged node.
    ///
    /// # Arguments
    ///
    /// * `node_id` - The ID of the node to drag
    /// * `mouse_pos` - The current mouse position in screen coordinates
    ///
    /// # Example
    ///
    /// ```ignore
    /// // After creating a duplicate node via Alt+drag
    /// if let Some((source_id, mouse_pos, _)) = outer.alt_drag_duplicate_requested() {
    ///     let new_id = create_duplicate(&mut nodes, source_id);
    ///     editor_ctx.start_dragging_node(new_id, mouse_pos);
    /// }
    /// ```
    pub fn start_dragging_node(&mut self, node_id: NodeId, mouse_pos: Vec2) {
        use crate::interaction::drag;
        drag::start_node_drag(self, node_id, mouse_pos, false);
    }

    /// Starts dragging a node programmatically, preserving the current selection.
    ///
    /// Unlike `start_dragging_node`, this method keeps the existing selection
    /// intact, allowing multi-node drag when multiple nodes are already selected.
    ///
    /// Use this when you've already set up the selection (e.g., after duplicating
    /// multiple nodes and selecting them all).
    ///
    /// # Arguments
    ///
    /// * `node_id` - The ID of the primary node to drag
    /// * `mouse_pos` - The current mouse position in screen coordinates
    ///
    /// # Example
    ///
    /// ```ignore
    /// // After duplicating multiple nodes
    /// editor_ctx.clear_node_selection();
    /// for id in &new_node_ids {
    ///     editor_ctx.select_node(*id);
    /// }
    /// editor_ctx.start_dragging_node_multi(primary_id, mouse_pos);
    /// ```
    pub fn start_dragging_node_multi(&mut self, node_id: NodeId, mouse_pos: Vec2) {
        use crate::interaction::drag;
        // Pass multi_select_held=true to preserve existing selection
        drag::start_node_drag(self, node_id, mouse_pos, true);
    }
}

impl Default for EditorContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Generator for unique identifiers within an editor.
///
/// Provides sequential IDs for nodes, pins, attributes, and links.
#[derive(Debug, Default)]
pub struct IdentifierGenerator {
    current_node: i32,
    current_attribute: i32,
    current_link: i32,
}

impl IdentifierGenerator {
    /// Creates a new generator starting from 0.
    pub fn new() -> Self {
        Self::default()
    }

    /// Generates the next unique node ID.
    pub fn next_node(&mut self) -> NodeId {
        let id = self.current_node;
        self.current_node += 1;
        NodeId(id)
    }

    /// Generates the next unique input pin ID.
    pub fn next_input_pin(&mut self) -> InputPinId {
        let id = self.current_attribute;
        self.current_attribute += 1;
        InputPinId(id)
    }

    /// Generates the next unique output pin ID.
    pub fn next_output_pin(&mut self) -> OutputPinId {
        let id = self.current_attribute;
        self.current_attribute += 1;
        OutputPinId(id)
    }

    /// Generates the next unique attribute ID (for static attributes).
    pub fn next_attribute(&mut self) -> AttributeId {
        let id = self.current_attribute;
        self.current_attribute += 1;
        AttributeId(id)
    }

    /// Generates the next unique link ID.
    pub fn next_link(&mut self) -> LinkId {
        let id = self.current_link;
        self.current_link += 1;
        LinkId(id)
    }
}
