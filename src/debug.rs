//! Debug visualization for the node editor.
//!
//! Provides toggleable overlays to visualize internal state for debugging
//! link routing, interaction issues, and coordinate transformations.
//!
//! # Usage
//!
//! ```ignore
//! // Enable specific debug visualizations
//! editor.debug.show_bezier_controls = true;
//! editor.debug.show_pin_radii = true;
//!
//! // Or use a preset level
//! editor.debug.level = DebugLevel::Basic;
//! ```

/// Debug visualization level presets.
///
/// Sets reasonable defaults for common debugging scenarios.
/// Individual flags can still override these after setting a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DebugLevel {
    /// No debug visualization (default).
    #[default]
    None,
    /// Basic geometry: bounds, pins, bezier controls.
    Basic,
    /// Detailed: adds hit zones, coordinates, helper line bounds.
    Detailed,
    /// Full: everything including interaction state.
    Full,
}

/// Granular debug visualization flags.
///
/// Enable specific visualizations for targeted debugging.
#[derive(Debug, Clone, Default)]
pub struct DebugFlags {
    /// Show bezier curve control points (P0, P1, P2, P3) and control polygon.
    pub show_bezier_controls: bool,
    /// Show pin center points and hover detection radii.
    pub show_pin_radii: bool,
    /// Show node bounding boxes with selection state colors.
    pub show_node_bounds: bool,
    /// Show link hover detection zones as tubes around links.
    pub show_link_hit_zones: bool,
    /// Show helper line detection bounds and alignment info.
    pub show_helper_line_bounds: bool,
    /// Show coordinate system info overlay (screen/editor/grid).
    pub show_coordinate_info: bool,
    /// Show current interaction state (click mode, drag info).
    pub show_interaction_state: bool,
    /// Show link creation state (snap target, validation).
    pub show_link_creation_state: bool,
}

impl DebugFlags {
    /// Creates flags with all visualizations disabled.
    pub fn none() -> Self {
        Self::default()
    }

    /// Creates flags for basic debugging (geometry only).
    pub fn basic() -> Self {
        Self {
            show_bezier_controls: true,
            show_pin_radii: true,
            show_node_bounds: true,
            ..Default::default()
        }
    }

    /// Creates flags for detailed debugging.
    pub fn detailed() -> Self {
        Self {
            show_bezier_controls: true,
            show_pin_radii: true,
            show_node_bounds: true,
            show_link_hit_zones: true,
            show_helper_line_bounds: true,
            show_coordinate_info: true,
            ..Default::default()
        }
    }

    /// Creates flags with all visualizations enabled.
    pub fn full() -> Self {
        Self {
            show_bezier_controls: true,
            show_pin_radii: true,
            show_node_bounds: true,
            show_link_hit_zones: true,
            show_helper_line_bounds: true,
            show_coordinate_info: true,
            show_interaction_state: true,
            show_link_creation_state: true,
        }
    }

    /// Returns true if any debug visualization is enabled.
    pub fn any_enabled(&self) -> bool {
        self.show_bezier_controls
            || self.show_pin_radii
            || self.show_node_bounds
            || self.show_link_hit_zones
            || self.show_helper_line_bounds
            || self.show_coordinate_info
            || self.show_interaction_state
            || self.show_link_creation_state
    }
}

/// Combined debug configuration.
///
/// Use `level` for quick presets, or set individual `flags` for fine control.
/// When `level` is not `None`, it overrides the flags. Set `level = None` to
/// use custom flags.
#[derive(Debug, Clone, Default)]
pub struct DebugOptions {
    /// Debug level preset. Set to `None` to use custom flags.
    pub level: DebugLevel,
    /// Custom debug flags (used when level is `None`).
    pub flags: DebugFlags,
}

impl DebugOptions {
    /// Returns the effective debug flags based on level and custom flags.
    pub fn effective_flags(&self) -> DebugFlags {
        match self.level {
            DebugLevel::None => self.flags.clone(),
            DebugLevel::Basic => DebugFlags::basic(),
            DebugLevel::Detailed => DebugFlags::detailed(),
            DebugLevel::Full => DebugFlags::full(),
        }
    }

    /// Returns true if any debug visualization is enabled.
    pub fn any_enabled(&self) -> bool {
        self.level != DebugLevel::None || self.flags.any_enabled()
    }

    /// Enables basic debug level.
    pub fn enable_basic(&mut self) {
        self.level = DebugLevel::Basic;
    }

    /// Enables detailed debug level.
    pub fn enable_detailed(&mut self) {
        self.level = DebugLevel::Detailed;
    }

    /// Enables full debug level.
    pub fn enable_full(&mut self) {
        self.level = DebugLevel::Full;
    }

    /// Disables all debug visualizations.
    pub fn disable(&mut self) {
        self.level = DebugLevel::None;
        self.flags = DebugFlags::none();
    }
}
