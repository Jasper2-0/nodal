//! Rendering functions for the node editor.
//!
//! This module provides all drawing functionality for the node graph editor,
//! organized into logical submodules:
//!
//! - [`grid`] - Background grid drawing
//! - [`nodes`] - Node and pin rendering
//! - [`links`] - Link/edge rendering with various styles
//! - [`minimap`] - Mini-map overview rendering
//! - [`markers`] - Link endpoint markers (arrows, circles, diamonds)
//!
//! # Architecture
//!
//! All rendering functions take an imgui `DrawListMut` and draw directly to it.
//! The rendering pipeline is:
//!
//! 1. Grid background
//! 2. Links (behind nodes)
//! 3. Link creation preview
//! 4. Box selection
//! 5. Helper lines
//! 6. Nodes
//! 7. Pins
//! 8. Mini-map (on top)
//!
//! # Coordinate Systems
//!
//! - **Screen space**: Absolute pixel coordinates on screen
//! - **Editor space**: Relative to canvas origin
//! - **Grid space**: Logical coordinates for node positions (affected by panning)

mod debug;
mod grid;
mod links;
mod markers;
mod minimap;
mod nodes;

// Re-export all public items
pub use debug::*;
pub use grid::*;
pub use links::*;
pub use markers::*;
pub use minimap::*;
pub use nodes::*;
