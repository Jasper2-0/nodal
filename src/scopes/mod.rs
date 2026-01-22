//! Scope-based API for building the node editor UI.
//!
//! This module provides the immediate-mode API for constructing and querying node graphs.
//! The API uses nested scopes (closures) to ensure proper structure at compile time.
//!
//! # Scope Hierarchy
//!
//! ```text
//! editor()           → EditorScope    (add nodes, links, mini-map)
//!   └─ add_node()    → NodeScope      (add title, pins, attributes)
//!       ├─ add_input()               (input pin on left)
//!       ├─ add_output()              (output pin on right)
//!       └─ add_static_attribute()    (non-connectable content)
//!   └─ add_link()                    (connect output to input)
//! → OuterScope                        (query events after rendering)
//! ```
//!
//! # Submodules
//!
//! - [`editor`] - Main `editor()` function and `EditorScope`
//! - [`node`] - `NodeScope` for building individual nodes
//! - [`outer`] - `OuterScope` for querying events after rendering
//!
//! # Example
//!
//! ```ignore
//! // The editor() function takes a closure that receives EditorScope
//! let outer = imnodes::editor(ui, &mut editor, |mut scope| {
//!     // Add a source node with one output
//!     scope.add_node(source_id, |mut node| {
//!         node.add_titlebar_text("Source");
//!         node.add_output(out_pin, PinShape::CircleFilled, || {
//!             ui.text("output");
//!         });
//!     });
//!
//!     // Add a destination node with one input
//!     scope.add_node(dest_id, |mut node| {
//!         node.add_titlebar_text("Destination");
//!         node.add_input(in_pin, PinShape::CircleFilled, || {
//!             ui.text("input");
//!         });
//!     });
//!
//!     // Draw existing links from your data
//!     for link in &my_links {
//!         scope.add_link(link.id, link.output, link.input);
//!     }
//!
//!     // Optional: add a mini-map
//!     scope.mini_map(0.2, MiniMapLocation::BottomRight);
//! });
//!
//! // Query events after the editor scope completes
//! if let Some(link) = outer.links_created() {
//!     my_links.push(MyLink::new(link.start_pin, link.end_pin));
//! }
//!
//! for destroyed_id in outer.get_destroyed_links() {
//!     my_links.retain(|l| l.id != *destroyed_id);
//! }
//! ```

mod editor;
mod node;
mod outer;
mod render_all;

pub use editor::*;
pub use node::*;
pub use outer::*;

// Re-export sizing functions for testing
pub use editor::{calculate_node_height, calculate_node_width, MIN_NODE_WIDTH};
