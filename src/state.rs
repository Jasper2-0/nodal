//! Internal state management for the node editor.
//!
//! Contains per-frame and persistent data structures that track
//! nodes, pins, links, and interaction state.

use std::collections::HashMap;
use std::time::Instant;
use crate::style::PinShape;
use crate::types::{
    AttributeId, Color, ConnectionResult, InputPinId, Link, LinkId, LinkStyle, NodeId,
    OutputPinId, PinId, Vec2,
};

/// Data stored per node.
#[derive(Debug, Clone, Default)]
pub struct NodeData {
    /// Node position in grid space.
    pub origin: Vec2,
    /// Custom title bar color (overrides style).
    pub title_bar_color: Option<Color>,
    /// List of input pin IDs on this node.
    pub input_pins: Vec<InputPinId>,
    /// List of output pin IDs on this node.
    pub output_pins: Vec<OutputPinId>,
    /// Title bar text label.
    pub title_label: String,
    /// Attribute labels with alignment and width info (label, is_input, measured_width).
    /// is_input=true means left-aligned, is_input=false means right-aligned.
    /// measured_width is the actual text width in pixels from imgui's font metrics.
    pub attribute_labels: Vec<(String, bool, f32)>,
    /// Computed node size (width, height) - calculated from content and snapped to grid.
    pub computed_size: Option<Vec2>,
}

impl NodeData {
    pub fn new(origin: Vec2) -> Self {
        Self {
            origin,
            ..Default::default()
        }
    }
}

/// Data stored per pin.
#[derive(Debug, Clone)]
pub struct PinData {
    /// Parent node ID.
    pub node_id: NodeId,
    /// Whether this is an input (true) or output (false) pin.
    pub is_input: bool,
    /// Pin shape.
    pub shape: PinShape,
    /// Pin position in screen space (computed during frame).
    pub pos: Vec2,
    /// Custom pin color (overrides style).
    pub color: Option<Color>,
}

impl Default for PinData {
    fn default() -> Self {
        Self {
            node_id: NodeId(0),
            is_input: true,
            shape: PinShape::CircleFilled,
            pos: [0.0, 0.0],
            color: None,
        }
    }
}

/// Data stored per link.
#[derive(Debug, Clone)]
#[allow(dead_code)] // Fields used for potential future features (link styling)
pub struct LinkData {
    /// Start pin (output).
    pub start_pin: OutputPinId,
    /// End pin (input).
    pub end_pin: InputPinId,
    /// Custom link color.
    pub color: Option<Color>,
}

/// Types of click interactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClickInteraction {
    #[default]
    None,
    /// Dragging one or more nodes.
    Node,
    /// Selecting a link.
    Link,
    /// Creating a new link by dragging from a pin.
    LinkCreation,
    /// Box selection.
    BoxSelection,
    /// Pending pin interaction - waiting to determine if user wants to drag value or create link.
    PinPending,
    /// Dragging to adjust an input pin's default value.
    PinValueDrag,
}

/// State for link creation in progress.
#[derive(Debug, Clone, Default)]
pub struct LinkCreationState {
    /// Pin where the link started.
    pub start_pin_id: Option<PinId>,
    /// Whether the start pin is an output (true) or input (false).
    pub start_pin_is_output: bool,
    /// Pin currently being hovered/snapped to.
    pub end_pin_id: Option<PinId>,
    /// Result of validating the current potential connection.
    pub validation_result: ConnectionResult,
    /// Pin currently within proximity radius (for proximity connect).
    pub proximity_pin: Option<PinId>,
    /// When the current proximity pin started being hovered.
    pub proximity_start_time: Option<Instant>,
}

/// State for box selection in progress.
#[derive(Debug, Clone, Default)]
pub struct BoxSelectionState {
    /// Start position in screen space.
    pub start: Vec2,
    /// Current position in screen space.
    pub current: Vec2,
    /// Nodes that were selected before box selection started (for Shift+drag).
    pub pre_selected_nodes: Vec<NodeId>,
    /// Links that were selected before box selection started (for Shift+drag).
    pub pre_selected_links: Vec<LinkId>,
}

/// State for pin value drag (adjusting default value by dragging).
#[derive(Debug, Clone, Default)]
pub struct PinValueDragState {
    /// The input pin being dragged.
    pub pin_id: Option<PinId>,
    /// Mouse position when drag started.
    pub start_pos: Vec2,
    /// Whether direction has been determined yet.
    pub direction_determined: bool,
}

/// State for helper lines (alignment guides) during node dragging.
#[derive(Debug, Clone, Default)]
pub struct HelperLineState {
    /// Active horizontal helper lines (Y coordinates in screen space).
    pub horizontal: Vec<f32>,
    /// Active vertical helper lines (X coordinates in screen space).
    pub vertical: Vec<f32>,
    /// Alignment types for horizontal lines (edge or center).
    pub horizontal_types: Vec<AlignmentType>,
    /// Alignment types for vertical lines (edge or center).
    pub vertical_types: Vec<AlignmentType>,
}

/// Type of alignment detected for a helper line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlignmentType {
    /// Edge alignment (left/right or top/bottom edges match).
    #[default]
    Edge,
    /// Center alignment (node centers match).
    Center,
}

/// State for node collision detection during drag operations.
#[derive(Debug, Clone, Default)]
pub struct CollisionState {
    /// Whether the last drag movement was blocked by a collision.
    pub movement_blocked: bool,
}

/// Complete editor state.
#[derive(Debug, Default)]
pub struct EditorState {
    // === Persistent State ===
    /// Canvas panning offset (grid origin in editor space).
    pub panning: Vec2,
    /// Node data keyed by node ID.
    pub nodes: HashMap<NodeId, NodeData>,
    /// Pin data keyed by pin ID.
    pub pins: HashMap<PinId, PinData>,
    /// Link data keyed by link ID.
    pub links: HashMap<LinkId, LinkData>,
    /// Selected node IDs.
    pub selected_nodes: Vec<NodeId>,
    /// Selected link IDs.
    pub selected_links: Vec<LinkId>,

    // === Per-Frame State ===
    /// Current click interaction type.
    pub click_interaction: ClickInteraction,
    /// Node being dragged.
    pub dragging_node: Option<NodeId>,
    /// Offset from node origin to mouse when drag started.
    pub drag_offset: Vec2,
    /// Offsets of other selected nodes relative to primary drag node.
    pub multi_drag_offsets: HashMap<NodeId, Vec2>,
    /// Link creation state.
    pub link_creation: LinkCreationState,
    /// Box selection state.
    pub box_selection: BoxSelectionState,
    /// Pin value drag state.
    pub pin_value_drag: PinValueDragState,
    /// Helper lines state for alignment guides.
    pub helper_lines: HelperLineState,
    /// Collision state for node overlap prevention.
    pub collision: CollisionState,
    /// Hovered node this frame.
    pub hovered_node: Option<NodeId>,
    /// Hovered pin this frame.
    pub hovered_pin: Option<PinId>,
    /// Hovered link this frame.
    pub hovered_link: Option<LinkId>,
    /// Link created this frame.
    pub created_link: Option<Link>,
    /// Links destroyed this frame.
    pub destroyed_links: Vec<LinkId>,
    /// Nodes destroyed this frame.
    pub destroyed_nodes: Vec<NodeId>,
    /// Pin where a link drag started this frame.
    pub link_started: Option<PinId>,
    /// Pin where a link was dropped without connecting.
    pub link_dropped: Option<PinId>,
    /// Pin value change requested this frame (pin_id, delta).
    /// The delta is the vertical mouse movement (positive = up = increase).
    pub pin_value_delta: Option<(InputPinId, f32)>,
    /// Active attribute (ImGui widget being interacted with).
    pub active_attribute: Option<AttributeId>,
    /// Whether copy was requested this frame (Cmd/Ctrl+C).
    pub copy_requested: bool,
    /// Whether cut was requested this frame (Cmd/Ctrl+X).
    pub cut_requested: bool,
    /// Whether paste was requested this frame (Cmd/Ctrl+V).
    pub paste_requested: bool,
    /// Whether duplicate was requested this frame (Cmd/Ctrl+D).
    pub duplicate_requested: bool,
    /// Node to duplicate via Alt+drag (if any).
    /// When set, the application should create a duplicate of this node
    /// and call `start_dragging_node()` with the new node's ID.
    pub alt_drag_duplicate_node: Option<NodeId>,
    /// Mouse position when Alt+drag duplicate was initiated.
    pub alt_drag_mouse_pos: Vec2,
    /// Whether to include all selected nodes in the alt+drag duplicate.
    /// True when the alt+clicked node is part of a multi-selection.
    pub alt_drag_duplicate_selected: bool,
    /// Whether undo was requested this frame (Cmd/Ctrl+Z).
    pub undo_requested: bool,
    /// Whether redo was requested this frame (Cmd/Ctrl+Shift+Z or Cmd/Ctrl+Y).
    pub redo_requested: bool,
    /// Whether cycle link style was requested this frame (Cmd/Ctrl+E with links selected).
    pub cycle_link_style_requested: bool,
    /// Whether select all was requested this frame (Cmd/Ctrl+A).
    pub select_all_requested: bool,

    // === Frame Rendering State ===
    /// Canvas origin in screen space (set at start of editor()).
    pub canvas_origin: Vec2,
    /// Canvas size.
    pub canvas_size: Vec2,
    /// Current node being built (during add_node scope).
    pub current_node: Option<NodeId>,
    /// Y offset for next input attribute in current node.
    pub input_y_offset: f32,
    /// Y offset for next output attribute in current node.
    pub output_y_offset: f32,
    /// Node submission order for z-ordering.
    pub node_order: Vec<NodeId>,
    /// Links submitted this frame (id, start, end, style, optional label).
    pub frame_links: Vec<(LinkId, OutputPinId, InputPinId, LinkStyle, Option<String>)>,

    // === Mini-Map State ===
    /// Whether to render mini-map this frame.
    pub show_mini_map: bool,
    /// Mini-map size as fraction of canvas.
    pub mini_map_size_fraction: f32,
    /// Mini-map corner location.
    pub mini_map_location: crate::style::MiniMapLocation,
    /// Node currently hovered in the mini-map (if any).
    pub mini_map_hovered_node: Option<NodeId>,

    // === Debug Validation ===
    /// Debug flag to verify pin positions are updated before interaction handling.
    /// Only present in debug builds.
    #[cfg(debug_assertions)]
    pub(crate) pin_positions_valid: bool,
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            panning: [50.0, 50.0],
            ..Default::default()
        }
    }

    /// Resets per-frame state at the start of a new frame.
    pub fn begin_frame(&mut self, canvas_origin: Vec2, canvas_size: Vec2) {
        self.canvas_origin = canvas_origin;
        self.canvas_size = canvas_size;
        self.current_node = None;
        self.input_y_offset = 0.0;
        self.output_y_offset = 0.0;
        self.node_order.clear();
        self.frame_links.clear();
        self.pins.clear(); // Clear pins - they're rebuilt each frame in add_node
        self.created_link = None;
        self.destroyed_links.clear();
        self.destroyed_nodes.clear();
        self.link_started = None;
        self.link_dropped = None;
        self.pin_value_delta = None;
        self.copy_requested = false;
        self.cut_requested = false;
        self.paste_requested = false;
        self.duplicate_requested = false;
        self.alt_drag_duplicate_node = None;
        self.alt_drag_duplicate_selected = false;
        self.undo_requested = false;
        self.redo_requested = false;
        self.cycle_link_style_requested = false;
        self.select_all_requested = false;
        self.hovered_node = None;
        self.hovered_pin = None;
        self.hovered_link = None;
        self.show_mini_map = false;
        self.mini_map_hovered_node = None;
        self.collision.movement_blocked = false;

        #[cfg(debug_assertions)]
        {
            self.pin_positions_valid = false;
        }
    }

    /// Marks pin positions as valid (called after finalize).
    #[cfg(debug_assertions)]
    pub(crate) fn mark_pins_valid(&mut self) {
        self.pin_positions_valid = true;
    }

    /// Asserts that pin positions are valid. Panics in debug builds if not.
    ///
    /// Pin positions are considered valid if:
    /// - `mark_pins_valid()` was called (nodes were finalized), OR
    /// - There are no nodes (nothing to finalize)
    #[cfg(debug_assertions)]
    pub(crate) fn assert_pins_valid(&self) {
        debug_assert!(
            self.pin_positions_valid || self.nodes.is_empty(),
            "Pin positions must be updated before interaction handling. \
             Ensure NodeScope::finalize() is called for all nodes before handle_interaction()."
        );
    }

    /// Converts grid space to editor space.
    #[inline]
    pub fn grid_to_editor(&self, pos: Vec2) -> Vec2 {
        [pos[0] + self.panning[0], pos[1] + self.panning[1]]
    }

    /// Converts editor space to grid space.
    #[inline]
    pub fn editor_to_grid(&self, pos: Vec2) -> Vec2 {
        [pos[0] - self.panning[0], pos[1] - self.panning[1]]
    }

    /// Converts editor space to screen space.
    #[inline]
    pub fn editor_to_screen(&self, pos: Vec2) -> Vec2 {
        [pos[0] + self.canvas_origin[0], pos[1] + self.canvas_origin[1]]
    }

    /// Converts screen space to editor space.
    #[inline]
    pub fn screen_to_editor(&self, pos: Vec2) -> Vec2 {
        [pos[0] - self.canvas_origin[0], pos[1] - self.canvas_origin[1]]
    }

    /// Converts grid space to screen space.
    #[inline]
    pub fn grid_to_screen(&self, pos: Vec2) -> Vec2 {
        self.editor_to_screen(self.grid_to_editor(pos))
    }

    /// Converts screen space to grid space.
    #[inline]
    pub fn screen_to_grid(&self, pos: Vec2) -> Vec2 {
        self.editor_to_grid(self.screen_to_editor(pos))
    }

    /// Computes the squared distance from a point to a line segment.
    pub fn point_to_segment_distance_sq(point: Vec2, a: Vec2, b: Vec2) -> f32 {
        let ab = [b[0] - a[0], b[1] - a[1]];
        let ap = [point[0] - a[0], point[1] - a[1]];
        let ab_len_sq = ab[0] * ab[0] + ab[1] * ab[1];

        if ab_len_sq == 0.0 {
            return ap[0] * ap[0] + ap[1] * ap[1];
        }

        let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / ab_len_sq).clamp(0.0, 1.0);
        let closest = [a[0] + t * ab[0], a[1] + t * ab[1]];
        let diff = [point[0] - closest[0], point[1] - closest[1]];
        diff[0] * diff[0] + diff[1] * diff[1]
    }
}
