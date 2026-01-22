//! Core type definitions for node editor elements.
//!
//! This module provides strongly-typed identifiers for all node editor elements,
//! ensuring type safety at compile time while maintaining compatibility with the
//! original imnodes API (which uses raw integers).
//!
//! # ID Types
//!
//! Each editor element has its own ID type to prevent mixing incompatible IDs:
//!
//! | Type | Purpose | Created By |
//! |------|---------|------------|
//! | [`NodeId`] | Identifies a node in the graph | [`IdentifierGenerator::next_node`] |
//! | [`InputPinId`] | Identifies an input pin (left side) | [`IdentifierGenerator::next_input_pin`] |
//! | [`OutputPinId`] | Identifies an output pin (right side) | [`IdentifierGenerator::next_output_pin`] |
//! | [`LinkId`] | Identifies a link between pins | [`IdentifierGenerator::next_link`] |
//! | [`AttributeId`] | Identifies a static attribute | [`IdentifierGenerator::next_attribute`] |
//! | [`PinId`] | Generic pin (converts from Input/Output) | Internal use |
//!
//! # Example
//!
//! ```ignore
//! use nodal::{NodeId, InputPinId, OutputPinId, LinkId};
//!
//! // IDs are typically generated once and stored with your graph data
//! let mut id_gen = editor.new_identifier_generator();
//!
//! let source_node = id_gen.next_node();
//! let output = id_gen.next_output_pin();
//! let dest_node = id_gen.next_node();
//! let input = id_gen.next_input_pin();
//!
//! // Later, create a link between them
//! let link = id_gen.next_link();
//! // Store: (link, output, input) in your graph data
//! ```
//!
//! # Coordinate Systems
//!
//! The [`CoordinateSystem`] enum specifies which coordinate system to use when
//! getting or setting node positions. See the crate-level documentation for details.
//!
//! [`IdentifierGenerator::next_node`]: crate::IdentifierGenerator::next_node
//! [`IdentifierGenerator::next_input_pin`]: crate::IdentifierGenerator::next_input_pin
//! [`IdentifierGenerator::next_output_pin`]: crate::IdentifierGenerator::next_output_pin
//! [`IdentifierGenerator::next_link`]: crate::IdentifierGenerator::next_link
//! [`IdentifierGenerator::next_attribute`]: crate::IdentifierGenerator::next_attribute

/// Macro to define a strongly-typed ID wrapper around i32.
///
/// Generates:
/// - A newtype struct with Debug, Clone, Copy, PartialEq, Eq, Hash derives
/// - `new(i32) -> Self` constructor
/// - `get(self) -> i32` accessor
/// - `From<i32>` and `From<Self> for i32` impls
macro_rules! define_id_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub(crate) i32);

        impl $name {
            /// Creates a new ID from a raw integer.
            #[inline]
            pub fn new(id: i32) -> Self {
                Self(id)
            }

            /// Returns the raw integer value.
            #[inline]
            pub fn get(self) -> i32 {
                self.0
            }
        }

        impl From<i32> for $name {
            fn from(id: i32) -> Self {
                Self(id)
            }
        }

        impl From<$name> for i32 {
            fn from(id: $name) -> Self {
                id.0
            }
        }
    };
}

define_id_type!(
    /// Unique identifier for a node in the graph.
    ///
    /// Nodes are the primary visual elements in the editor. Each node can contain
    /// input pins, output pins, and static attributes.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let node_id = id_gen.next_node();
    ///
    /// scope.add_node(node_id, |mut node| {
    ///     node.add_titlebar_text("My Node");
    ///     node.add_input(input_pin, PinShape::Circle, || ui.text("in"));
    /// });
    /// ```
    NodeId
);

define_id_type!(
    /// Unique identifier for an input pin (left side of node).
    ///
    /// Input pins are connection points on the left side of a node where links
    /// can terminate. Each input pin can receive at most one incoming link.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let input = id_gen.next_input_pin();
    /// node.add_input(input, PinShape::CircleFilled, || ui.text("value"));
    /// ```
    InputPinId
);

define_id_type!(
    /// Unique identifier for an output pin (right side of node).
    ///
    /// Output pins are connection points on the right side of a node where links
    /// can originate. Each output pin can have multiple outgoing links.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let output = id_gen.next_output_pin();
    /// node.add_output(output, PinShape::Triangle, || ui.text("result"));
    /// ```
    OutputPinId
);

define_id_type!(
    /// Unique identifier for a link between pins.
    ///
    /// Links are the visual connections between an output pin and an input pin.
    /// Links are always directed: they flow from output (right side) to input (left side).
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Store link data in your application
    /// struct MyLink {
    ///     id: LinkId,
    ///     from: OutputPinId,
    ///     to: InputPinId,
    /// }
    ///
    /// // Draw the link each frame
    /// scope.add_link(link.id, link.from, link.to);
    /// ```
    LinkId
);

define_id_type!(
    /// Unique identifier for a static attribute (non-pin UI element).
    ///
    /// Static attributes are UI elements within a node that don't have connection
    /// pins. Use them for labels, controls, or other non-connectable content.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let attr = id_gen.next_attribute();
    /// node.add_static_attribute(attr, || {
    ///     ui.text("Some static content");
    /// });
    /// ```
    AttributeId
);

/// Generic pin identifier that can represent either an input or output pin.
///
/// This type is used internally when the pin direction is determined at runtime.
/// It can be converted from [`InputPinId`] or [`OutputPinId`] using `.into()`.
///
/// # Example
///
/// ```ignore
/// let input: InputPinId = id_gen.next_input_pin();
/// let output: OutputPinId = id_gen.next_output_pin();
///
/// // Both can be converted to PinId
/// let pin1: PinId = input.into();
/// let pin2: PinId = output.into();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PinId(pub(crate) i32);

impl PinId {
    #[inline]
    pub fn new(id: i32) -> Self {
        Self(id)
    }

    #[inline]
    pub fn get(self) -> i32 {
        self.0
    }
}

impl From<InputPinId> for PinId {
    fn from(id: InputPinId) -> Self {
        Self(id.0)
    }
}

impl From<OutputPinId> for PinId {
    fn from(id: OutputPinId) -> Self {
        Self(id.0)
    }
}

impl From<i32> for PinId {
    fn from(id: i32) -> Self {
        Self(id)
    }
}

/// Information about a newly created link.
///
/// This struct is returned by [`OuterScope::links_created`] when the user completes
/// a link creation action (dragging from one pin to another).
///
/// # Fields
///
/// - `start_node` / `end_node`: The nodes being connected
/// - `start_pin` / `end_pin`: The specific pins being connected
/// - `created_from_snap`: Whether the link was created by snapping (auto-connect)
///
/// # Example
///
/// ```ignore
/// if let Some(link) = outer.links_created() {
///     // Add to your graph data structure
///     my_graph.add_edge(
///         link.start_pin,
///         link.end_pin,
///         id_gen.next_link(),
///     );
/// }
/// ```
///
/// [`OuterScope::links_created`]: crate::OuterScope::links_created
#[derive(Debug, Clone, Copy)]
pub struct Link {
    /// The node containing the output pin where the link originates.
    pub start_node: NodeId,
    /// The node containing the input pin where the link terminates.
    pub end_node: NodeId,
    /// The output pin (right side) where the link starts.
    pub start_pin: OutputPinId,
    /// The input pin (left side) where the link ends.
    pub end_pin: InputPinId,
    /// Whether the link was created by pin snapping rather than explicit connection.
    pub created_from_snap: bool,
}

/// Coordinate system for node position queries and modifications.
///
/// The node editor uses three coordinate systems internally. When getting or setting
/// node positions via [`EditorContext::get_node_position`] or [`EditorContext::set_node_position`],
/// you specify which system to use.
///
/// # Coordinate Systems
///
/// ```text
/// Screen Space (absolute)
/// ┌────────────────────────────────┐
/// │  Window                        │
/// │  ┌──────────────────────────┐  │
/// │  │  Editor Space (relative) │  │
/// │  │  ┌────────────────────┐  │  │
/// │  │  │ Grid Space         │  │  │ ← Moves with panning
/// │  │  │ (logical)          │  │  │
/// │  │  └────────────────────┘  │  │
/// │  └──────────────────────────┘  │
/// └────────────────────────────────┘
/// ```
///
/// # When to Use Each
///
/// - **GridSpace**: For saving/loading node positions (panning-independent)
/// - **EditorSpace**: For positioning relative to the editor widget
/// - **ScreenSpace**: For absolute window coordinates (rarely needed)
///
/// [`EditorContext::get_node_position`]: crate::EditorContext::get_node_position
/// [`EditorContext::set_node_position`]: crate::EditorContext::set_node_position
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateSystem {
    /// Absolute window coordinates (pixels from top-left of application window).
    ScreenSpace,
    /// Relative to the node editor canvas (pixels from top-left of the editor widget).
    EditorSpace,
    /// Logical grid coordinates adjusted by panning.
    ///
    /// This is the recommended coordinate system for saving node positions,
    /// as it remains stable regardless of how the user has panned the view.
    GridSpace,
}

/// A 2D position or size as `[x, y]` in pixels.
///
/// Used throughout the API for positions, sizes, and offsets.
/// The coordinate system depends on context (screen, editor, or grid space).
pub type Vec2 = [f32; 2];

/// An RGBA color as `[red, green, blue, alpha]` with values in the range `0.0..=1.0`.
///
/// # Example
///
/// ```ignore
/// // Solid red
/// let red: Color = [1.0, 0.0, 0.0, 1.0];
///
/// // Semi-transparent blue
/// let blue_50: Color = [0.0, 0.0, 1.0, 0.5];
///
/// // Use with style
/// style.set_color(ColorStyle::NodeBackground, [0.2, 0.2, 0.2, 1.0]);
/// ```
pub type Color = [f32; 4];

/// Result of connection validation.
///
/// Returned by a connection validator callback to indicate whether
/// a proposed link connection should be allowed.
///
/// # Example
///
/// ```ignore
/// editor.set_connection_validator(|output, input| {
///     if compatible_types(output, input) {
///         ConnectionResult::Allow
///     } else {
///         ConnectionResult::DenyWithFeedback
///     }
/// });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionResult {
    /// Connection is allowed.
    #[default]
    Allow,
    /// Connection is not allowed (no visual feedback).
    Deny,
    /// Connection is not allowed (show error indicator).
    DenyWithFeedback,
}

/// Link rendering style.
///
/// Controls how links (edges) between nodes are drawn.
///
/// # Example
///
/// ```ignore
/// // Use straight lines instead of bezier curves
/// scope.add_link_styled(link_id, out_pin, in_pin, LinkStyle::Straight);
///
/// // Use orthogonal routing with horizontal-first segments
/// scope.add_link_styled(link_id, out_pin, in_pin, LinkStyle::StepHorizontal);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkStyle {
    /// Smooth cubic bezier curve (default, current behavior).
    #[default]
    Bezier,
    /// Direct straight line between pins.
    Straight,
    /// Orthogonal routing with 90° angles, horizontal segment first.
    ///
    /// ```text
    /// Start ●────────┐
    ///                │
    ///                └────────● End
    /// ```
    StepHorizontal,
    /// Smooth orthogonal routing with rounded corners.
    ///
    /// Like `StepHorizontal` but with smooth curves at the corners.
    Smoothstep,
}

impl LinkStyle {
    /// Returns the next link style in the cycle.
    ///
    /// Order: Bezier → Straight → StepHorizontal → Smoothstep → Bezier
    ///
    /// # Example
    ///
    /// ```ignore
    /// let style = LinkStyle::Bezier;
    /// assert_eq!(style.next(), LinkStyle::Straight);
    /// ```
    pub fn next(self) -> Self {
        match self {
            LinkStyle::Bezier => LinkStyle::Straight,
            LinkStyle::Straight => LinkStyle::StepHorizontal,
            LinkStyle::StepHorizontal => LinkStyle::Smoothstep,
            LinkStyle::Smoothstep => LinkStyle::Bezier,
        }
    }

    /// Returns the previous link style in the cycle.
    ///
    /// Order: Bezier → Smoothstep → StepHorizontal → Straight → Bezier
    pub fn prev(self) -> Self {
        match self {
            LinkStyle::Bezier => LinkStyle::Smoothstep,
            LinkStyle::Straight => LinkStyle::Bezier,
            LinkStyle::StepHorizontal => LinkStyle::Straight,
            LinkStyle::Smoothstep => LinkStyle::StepHorizontal,
        }
    }
}

/// Options for fit view operations.
///
/// Controls how the viewport is adjusted when fitting nodes.
///
/// # Example
///
/// ```ignore
/// // Fit all nodes with some padding
/// editor.fit_view(FitViewOptions {
///     padding: 50.0,
///     ..Default::default()
/// });
///
/// // Fit only selected nodes
/// editor.fit_view(FitViewOptions {
///     selected_only: true,
///     ..Default::default()
/// });
/// ```
#[derive(Debug, Clone)]
pub struct FitViewOptions {
    /// Padding around nodes (in pixels).
    /// Default: 50.0
    pub padding: f32,
    /// Include selected nodes only.
    /// Default: false (all nodes)
    pub selected_only: bool,
}

impl Default for FitViewOptions {
    fn default() -> Self {
        Self {
            padding: 50.0,
            selected_only: false,
        }
    }
}

/// Marker shapes for link endpoints.
///
/// Markers provide visual indicators at link endpoints to show direction,
/// type, or other semantic information.
///
/// # Example
///
/// ```ignore
/// // Set default markers for all links
/// editor.get_style().link_end_marker = LinkMarker::ArrowFilled;
///
/// // Or per-link markers
/// scope.add_link_with_markers(link_id, out, in, LinkMarker::None, LinkMarker::Arrow);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkMarker {
    /// No marker (default).
    #[default]
    None,
    /// Open arrow (two lines forming a V shape).
    Arrow,
    /// Filled arrow (solid triangle).
    ArrowFilled,
    /// Open circle.
    Circle,
    /// Filled circle.
    CircleFilled,
    /// Open diamond.
    Diamond,
    /// Filled diamond.
    DiamondFilled,
}

