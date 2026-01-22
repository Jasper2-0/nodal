//! Styling system for the node editor.
//!
//! Provides colors, style variables, and pin shapes matching imnodes.

use crate::types::{Color, LinkMarker, LinkStyle};

/// Pin shapes for input/output attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PinShape {
    Circle,
    #[default]
    CircleFilled,
    Triangle,
    TriangleFilled,
    Quad,
    QuadFilled,
}

/// Color style variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorStyle {
    NodeBackground,
    NodeBackgroundHovered,
    NodeBackgroundSelected,
    NodeOutline,
    TitleBar,
    TitleBarHovered,
    TitleBarSelected,
    Link,
    LinkHovered,
    LinkSelected,
    LinkDenied,
    Pin,
    PinHovered,
    BoxSelector,
    BoxSelectorOutline,
    GridBackground,
    GridLine,
    GridLinePrimary,
    MiniMapBackground,
    MiniMapBackgroundHovered,
    MiniMapOutline,
    MiniMapOutlineHovered,
    MiniMapNodeBackground,
    MiniMapNodeBackgroundHovered,
    MiniMapNodeBackgroundSelected,
    MiniMapNodeOutline,
    MiniMapLink,
    MiniMapLinkSelected,
    MiniMapCanvas,
    MiniMapCanvasOutline,
    HelperLine,
    HelperLineCenter,
    // Debug colors
    DebugBezierP0,
    DebugBezierP1,
    DebugBezierP2,
    DebugBezierP3,
    DebugBezierPolygon,
    DebugPinRadius,
    DebugNodeBounds,
    DebugNodeBoundsHovered,
    DebugNodeBoundsSelected,
    DebugLinkHitZone,
    DebugCoordinateText,
    DebugInteractionText,
}

impl ColorStyle {
    const COUNT: usize = 44;

    fn index(self) -> usize {
        self as usize
    }
}

/// Numeric style variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleVar {
    GridSpacing,
    NodeCornerRounding,
    NodePadding,
    NodeBorderThickness,
    LinkThickness,
    LinkLineSegmentsPerLength,
    LinkHoverDistance,
    PinCircleRadius,
    PinQuadSideLength,
    PinTriangleSideLength,
    PinLineThickness,
    PinHoverRadius,
    PinOffset,
    MiniMapPadding,
    MiniMapOffset,
}

impl StyleVar {
    #[allow(dead_code)] // Reserved for future use
    fn index(self) -> usize {
        self as usize
    }
}

/// Style flags for optional features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StyleFlags {
    /// Draw node outline.
    pub node_outline: bool,
    /// Draw grid lines.
    pub grid_lines: bool,
    /// Enable grid snapping.
    pub grid_snapping: bool,
    /// Show alignment helper lines when dragging nodes.
    pub helper_lines: bool,
    /// Snap to helper lines when within threshold.
    pub snap_to_helper_lines: bool,
    /// Prevent nodes from overlapping during drag.
    pub prevent_node_overlap: bool,
}

/// Mini-map corner location.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MiniMapLocation {
    BottomLeft,
    #[default]
    BottomRight,
    TopLeft,
    TopRight,
}

/// Complete style configuration for the node editor.
#[derive(Debug, Clone)]
pub struct Style {
    /// Color values indexed by ColorStyle.
    pub colors: [Color; ColorStyle::COUNT],
    /// Grid spacing in pixels.
    pub grid_spacing: f32,
    /// Node corner rounding radius.
    pub node_corner_rounding: f32,
    /// Horizontal and vertical padding inside nodes.
    pub node_padding: [f32; 2],
    /// Node border thickness.
    pub node_border_thickness: f32,
    /// Link curve thickness.
    pub link_thickness: f32,
    /// Segments per 100 pixels of link length.
    pub link_line_segments_per_length: f32,
    /// Distance for link hover detection.
    pub link_hover_distance: f32,
    /// Radius of circular pins.
    pub pin_circle_radius: f32,
    /// Side length of quad pins.
    pub pin_quad_side_length: f32,
    /// Side length of triangle pins.
    pub pin_triangle_side_length: f32,
    /// Pin outline thickness.
    pub pin_line_thickness: f32,
    /// Hover detection radius for pins.
    pub pin_hover_radius: f32,
    /// Pin offset from node edge.
    pub pin_offset: f32,
    /// Mini-map padding from corner.
    pub mini_map_padding: f32,
    /// Mini-map offset from edge.
    pub mini_map_offset: [f32; 2],
    /// Style flags.
    pub flags: StyleFlags,
    /// Snap threshold - how close to grid line before snapping.
    /// Only used when `grid_snapping` is true.
    /// Default: 0.0 (always snap when grid_snapping is enabled)
    pub snap_threshold: f32,
    /// Distance threshold (in pixels) to trigger helper line display.
    /// Default: 5.0
    pub helper_line_threshold: f32,
    /// Style used for link creation preview (drag from pin to mouse).
    /// Default: Bezier
    pub link_creation_style: LinkStyle,
    /// Default marker for link start points (output pins).
    /// Default: None
    pub link_start_marker: LinkMarker,
    /// Default marker for link end points (input pins).
    /// Default: None
    pub link_end_marker: LinkMarker,
    /// Size of link markers in pixels.
    /// Default: 8.0
    pub link_marker_size: f32,
    /// Whether proximity connect is enabled.
    /// Default: false
    pub enable_proximity_connect: bool,
    /// Distance threshold for proximity connection (in pixels).
    /// Pins within this radius are candidates for auto-connect.
    /// Default: 20.0
    pub proximity_connect_radius: f32,
    /// Delay before proximity connect triggers (in seconds).
    /// Set to 0.0 for immediate connection.
    /// Default: 0.3
    pub proximity_connect_delay: f32,
    /// Minimum gap between nodes when overlap prevention is enabled.
    /// Default: 0.0 (nodes can touch but not overlap)
    pub node_overlap_padding: f32,
}

impl Default for Style {
    fn default() -> Self {
        Self::dark()
    }
}

impl Style {
    /// Creates the default dark style.
    pub fn dark() -> Self {
        let mut colors = [[0.0, 0.0, 0.0, 1.0]; ColorStyle::COUNT];

        // Node colors
        colors[ColorStyle::NodeBackground.index()] = [0.15, 0.15, 0.17, 0.95];
        colors[ColorStyle::NodeBackgroundHovered.index()] = [0.20, 0.20, 0.22, 0.95];
        colors[ColorStyle::NodeBackgroundSelected.index()] = [0.18, 0.20, 0.25, 0.95];
        colors[ColorStyle::NodeOutline.index()] = [0.30, 0.30, 0.35, 1.0];

        // Title bar colors
        colors[ColorStyle::TitleBar.index()] = [0.25, 0.25, 0.30, 1.0];
        colors[ColorStyle::TitleBarHovered.index()] = [0.30, 0.30, 0.35, 1.0];
        colors[ColorStyle::TitleBarSelected.index()] = [0.35, 0.40, 0.55, 1.0];

        // Link colors
        colors[ColorStyle::Link.index()] = [0.60, 0.60, 0.70, 0.85];
        colors[ColorStyle::LinkHovered.index()] = [0.80, 0.80, 0.90, 1.0];
        colors[ColorStyle::LinkSelected.index()] = [0.50, 0.60, 0.90, 1.0];
        colors[ColorStyle::LinkDenied.index()] = [0.85, 0.25, 0.25, 0.85];

        // Pin colors
        colors[ColorStyle::Pin.index()] = [0.45, 0.75, 0.45, 1.0];
        colors[ColorStyle::PinHovered.index()] = [1.0, 1.0, 0.5, 1.0];

        // Box selector
        colors[ColorStyle::BoxSelector.index()] = [0.3, 0.5, 0.8, 0.3];
        colors[ColorStyle::BoxSelectorOutline.index()] = [0.5, 0.7, 1.0, 0.8];

        // Grid
        colors[ColorStyle::GridBackground.index()] = [0.08, 0.08, 0.10, 1.0];
        colors[ColorStyle::GridLine.index()] = [0.12, 0.12, 0.14, 1.0];
        colors[ColorStyle::GridLinePrimary.index()] = [0.18, 0.18, 0.20, 1.0];

        // Mini-map
        colors[ColorStyle::MiniMapBackground.index()] = [0.10, 0.10, 0.12, 0.8];
        colors[ColorStyle::MiniMapBackgroundHovered.index()] = [0.12, 0.12, 0.14, 0.9];
        colors[ColorStyle::MiniMapOutline.index()] = [0.30, 0.30, 0.35, 1.0];
        colors[ColorStyle::MiniMapOutlineHovered.index()] = [0.40, 0.40, 0.45, 1.0];
        colors[ColorStyle::MiniMapNodeBackground.index()] = [0.25, 0.25, 0.30, 1.0];
        colors[ColorStyle::MiniMapNodeBackgroundHovered.index()] = [0.35, 0.35, 0.40, 1.0];
        colors[ColorStyle::MiniMapNodeBackgroundSelected.index()] = [0.35, 0.45, 0.65, 1.0];
        colors[ColorStyle::MiniMapNodeOutline.index()] = [0.40, 0.40, 0.45, 1.0];
        colors[ColorStyle::MiniMapLink.index()] = [0.50, 0.50, 0.60, 0.6];
        colors[ColorStyle::MiniMapLinkSelected.index()] = [0.50, 0.60, 0.90, 0.8];
        colors[ColorStyle::MiniMapCanvas.index()] = [0.30, 0.50, 0.80, 0.3];
        colors[ColorStyle::MiniMapCanvasOutline.index()] = [0.40, 0.60, 0.90, 0.8];

        // Helper lines
        colors[ColorStyle::HelperLine.index()] = [0.2, 0.8, 0.9, 0.8]; // Cyan (edge alignment)
        colors[ColorStyle::HelperLineCenter.index()] = [0.2, 0.9, 0.4, 0.8]; // Green (center alignment)

        // Debug colors - bright, distinct colors for visibility
        colors[ColorStyle::DebugBezierP0.index()] = [1.0, 0.2, 0.2, 1.0]; // Red - start point
        colors[ColorStyle::DebugBezierP1.index()] = [0.2, 0.5, 1.0, 1.0]; // Blue - first control
        colors[ColorStyle::DebugBezierP2.index()] = [0.2, 1.0, 0.2, 1.0]; // Green - second control
        colors[ColorStyle::DebugBezierP3.index()] = [1.0, 1.0, 0.2, 1.0]; // Yellow - end point
        colors[ColorStyle::DebugBezierPolygon.index()] = [0.8, 0.8, 0.8, 0.5]; // Gray dashed
        colors[ColorStyle::DebugPinRadius.index()] = [1.0, 0.5, 0.0, 0.4]; // Orange semi-transparent
        colors[ColorStyle::DebugNodeBounds.index()] = [0.5, 0.5, 0.5, 0.6]; // Gray
        colors[ColorStyle::DebugNodeBoundsHovered.index()] = [1.0, 1.0, 0.0, 0.6]; // Yellow
        colors[ColorStyle::DebugNodeBoundsSelected.index()] = [0.3, 0.7, 1.0, 0.6]; // Cyan
        colors[ColorStyle::DebugLinkHitZone.index()] = [1.0, 0.0, 1.0, 0.2]; // Magenta semi-transparent
        colors[ColorStyle::DebugCoordinateText.index()] = [1.0, 1.0, 1.0, 0.9]; // White
        colors[ColorStyle::DebugInteractionText.index()] = [0.9, 0.9, 0.5, 0.9]; // Light yellow

        Self {
            colors,
            grid_spacing: 24.0,
            node_corner_rounding: 4.0,
            node_padding: [8.0, 4.0],
            node_border_thickness: 1.0,
            link_thickness: 2.5,
            link_line_segments_per_length: 0.1,
            link_hover_distance: 5.0,
            pin_circle_radius: 5.0,
            pin_quad_side_length: 8.0,
            pin_triangle_side_length: 10.0,
            pin_line_thickness: 1.5,
            pin_hover_radius: 10.0,
            pin_offset: 0.0,
            mini_map_padding: 8.0,
            mini_map_offset: [4.0, 4.0],
            flags: StyleFlags {
                node_outline: true,
                grid_lines: true,
                grid_snapping: false,
                helper_lines: true,
                snap_to_helper_lines: false,
                prevent_node_overlap: false,
            },
            snap_threshold: 0.0,
            helper_line_threshold: 5.0,
            link_creation_style: LinkStyle::Bezier,
            link_start_marker: LinkMarker::None,
            link_end_marker: LinkMarker::None,
            link_marker_size: 8.0,
            enable_proximity_connect: false,
            proximity_connect_radius: 20.0,
            proximity_connect_delay: 0.3,
            node_overlap_padding: 0.0,
        }
    }

    /// Creates a classic (medium) style.
    pub fn classic() -> Self {
        let mut style = Self::dark();

        style.colors[ColorStyle::NodeBackground.index()] = [0.85, 0.85, 0.85, 0.95];
        style.colors[ColorStyle::NodeBackgroundHovered.index()] = [0.90, 0.90, 0.90, 0.95];
        style.colors[ColorStyle::NodeBackgroundSelected.index()] = [0.80, 0.85, 0.95, 0.95];
        style.colors[ColorStyle::NodeOutline.index()] = [0.40, 0.40, 0.40, 1.0];
        style.colors[ColorStyle::TitleBar.index()] = [0.70, 0.70, 0.75, 1.0];
        style.colors[ColorStyle::GridBackground.index()] = [0.92, 0.92, 0.92, 1.0];
        style.colors[ColorStyle::GridLine.index()] = [0.85, 0.85, 0.85, 1.0];
        style.colors[ColorStyle::GridLinePrimary.index()] = [0.78, 0.78, 0.78, 1.0];

        style
    }

    /// Creates a light style with bright colors.
    pub fn light() -> Self {
        let mut style = Self::dark();

        // Node colors - white/light gray
        style.colors[ColorStyle::NodeBackground.index()] = [0.98, 0.98, 0.98, 1.0];
        style.colors[ColorStyle::NodeBackgroundHovered.index()] = [1.0, 1.0, 1.0, 1.0];
        style.colors[ColorStyle::NodeBackgroundSelected.index()] = [0.90, 0.95, 1.0, 1.0];
        style.colors[ColorStyle::NodeOutline.index()] = [0.60, 0.60, 0.60, 1.0];

        // Title bar - soft blue
        style.colors[ColorStyle::TitleBar.index()] = [0.70, 0.80, 0.90, 1.0];
        style.colors[ColorStyle::TitleBarHovered.index()] = [0.75, 0.85, 0.95, 1.0];
        style.colors[ColorStyle::TitleBarSelected.index()] = [0.65, 0.78, 0.92, 1.0];

        // Links - darker for visibility on light background
        style.colors[ColorStyle::Link.index()] = [0.30, 0.50, 0.70, 1.0];
        style.colors[ColorStyle::LinkHovered.index()] = [0.20, 0.45, 0.75, 1.0];
        style.colors[ColorStyle::LinkSelected.index()] = [0.15, 0.40, 0.80, 1.0];

        // Pins - darker
        style.colors[ColorStyle::Pin.index()] = [0.40, 0.55, 0.70, 1.0];
        style.colors[ColorStyle::PinHovered.index()] = [0.30, 0.50, 0.75, 1.0];

        // Grid - subtle lines on near-white background
        style.colors[ColorStyle::GridBackground.index()] = [0.96, 0.96, 0.97, 1.0];
        style.colors[ColorStyle::GridLine.index()] = [0.90, 0.90, 0.92, 1.0];
        style.colors[ColorStyle::GridLinePrimary.index()] = [0.85, 0.85, 0.88, 1.0];

        // Box selector - semi-transparent blue
        style.colors[ColorStyle::BoxSelector.index()] = [0.40, 0.60, 0.90, 0.15];
        style.colors[ColorStyle::BoxSelectorOutline.index()] = [0.40, 0.60, 0.90, 0.60];

        // Mini-map
        style.colors[ColorStyle::MiniMapBackground.index()] = [0.92, 0.92, 0.94, 0.85];
        style.colors[ColorStyle::MiniMapOutline.index()] = [0.70, 0.70, 0.75, 1.0];
        style.colors[ColorStyle::MiniMapCanvas.index()] = [0.80, 0.85, 0.90, 0.50];

        style
    }

    /// Gets a color by style variable.
    #[inline]
    pub fn get_color(&self, var: ColorStyle) -> Color {
        self.colors[var.index()]
    }

    /// Sets a color by style variable.
    #[inline]
    pub fn set_color(&mut self, var: ColorStyle, color: Color) {
        self.colors[var.index()] = color;
    }
}

/// RAII guard for pushed color styles.
#[allow(dead_code)] // Reserved for future RAII-style API
pub struct ColorStyleToken {
    var: ColorStyle,
}

#[allow(dead_code)] // Reserved for future RAII-style API
impl ColorStyleToken {
    pub(crate) fn new(var: ColorStyle) -> Self {
        Self { var }
    }

    pub(crate) fn var(&self) -> ColorStyle {
        self.var
    }
}

/// RAII guard for pushed style variables.
#[allow(dead_code)] // Reserved for future RAII-style API
pub struct StyleVarToken {
    var: StyleVar,
}

#[allow(dead_code)] // Reserved for future RAII-style API
impl StyleVarToken {
    pub(crate) fn new(var: StyleVar) -> Self {
        Self { var }
    }

    pub(crate) fn var(&self) -> StyleVar {
        self.var
    }
}
