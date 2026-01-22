//! Model-binding traits for automatic node graph rendering.
//!
//! This module provides traits that allow external data models to be rendered
//! automatically by nodal, eliminating the need for manual iteration and reducing
//! integration boilerplate significantly.
//!
//! # Overview
//!
//! The traditional nodal API requires manual iteration:
//!
//! ```ignore
//! // Without GraphModel - must iterate manually
//! imnodes::editor(ui, &mut editor, |mut scope| {
//!     for node in &my_nodes {
//!         scope.add_node(node.id, |mut ns| {
//!             ns.add_titlebar_text(&node.title);
//!             for (i, input) in node.inputs.iter().enumerate() {
//!                 ns.add_input_text(input.id, input.shape, &input.label);
//!             }
//!             // ... etc
//!         });
//!     }
//!     for link in &my_links {
//!         scope.add_link(link.id, link.from, link.to);
//!     }
//! });
//! ```
//!
//! With [`GraphModel`], rendering becomes automatic:
//!
//! ```ignore
//! // With GraphModel - nodes and links rendered automatically
//! imnodes::editor_with_model(ui, &mut editor, &my_graph_model, |scope| {
//!     scope.mini_map(0.15, MiniMapLocation::BottomRight);
//! });
//! ```
//!
//! # Traits
//!
//! - [`GraphModel`]: Core trait for read-only graph access
//! - [`NodeData`]: Data required to render a single node
//! - [`LinkData`]: Data required to render a single link
//! - [`MutableGraphModel`]: Extension for models that can be mutated by user actions
//!
//! # Example Implementation
//!
//! ```ignore
//! use nodal::model::{GraphModel, NodeData, LinkData, PinInfo};
//! use nodal::{NodeId, LinkId, InputPinId, OutputPinId, PinShape};
//!
//! struct MyNode {
//!     id: NodeId,
//!     title: String,
//!     inputs: Vec<MyPin>,
//!     outputs: Vec<MyPin>,
//! }
//!
//! impl NodeData for MyNode {
//!     fn title(&self) -> &str { &self.title }
//!     fn input_count(&self) -> usize { self.inputs.len() }
//!     fn output_count(&self) -> usize { self.outputs.len() }
//!     fn input(&self, index: usize) -> Option<PinInfo> { ... }
//!     fn output(&self, index: usize) -> Option<PinInfo> { ... }
//! }
//!
//! struct MyGraph {
//!     nodes: HashMap<NodeId, MyNode>,
//!     links: HashMap<LinkId, MyLink>,
//! }
//!
//! impl GraphModel for MyGraph {
//!     type Node = MyNode;
//!     type Link = MyLink;
//!
//!     fn nodes(&self) -> impl Iterator<Item = (NodeId, &Self::Node)> {
//!         self.nodes.iter().map(|(&id, n)| (id, n))
//!     }
//!     fn links(&self) -> impl Iterator<Item = (LinkId, &Self::Link)> {
//!         self.links.iter().map(|(&id, l)| (id, l))
//!     }
//!     // ... etc
//! }
//! ```

use crate::style::PinShape;
use crate::types::{Color, InputPinId, LinkId, NodeId, OutputPinId};

// =============================================================================
// ID Generation Traits
// =============================================================================

/// Trait for generating unique node IDs.
///
/// Implement this trait to provide custom ID allocation strategies for nodes.
/// This is useful when you need specific ID schemes (sequential, UUIDs, etc.)
/// or when integrating with external systems that manage IDs.
///
/// # Example
///
/// ```ignore
/// struct MyIdGenerator {
///     next_node_id: i32,
/// }
///
/// impl NodeIdGenerator for MyIdGenerator {
///     fn next_node_id(&mut self) -> NodeId {
///         let id = NodeId::new(self.next_node_id);
///         self.next_node_id += 1;
///         id
///     }
/// }
/// ```
pub trait NodeIdGenerator {
    /// Generate the next unique node ID.
    fn next_node_id(&mut self) -> NodeId;
}

/// Trait for generating unique link IDs.
///
/// Implement this trait to provide custom ID allocation strategies for links.
pub trait LinkIdGenerator {
    /// Generate the next unique link ID.
    fn next_link_id(&mut self) -> LinkId;
}

/// Trait for generating unique pin IDs.
///
/// Implement this trait to provide custom ID allocation strategies for pins.
/// Note that input and output pins share the same ID space to avoid collisions.
pub trait PinIdGenerator {
    /// Generate the next unique input pin ID.
    fn next_input_pin_id(&mut self) -> InputPinId;

    /// Generate the next unique output pin ID.
    fn next_output_pin_id(&mut self) -> OutputPinId;
}

/// Combined trait for generating all types of IDs.
///
/// This is a convenience trait that combines all ID generation traits.
/// Implement this if your model needs to generate all ID types.
///
/// # Example
///
/// ```ignore
/// struct MyGraph {
///     id_counter: i32,
///     // ... graph data
/// }
///
/// impl IdGenerator for MyGraph {
///     fn next_node_id(&mut self) -> NodeId {
///         let id = NodeId::new(self.id_counter);
///         self.id_counter += 1;
///         id
///     }
///
///     fn next_link_id(&mut self) -> LinkId {
///         let id = LinkId::new(self.id_counter);
///         self.id_counter += 1;
///         id
///     }
///
///     fn next_input_pin_id(&mut self) -> InputPinId {
///         let id = InputPinId::new(self.id_counter);
///         self.id_counter += 1;
///         id
///     }
///
///     fn next_output_pin_id(&mut self) -> OutputPinId {
///         let id = OutputPinId::new(self.id_counter);
///         self.id_counter += 1;
///         id
///     }
/// }
/// ```
pub trait IdGenerator: NodeIdGenerator + LinkIdGenerator + PinIdGenerator {}

/// Blanket implementation: anything implementing all three traits implements IdGenerator.
impl<T: NodeIdGenerator + LinkIdGenerator + PinIdGenerator> IdGenerator for T {}

// =============================================================================
// Selection API
// =============================================================================

/// A unified view of the current selection state.
///
/// This struct provides a convenient way to work with both selected nodes
/// and links together, without needing to query them separately.
///
/// # Example
///
/// ```ignore
/// let selection = Selection::from_outer_scope(&outer);
///
/// if selection.is_empty() {
///     println!("Nothing selected");
/// } else {
///     println!("Selected {} nodes and {} links",
///         selection.node_count(),
///         selection.link_count());
/// }
///
/// // Iterate over all selected items
/// for node_id in selection.nodes() {
///     println!("Node {:?} is selected", node_id);
/// }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Selection {
    /// Selected node IDs.
    pub nodes: Vec<NodeId>,
    /// Selected link IDs.
    pub links: Vec<LinkId>,
}

impl Selection {
    /// Create a new empty selection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a selection containing the specified nodes and links.
    pub fn with_items(nodes: Vec<NodeId>, links: Vec<LinkId>) -> Self {
        Self { nodes, links }
    }

    /// Returns true if nothing is selected.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.links.is_empty()
    }

    /// Returns true if any nodes or links are selected.
    #[inline]
    pub fn has_selection(&self) -> bool {
        !self.is_empty()
    }

    /// Returns the number of selected nodes.
    #[inline]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the number of selected links.
    #[inline]
    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// Returns the total number of selected items (nodes + links).
    #[inline]
    pub fn total_count(&self) -> usize {
        self.nodes.len() + self.links.len()
    }

    /// Returns an iterator over selected node IDs.
    pub fn iter_nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.nodes.iter().copied()
    }

    /// Returns an iterator over selected link IDs.
    pub fn iter_links(&self) -> impl Iterator<Item = LinkId> + '_ {
        self.links.iter().copied()
    }

    /// Check if a specific node is in the selection.
    pub fn contains_node(&self, node_id: NodeId) -> bool {
        self.nodes.contains(&node_id)
    }

    /// Check if a specific link is in the selection.
    pub fn contains_link(&self, link_id: LinkId) -> bool {
        self.links.contains(&link_id)
    }

    /// Add a node to the selection.
    pub fn add_node(&mut self, node_id: NodeId) {
        if !self.nodes.contains(&node_id) {
            self.nodes.push(node_id);
        }
    }

    /// Add a link to the selection.
    pub fn add_link(&mut self, link_id: LinkId) {
        if !self.links.contains(&link_id) {
            self.links.push(link_id);
        }
    }

    /// Remove a node from the selection.
    pub fn remove_node(&mut self, node_id: NodeId) {
        self.nodes.retain(|&id| id != node_id);
    }

    /// Remove a link from the selection.
    pub fn remove_link(&mut self, link_id: LinkId) {
        self.links.retain(|&id| id != link_id);
    }

    /// Clear all selected items.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.links.clear();
    }

    /// Returns the single selected node if exactly one node is selected.
    pub fn single_node(&self) -> Option<NodeId> {
        if self.nodes.len() == 1 && self.links.is_empty() {
            Some(self.nodes[0])
        } else {
            None
        }
    }

    /// Returns the single selected link if exactly one link is selected.
    pub fn single_link(&self) -> Option<LinkId> {
        if self.links.len() == 1 && self.nodes.is_empty() {
            Some(self.links[0])
        } else {
            None
        }
    }
}

/// Information about a single pin for rendering.
///
/// This provides all the visual metadata needed to render a pin
/// in the node editor.
#[derive(Debug, Clone)]
pub struct PinInfo {
    /// The pin identifier.
    pub id: i32,
    /// Display label for the pin.
    pub label: String,
    /// Visual shape of the pin.
    pub shape: PinShape,
    /// Optional color override [R, G, B, A].
    /// If None, uses the default style color.
    pub color: Option<Color>,
}

impl PinInfo {
    /// Create a new PinInfo with required fields.
    pub fn new(id: i32, label: impl Into<String>, shape: PinShape) -> Self {
        Self {
            id,
            label: label.into(),
            shape,
            color: None,
        }
    }

    /// Create with a color override.
    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Create an input pin info helper.
    pub fn input(id: InputPinId, label: impl Into<String>, shape: PinShape) -> Self {
        Self::new(id.get(), label, shape)
    }

    /// Create an output pin info helper.
    pub fn output(id: OutputPinId, label: impl Into<String>, shape: PinShape) -> Self {
        Self::new(id.get(), label, shape)
    }
}

/// Data required to render a node.
///
/// Implement this trait for your node type to enable automatic rendering
/// via [`GraphModel`].
///
/// # Required Methods
///
/// - `title()`: The node's display title
/// - `input_count()`, `output_count()`: Number of pins
/// - `input()`, `output()`: Pin info by index
///
/// # Optional Methods
///
/// - `color()`: Override node background color
/// - `render_content()`: Custom ImGui content inside the node
pub trait NodeData {
    /// The node's display title.
    fn title(&self) -> &str;

    /// Number of input pins on this node.
    fn input_count(&self) -> usize;

    /// Get input pin information by index.
    ///
    /// Returns `None` if index is out of bounds.
    fn input(&self, index: usize) -> Option<PinInfo>;

    /// Number of output pins on this node.
    fn output_count(&self) -> usize;

    /// Get output pin information by index.
    ///
    /// Returns `None` if index is out of bounds.
    fn output(&self, index: usize) -> Option<PinInfo>;

    /// Optional node background color override.
    ///
    /// Returns `None` to use the default style color.
    fn color(&self) -> Option<Color> {
        None
    }

    /// Optional custom content to render inside the node.
    ///
    /// This is called after the titlebar and pins are rendered.
    /// Use it for sliders, graphs, previews, or other custom widgets.
    ///
    /// **Note**: Custom content does not affect pin layout. For proper
    /// alignment, consider using static attributes instead.
    #[allow(unused_variables)]
    fn render_content(&self, ui: &dear_imgui_rs::Ui) {
        // Default: no custom content
    }
}

/// Data required to render a link.
///
/// Implement this trait for your link/edge type to enable automatic
/// link rendering via [`GraphModel`].
pub trait LinkData {
    /// The output pin where this link starts.
    fn start_pin(&self) -> OutputPinId;

    /// The input pin where this link ends.
    fn end_pin(&self) -> InputPinId;

    /// Optional link color override.
    ///
    /// Returns `None` to use the default style color.
    fn color(&self) -> Option<Color> {
        None
    }

    /// Optional link thickness override.
    ///
    /// Returns `None` to use the default style thickness.
    fn thickness(&self) -> Option<f32> {
        None
    }
}

/// A graph model that can be rendered by nodal.
///
/// Implement this trait for your graph data structure to enable
/// automatic node and link rendering without manual iteration.
///
/// # Type Parameters
///
/// - `Node`: Your node type, must implement [`NodeData`]
/// - `Link`: Your link type, must implement [`LinkData`]
///
/// # Example
///
/// ```ignore
/// impl GraphModel for MyGraph {
///     type Node = MyNode;
///     type Link = MyLink;
///
///     fn nodes(&self) -> impl Iterator<Item = (NodeId, &Self::Node)> {
///         self.nodes.iter().map(|(&id, node)| (id, node))
///     }
///
///     fn links(&self) -> impl Iterator<Item = (LinkId, &Self::Link)> {
///         self.links.iter().map(|(&id, link)| (id, link))
///     }
///
///     fn get_node(&self, id: NodeId) -> Option<&Self::Node> {
///         self.nodes.get(&id)
///     }
///
///     fn get_link(&self, id: LinkId) -> Option<&Self::Link> {
///         self.links.get(&id)
///     }
/// }
/// ```
pub trait GraphModel {
    /// The node data type.
    type Node: NodeData;

    /// The link data type.
    type Link: LinkData;

    /// Iterate over all nodes in the model.
    ///
    /// Returns pairs of (NodeId, &Node) for each node in the graph.
    fn nodes(&self) -> impl Iterator<Item = (NodeId, &Self::Node)>;

    /// Iterate over all links in the model.
    ///
    /// Returns pairs of (LinkId, &Link) for each link in the graph.
    fn links(&self) -> impl Iterator<Item = (LinkId, &Self::Link)>;

    /// Get a specific node by ID.
    fn get_node(&self, id: NodeId) -> Option<&Self::Node>;

    /// Get a specific link by ID.
    fn get_link(&self, id: LinkId) -> Option<&Self::Link>;

    /// Get the number of nodes in the model.
    ///
    /// Default implementation counts the nodes iterator.
    fn node_count(&self) -> usize {
        self.nodes().count()
    }

    /// Get the number of links in the model.
    ///
    /// Default implementation counts the links iterator.
    fn link_count(&self) -> usize {
        self.links().count()
    }
}

/// Extension of [`GraphModel`] for models that can be mutated by user actions.
///
/// Implement this trait to enable automatic event handling. When the user
/// creates or destroys links, or deletes nodes, the corresponding methods
/// are called automatically.
///
/// # Example
///
/// ```ignore
/// impl MutableGraphModel for MyGraph {
///     // ... GraphModel methods ...
///
///     fn on_link_created(&mut self, from: OutputPinId, to: InputPinId) -> Option<LinkId> {
///         let id = self.next_link_id();
///         self.links.insert(id, MyLink { from, to });
///         Some(id)
///     }
///
///     fn on_link_destroyed(&mut self, id: LinkId) {
///         self.links.remove(&id);
///     }
///
///     fn on_node_destroyed(&mut self, id: NodeId) {
///         // Remove node and all connected links
///         self.nodes.remove(&id);
///         self.links.retain(|_, link| {
///             !self.is_connected_to(link, id)
///         });
///     }
/// }
/// ```
pub trait MutableGraphModel: GraphModel {
    /// Called when a link is created by the user.
    ///
    /// The implementation should:
    /// 1. Validate the connection (optional)
    /// 2. Add the link to the model
    /// 3. Return the new LinkId, or None to reject
    ///
    /// # Returns
    ///
    /// - `Some(LinkId)`: Link was created successfully
    /// - `None`: Link creation was rejected
    fn on_link_created(&mut self, from: OutputPinId, to: InputPinId) -> Option<LinkId>;

    /// Called when a link is destroyed by the user.
    ///
    /// The implementation should remove the link from the model.
    fn on_link_destroyed(&mut self, id: LinkId);

    /// Called when a node is destroyed by the user.
    ///
    /// The implementation should:
    /// 1. Remove the node from the model
    /// 2. Remove any links connected to the node
    fn on_node_destroyed(&mut self, id: NodeId);

    /// Called when nodes are moved by the user.
    ///
    /// Default implementation does nothing. Override if you need to
    /// persist node positions.
    ///
    /// # Arguments
    ///
    /// - `moves`: Slice of (NodeId, new_position) pairs
    #[allow(unused_variables)]
    fn on_nodes_moved(&mut self, moves: &[(NodeId, [f32; 2])]) {
        // Default: ignore position changes
    }

    /// Called when a copy is requested.
    ///
    /// Default returns None (copy not supported). Override to enable
    /// copy/paste functionality.
    ///
    /// # Returns
    ///
    /// Serialized data representing the selected nodes, or None if
    /// copy is not supported.
    #[allow(unused_variables)]
    fn on_copy(&self, nodes: &[NodeId]) -> Option<Vec<u8>> {
        None
    }

    /// Called when a paste is requested.
    ///
    /// Default returns empty vec (paste not supported). Override to enable
    /// copy/paste functionality.
    ///
    /// # Arguments
    ///
    /// - `data`: Serialized data from a previous `on_copy` call
    /// - `offset`: Position offset for pasted nodes
    ///
    /// # Returns
    ///
    /// List of newly created node IDs.
    #[allow(unused_variables)]
    fn on_paste(&mut self, data: &[u8], offset: [f32; 2]) -> Vec<NodeId> {
        Vec::new()
    }

    /// Called when a duplicate is requested.
    ///
    /// Default implementation uses on_copy + on_paste. Override for
    /// custom duplicate behavior.
    fn on_duplicate(&mut self, nodes: &[NodeId], offset: [f32; 2]) -> Vec<NodeId> {
        if let Some(data) = self.on_copy(nodes) {
            self.on_paste(&data, offset)
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    // Test implementations
    struct TestPin {
        id: i32,
        label: String,
    }

    struct TestNode {
        title: String,
        inputs: Vec<TestPin>,
        outputs: Vec<TestPin>,
    }

    impl NodeData for TestNode {
        fn title(&self) -> &str {
            &self.title
        }

        fn input_count(&self) -> usize {
            self.inputs.len()
        }

        fn input(&self, index: usize) -> Option<PinInfo> {
            self.inputs.get(index).map(|p| PinInfo {
                id: p.id,
                label: p.label.clone(),
                shape: PinShape::CircleFilled,
                color: None,
            })
        }

        fn output_count(&self) -> usize {
            self.outputs.len()
        }

        fn output(&self, index: usize) -> Option<PinInfo> {
            self.outputs.get(index).map(|p| PinInfo {
                id: p.id,
                label: p.label.clone(),
                shape: PinShape::TriangleFilled,
                color: None,
            })
        }
    }

    struct TestLink {
        from: OutputPinId,
        to: InputPinId,
    }

    impl LinkData for TestLink {
        fn start_pin(&self) -> OutputPinId {
            self.from
        }

        fn end_pin(&self) -> InputPinId {
            self.to
        }
    }

    struct TestGraph {
        nodes: HashMap<NodeId, TestNode>,
        links: HashMap<LinkId, TestLink>,
    }

    impl GraphModel for TestGraph {
        type Node = TestNode;
        type Link = TestLink;

        fn nodes(&self) -> impl Iterator<Item = (NodeId, &Self::Node)> {
            self.nodes.iter().map(|(&id, n)| (id, n))
        }

        fn links(&self) -> impl Iterator<Item = (LinkId, &Self::Link)> {
            self.links.iter().map(|(&id, l)| (id, l))
        }

        fn get_node(&self, id: NodeId) -> Option<&Self::Node> {
            self.nodes.get(&id)
        }

        fn get_link(&self, id: LinkId) -> Option<&Self::Link> {
            self.links.get(&id)
        }
    }

    #[test]
    fn test_pin_info_creation() {
        let pin = PinInfo::new(1, "Test", PinShape::CircleFilled);
        assert_eq!(pin.id, 1);
        assert_eq!(pin.label, "Test");
        assert!(pin.color.is_none());

        let colored = pin.with_color([1.0, 0.0, 0.0, 1.0]);
        assert!(colored.color.is_some());
    }

    #[test]
    fn test_graph_model_impl() {
        let mut graph = TestGraph {
            nodes: HashMap::new(),
            links: HashMap::new(),
        };

        let node_id = NodeId::new(1);
        graph.nodes.insert(
            node_id,
            TestNode {
                title: "Test Node".to_string(),
                inputs: vec![TestPin {
                    id: 100,
                    label: "In".to_string(),
                }],
                outputs: vec![TestPin {
                    id: 200,
                    label: "Out".to_string(),
                }],
            },
        );

        assert_eq!(graph.node_count(), 1);
        assert_eq!(graph.link_count(), 0);

        let node = graph.get_node(node_id).unwrap();
        assert_eq!(node.title(), "Test Node");
        assert_eq!(node.input_count(), 1);
        assert_eq!(node.output_count(), 1);

        let input_info = node.input(0).unwrap();
        assert_eq!(input_info.label, "In");
        assert_eq!(input_info.shape, PinShape::CircleFilled);
    }
}
