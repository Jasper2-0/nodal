//! # nodal
//!
//! A pure Rust node editor for imgui-rs, inspired by [imnodes](https://github.com/Nelarius/imnodes).
//!
//! This library provides an immediate-mode node editor that integrates seamlessly with imgui-rs.
//! Unlike the original imnodes (C++) or its bindings, this is a pure Rust implementation with
//! no C/C++ dependencies.
//!
//! # Overview
//!
//! `nodal` provides a scope-based API for building node graphs within imgui windows.
//! The API follows Rust idioms with closure-based scopes instead of Begin/End pairs, ensuring
//! proper nesting at compile time.
//!
//! The library handles:
//! - Node rendering with customizable styles
//! - Pin (input/output attribute) rendering and positioning
//! - Bezier curve links between pins
//! - User interaction (dragging, selection, link creation)
//! - Mini-map for navigation
//! - State serialization for save/load
//!
//! # Features
//!
//! - **Pure Rust**: No C++ compilation or FFI bindings required
//! - **Immediate Mode**: Matches imgui's paradigm - rebuild UI every frame
//! - **Scope-based API**: Type-safe nested scopes for editor, nodes, and attributes
//! - **Full Interaction**: Node dragging, link creation, box selection, panning
//! - **Customizable Styling**: Colors, pin shapes, and layout parameters
//! - **Event Queries**: Detect link creation, destruction, hover, and selection
//! - **Mini-map**: Optional overview for large graphs with click-to-navigate
//! - **Serialization**: Save and load editor state in INI format
//!
//! # Quick Start
//!
//! ```ignore
//! use nodal::{self as imnodes, PinShape};
//!
//! // One-time setup (store these in your application state)
//! let ctx = imnodes::Context::new();
//! let mut editor = ctx.create_editor();
//! let mut id_gen = editor.new_identifier_generator();
//!
//! // Generate IDs once (store these with your graph data)
//! let node1 = id_gen.next_node();
//! let out_pin = id_gen.next_output_pin();
//! let node2 = id_gen.next_node();
//! let in_pin = id_gen.next_input_pin();
//!
//! // Per-frame rendering (call this in your imgui frame loop)
//! let outer = imnodes::editor(ui, &mut editor, |mut scope| {
//!     // Add nodes
//!     scope.add_node(node1, |mut node| {
//!         node.add_titlebar(|| ui.text("Source"));
//!         node.add_output(out_pin, PinShape::CircleFilled, || ui.text("out"));
//!     });
//!
//!     scope.add_node(node2, |mut node| {
//!         node.add_titlebar(|| ui.text("Destination"));
//!         node.add_input(in_pin, PinShape::CircleFilled, || ui.text("in"));
//!     });
//!
//!     // Draw existing links from your graph data
//!     for link in &links {
//!         scope.add_link(link.id, link.start_pin, link.end_pin);
//!     }
//! });
//!
//! // Handle events after the editor scope
//! if let Some(link) = outer.links_created() {
//!     // User connected two pins - add to your graph data
//!     println!("New link: {:?} -> {:?}", link.start_pin, link.end_pin);
//! }
//!
//! for link_id in outer.get_destroyed_links() {
//!     // User deleted a link - remove from your graph data
//!     println!("Link destroyed: {:?}", link_id);
//! }
//! ```
//!
//! # Architecture
//!
//! The library follows a three-tier architecture:
//!
//! 1. **Context Layer** ([`Context`], [`EditorContext`]): Manages global and per-editor state
//! 2. **Scope Layer** ([`editor`], [`EditorScope`], [`NodeScope`]): Provides the immediate-mode API
//! 3. **Query Layer** ([`OuterScope`]): Returns events after rendering completes
//!
//! # Coordinate Systems
//!
//! The editor uses three coordinate systems:
//!
//! - **Screen Space**: Absolute window coordinates (pixels from top-left of window)
//! - **Editor Space**: Relative to the editor canvas origin (top-left of the node editor widget)
//! - **Grid Space**: Logical coordinates adjusted by panning (use this for saving node positions)
//!
//! When saving/loading node positions, always use [`CoordinateSystem::GridSpace`] to ensure
//! positions are independent of where the editor is placed in the window.
//!
//! # Styling
//!
//! Customize appearance through the [`Style`] struct:
//!
//! ```ignore
//! let style = editor.get_style();
//!
//! // Use a preset theme
//! *style = Style::dark();  // or Style::light(), Style::classic()
//!
//! // Or customize individual colors
//! style.set_color(ColorStyle::NodeBackground, [0.2, 0.2, 0.2, 1.0]);
//!
//! // Adjust dimensions
//! style.grid_spacing = 32.0;
//! style.node_corner_rounding = 8.0;
//! ```
//!
//! # Comparison with imnodes (C++)
//!
//! | Feature | imnodes (C++) | nodal (Rust) |
//! |---------|---------------|----------------------|
//! | Dependencies | C++ compiler, cimnodes | Pure Rust, imgui only |
//! | Build complexity | Complex (C++ toolchain) | Simple (cargo build) |
//! | API style | Begin/End pairs | Scope closures |
//! | Platform support | Via bindings | Native Rust |
//! | Type safety | Runtime checks | Compile-time enforcement |
//!
//! # Module Organization
//!
//! The public API is re-exported at the crate root. Key types include:
//!
//! - **Context**: [`Context`], [`EditorContext`] - Application and editor state
//! - **Scopes**: [`editor`], [`EditorScope`], [`NodeScope`], [`OuterScope`] - Immediate-mode API
//! - **Style**: [`Style`], [`ColorStyle`], [`PinShape`] - Visual customization
//! - **Types**: [`NodeId`], [`InputPinId`], [`OutputPinId`], [`LinkId`] - Strongly-typed identifiers

mod context;
mod debug;
mod error;
mod interaction;
pub mod model;
mod render;
mod scopes;
mod serialize;
mod state;
mod style;
mod types;

// Re-export public API
pub use context::{AttributeFlags, Context, EditorContext, IdentifierGenerator, ModifierKey, IO};
pub use debug::{DebugFlags, DebugLevel, DebugOptions};
pub use error::{Error, ParseError, Result, StateError};
pub use scopes::{editor, editor_with_model, editor_with_mutable_model, EditorScope, NodeScope, OuterScope};
pub use style::{ColorStyle, MiniMapLocation, PinShape, Style, StyleFlags, StyleVar};
pub use types::{
    AttributeId, Color, ConnectionResult, CoordinateSystem, FitViewOptions, InputPinId, Link,
    LinkId, LinkMarker, LinkStyle, NodeId, OutputPinId, PinId, Vec2,
};

// Re-export state types for testing and advanced usage
pub use state::{AlignmentType, EditorState, HelperLineState, LinkData, NodeData, PinData};

// Re-export scopes module for accessing sizing functions
pub mod scopes_pub {
    pub use crate::scopes::{calculate_node_height, calculate_node_width, MIN_NODE_WIDTH};
}

// Re-export interaction types for testing and advanced usage
pub use state::{BoxSelectionState, ClickInteraction, LinkCreationState};

// Re-export interaction functions for testing
pub mod interaction_pub {
    pub use crate::interaction::hover::update_hover_state;
    pub use crate::interaction::box_selection::{
        start_box_selection, handle_box_selection,
    };
    pub use crate::interaction::link_creation::start_from_pin;
    pub use crate::interaction::drag::{start_node_drag, handle_node_drag};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identifier_generator() {
        let ctx = Context::new();
        let editor = ctx.create_editor();
        let mut gen = editor.new_identifier_generator();

        let n1 = gen.next_node();
        let n2 = gen.next_node();
        assert_ne!(n1, n2);

        let p1 = gen.next_input_pin();
        let p2 = gen.next_output_pin();
        assert_ne!(p1.get(), p2.get());

        let l1 = gen.next_link();
        let l2 = gen.next_link();
        assert_ne!(l1, l2);
    }

    #[test]
    fn test_style_colors() {
        let mut style = Style::dark();
        let original = style.get_color(ColorStyle::NodeBackground);

        style.set_color(ColorStyle::NodeBackground, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(style.get_color(ColorStyle::NodeBackground), [1.0, 0.0, 0.0, 1.0]);

        style.set_color(ColorStyle::NodeBackground, original);
        assert_eq!(style.get_color(ColorStyle::NodeBackground), original);
    }

    #[test]
    fn test_coordinate_conversion() {
        let mut state = state::EditorState::new();
        state.panning = [100.0, 50.0];
        state.canvas_origin = [200.0, 100.0];

        let grid_pos = [10.0, 20.0];
        let editor_pos = state.grid_to_editor(grid_pos);
        assert_eq!(editor_pos, [110.0, 70.0]);

        let screen_pos = state.editor_to_screen(editor_pos);
        assert_eq!(screen_pos, [310.0, 170.0]);

        // Round trip
        let back = state.screen_to_grid(screen_pos);
        assert!((back[0] - grid_pos[0]).abs() < 0.001);
        assert!((back[1] - grid_pos[1]).abs() < 0.001);
    }
}
