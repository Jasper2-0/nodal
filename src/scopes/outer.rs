//! Outer scope for querying events after rendering.
//!
//! The `OuterScope` is returned by `editor()` and provides methods to query
//! what events occurred during the frame, such as link creation, node deletion,
//! and keyboard shortcuts.

use crate::context::EditorContext;
use crate::model::Selection;
use crate::types::*;

/// Scope returned after `editor()` for querying events.
///
/// This scope provides read-only access to events that occurred during the
/// frame, including:
/// - Links created or destroyed
/// - Nodes destroyed
/// - Hover state
/// - Selection state
/// - Clipboard operations (copy, cut, paste, duplicate)
/// - Undo/redo requests
///
/// # Example
///
/// ```ignore
/// let outer = imnodes::editor(ui, &mut ctx, |scope| { /* ... */ });
///
/// // Check for new links
/// if let Some(link) = outer.links_created() {
///     my_links.push(link);
/// }
///
/// // Check for deleted links
/// for link_id in outer.get_destroyed_links() {
///     my_links.retain(|l| l.id != *link_id);
/// }
///
/// // Handle clipboard
/// if outer.copy_requested() {
///     // Copy selected nodes to clipboard
/// }
/// ```
pub struct OuterScope<'a> {
    ctx: &'a EditorContext,
}

impl<'a> OuterScope<'a> {
    /// Creates a new OuterScope.
    pub(crate) fn new(ctx: &'a EditorContext) -> Self {
        Self { ctx }
    }

    //=========================================================================
    // Link Events
    //=========================================================================

    /// Returns information about a link created this frame, if any.
    ///
    /// A link is created when the user successfully drags from one pin
    /// to a compatible pin.
    ///
    /// **Preferred**: Use [`link_created()`](Self::link_created) for consistency.
    pub fn links_created(&self) -> Option<Link> {
        self.ctx.state.created_link
    }

    /// Returns information about a link created this frame, if any.
    ///
    /// A link is created when the user successfully drags from one pin
    /// to a compatible pin.
    #[inline]
    pub fn link_created(&self) -> Option<Link> {
        self.ctx.state.created_link
    }

    /// Returns the IDs of links destroyed this frame.
    ///
    /// Links can be destroyed by:
    /// - Pressing Delete/Backspace while selected
    /// - Detaching a link by clicking on a connected pin
    ///
    /// **Preferred**: Use [`destroyed_links()`](Self::destroyed_links) for consistency.
    pub fn get_destroyed_links(&self) -> &[LinkId] {
        &self.ctx.state.destroyed_links
    }

    /// Returns the IDs of links destroyed this frame.
    ///
    /// Links can be destroyed by:
    /// - Pressing Delete/Backspace while selected
    /// - Detaching a link by clicking on a connected pin
    #[inline]
    pub fn destroyed_links(&self) -> &[LinkId] {
        &self.ctx.state.destroyed_links
    }

    /// Returns the pin from which a link drag started this frame, if any.
    pub fn from_where_link_started(&self) -> Option<PinId> {
        self.ctx.state.link_started
    }

    /// Returns the pin from which a link drag started this frame, if any.
    #[inline]
    pub fn link_started(&self) -> Option<PinId> {
        self.ctx.state.link_started
    }

    /// Returns the pin from which a link was dropped without connecting, if any.
    pub fn from_where_link_dropped(&self, _including_detached: bool) -> Option<PinId> {
        self.ctx.state.link_dropped
    }

    /// Returns the pin from which a link was dropped without connecting, if any.
    #[inline]
    pub fn link_dropped(&self) -> Option<PinId> {
        self.ctx.state.link_dropped
    }

    //=========================================================================
    // Node Events
    //=========================================================================

    /// Returns the IDs of nodes destroyed this frame.
    ///
    /// Nodes are destroyed when the user presses Delete/Backspace while
    /// they are selected.
    ///
    /// **Preferred**: Use [`destroyed_nodes()`](Self::destroyed_nodes) for consistency.
    pub fn get_destroyed_nodes(&self) -> &[NodeId] {
        &self.ctx.state.destroyed_nodes
    }

    /// Returns the IDs of nodes destroyed this frame.
    ///
    /// Nodes are destroyed when the user presses Delete/Backspace while
    /// they are selected.
    #[inline]
    pub fn destroyed_nodes(&self) -> &[NodeId] {
        &self.ctx.state.destroyed_nodes
    }

    //=========================================================================
    // Hover State
    //=========================================================================

    /// Returns the currently hovered node, if any.
    ///
    /// **Preferred**: Use [`hovered_node()`](Self::hovered_node) for consistency.
    pub fn get_hovered_node(&self) -> Option<NodeId> {
        self.ctx.state.hovered_node
    }

    /// Returns the currently hovered node, if any.
    #[inline]
    pub fn hovered_node(&self) -> Option<NodeId> {
        self.ctx.state.hovered_node
    }

    /// Returns the currently hovered pin, if any.
    ///
    /// **Preferred**: Use [`hovered_pin()`](Self::hovered_pin) for consistency.
    pub fn get_hovered_pin(&self) -> Option<PinId> {
        self.ctx.state.hovered_pin
    }

    /// Returns the currently hovered pin, if any.
    #[inline]
    pub fn hovered_pin(&self) -> Option<PinId> {
        self.ctx.state.hovered_pin
    }

    /// Returns the currently hovered link, if any.
    ///
    /// **Preferred**: Use [`hovered_link()`](Self::hovered_link) for consistency.
    pub fn get_hovered_link(&self) -> Option<LinkId> {
        self.ctx.state.hovered_link
    }

    /// Returns the currently hovered link, if any.
    #[inline]
    pub fn hovered_link(&self) -> Option<LinkId> {
        self.ctx.state.hovered_link
    }

    /// Checks if a specific node is hovered.
    pub fn is_node_hovered(&self, node_id: NodeId) -> bool {
        self.ctx.state.hovered_node == Some(node_id)
    }

    /// Checks if a specific link is hovered.
    pub fn is_link_hovered(&self, link_id: LinkId) -> bool {
        self.ctx.state.hovered_link == Some(link_id)
    }

    /// Checks if a specific pin is hovered.
    #[inline]
    pub fn is_pin_hovered(&self, pin_id: PinId) -> bool {
        self.ctx.state.hovered_pin == Some(pin_id)
    }

    /// Returns the pin value delta if user is dragging an input pin to adjust its value.
    ///
    /// Returns `Some((pin_id, delta))` where delta is the change requested this frame.
    /// The delta is based on vertical mouse movement: up = positive (increase), down = negative (decrease).
    ///
    /// The application should apply this delta to the pin's default value, scaled appropriately
    /// for the parameter's range.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if let Some((pin_id, delta)) = outer.pin_value_delta() {
    ///     let current = get_pin_default(pin_id);
    ///     let new_value = (current + delta * sensitivity).clamp(min, max);
    ///     set_pin_default(pin_id, new_value);
    /// }
    /// ```
    #[inline]
    pub fn pin_value_delta(&self) -> Option<(InputPinId, f32)> {
        self.ctx.state.pin_value_delta
    }

    /// Returns the pin currently being dragged for value adjustment, if any.
    ///
    /// This is useful for showing a tooltip during the drag operation, since
    /// the regular `hovered_pin()` will return `None` once the mouse moves
    /// away from the pin.
    ///
    /// # Example
    ///
    /// ```ignore
    /// // Show tooltip for hovered pin OR actively dragged pin
    /// let tooltip_pin = outer.hovered_pin()
    ///     .or_else(|| outer.value_drag_pin().map(|id| PinId(id.0)));
    /// if let Some(pin_id) = tooltip_pin {
    ///     // Show tooltip...
    /// }
    /// ```
    #[inline]
    pub fn value_drag_pin(&self) -> Option<InputPinId> {
        use crate::state::ClickInteraction;
        match self.ctx.state.click_interaction {
            ClickInteraction::PinValueDrag => {
                self.ctx.state.pin_value_drag.pin_id.map(|p| InputPinId(p.0))
            }
            _ => None,
        }
    }

    //=========================================================================
    // Selection State
    //=========================================================================

    /// Returns the number of selected nodes.
    ///
    /// **Preferred**: Use [`selected_nodes().len()`](Self::selected_nodes) for consistency.
    pub fn num_selected_nodes(&self) -> usize {
        self.ctx.state.selected_nodes.len()
    }

    /// Returns the selected node IDs.
    ///
    /// **Preferred**: Use [`selected_nodes()`](Self::selected_nodes) for consistency.
    pub fn get_selected_nodes(&self) -> &[NodeId] {
        &self.ctx.state.selected_nodes
    }

    /// Returns the selected node IDs.
    #[inline]
    pub fn selected_nodes(&self) -> &[NodeId] {
        &self.ctx.state.selected_nodes
    }

    /// Returns the number of selected links.
    ///
    /// **Preferred**: Use [`selected_links().len()`](Self::selected_links) for consistency.
    pub fn num_selected_links(&self) -> usize {
        self.ctx.state.selected_links.len()
    }

    /// Returns the selected link IDs.
    ///
    /// **Preferred**: Use [`selected_links()`](Self::selected_links) for consistency.
    pub fn get_selected_links(&self) -> &[LinkId] {
        &self.ctx.state.selected_links
    }

    /// Returns the selected link IDs.
    #[inline]
    pub fn selected_links(&self) -> &[LinkId] {
        &self.ctx.state.selected_links
    }

    /// Returns true if any nodes or links are selected.
    #[inline]
    pub fn has_selection(&self) -> bool {
        !self.ctx.state.selected_nodes.is_empty() || !self.ctx.state.selected_links.is_empty()
    }

    /// Returns true if the selection is empty.
    #[inline]
    pub fn selection_empty(&self) -> bool {
        self.ctx.state.selected_nodes.is_empty() && self.ctx.state.selected_links.is_empty()
    }

    /// Returns the current selection as a [`Selection`] struct.
    ///
    /// This provides a unified view of all selected nodes and links,
    /// which is useful for operations that need to work with both.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let selection = outer.selection();
    ///
    /// if let Some(node_id) = selection.single_node() {
    ///     // Exactly one node selected - show inspector
    ///     show_inspector(node_id);
    /// }
    ///
    /// for node_id in selection.iter_nodes() {
    ///     // Process each selected node
    /// }
    /// ```
    pub fn selection(&self) -> Selection {
        Selection::with_items(
            self.ctx.state.selected_nodes.clone(),
            self.ctx.state.selected_links.clone(),
        )
    }

    //=========================================================================
    // Active Attribute
    //=========================================================================

    /// Returns the active attribute (ImGui widget being interacted with), if any.
    pub fn get_active_attribute(&self) -> Option<AttributeId> {
        self.ctx.state.active_attribute
    }

    //=========================================================================
    // Mini-map
    //=========================================================================

    /// Returns the node being hovered in the mini-map, if any.
    ///
    /// This can be used as an alternative to `mini_map_with_callback()` when you
    /// prefer to query the state after the editor scope completes.
    pub fn get_mini_map_hovered_node(&self) -> Option<NodeId> {
        self.ctx.state.mini_map_hovered_node
    }

    //=========================================================================
    // Clipboard Operations
    //=========================================================================

    /// Returns whether copy was requested this frame (Cmd/Ctrl+C pressed).
    ///
    /// The application should handle this by copying the selected nodes
    /// to its own clipboard storage.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.copy_requested() {
    ///     app_clipboard = capture_selected_nodes(&nodes, outer.get_selected_nodes());
    /// }
    /// ```
    pub fn copy_requested(&self) -> bool {
        self.ctx.state.copy_requested
    }

    /// Returns whether cut was requested this frame (Cmd/Ctrl+X pressed).
    ///
    /// The application should handle this by copying the selected nodes
    /// to its own clipboard storage, then deleting them.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.cut_requested() {
    ///     app_clipboard = capture_selected_nodes(&nodes, outer.get_selected_nodes());
    ///     // Delete selected nodes
    ///     for &node_id in outer.get_selected_nodes() {
    ///         nodes.remove(&node_id);
    ///     }
    /// }
    /// ```
    pub fn cut_requested(&self) -> bool {
        self.ctx.state.cut_requested
    }

    /// Returns whether paste was requested this frame (Cmd/Ctrl+V pressed).
    ///
    /// The application should handle this by creating new nodes from
    /// its clipboard storage.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.paste_requested() && !app_clipboard.is_empty() {
    ///     for node_data in &app_clipboard {
    ///         // Create new node from clipboard data
    ///     }
    /// }
    /// ```
    pub fn paste_requested(&self) -> bool {
        self.ctx.state.paste_requested
    }

    /// Returns whether duplicate was requested this frame (Cmd/Ctrl+D pressed).
    ///
    /// The application should handle this by copying the selected nodes
    /// and immediately pasting them with a small offset.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.duplicate_requested() {
    ///     let clipboard = capture_selected_nodes(&nodes, outer.get_selected_nodes());
    ///     paste_nodes(&mut nodes, &clipboard, [20.0, 20.0]); // Apply offset
    /// }
    /// ```
    pub fn duplicate_requested(&self) -> bool {
        self.ctx.state.duplicate_requested
    }

    /// Returns information about an Alt+drag duplicate request, if any.
    ///
    /// When the user Alt+clicks on a node, this returns:
    /// - The ID of the clicked node (primary node to duplicate)
    /// - The mouse position (to pass to `EditorContext::start_dragging_node()`)
    /// - Whether to duplicate all selected nodes (true when clicking on a multi-selected node)
    ///
    /// The application should:
    /// 1. If `include_selected` is false: duplicate just the clicked node
    /// 2. If `include_selected` is true: duplicate all selected nodes and their internal links
    /// 3. Call `editor_ctx.start_dragging_node(primary_new_id, mouse_pos)` to begin dragging
    ///
    /// # Example
    ///
    /// ```ignore
    /// if let Some((source_id, mouse_pos, include_selected)) = outer.alt_drag_duplicate_requested() {
    ///     if include_selected {
    ///         // Duplicate all selected nodes with their internal links
    ///         let new_ids = duplicate_selected_nodes(&mut nodes, &mut links, selected);
    ///         editor_ctx.start_dragging_node(new_ids[0], mouse_pos);
    ///     } else {
    ///         // Duplicate just the clicked node
    ///         let new_id = create_duplicate_node(&mut nodes, source_id);
    ///         editor_ctx.start_dragging_node(new_id, mouse_pos);
    ///     }
    /// }
    /// ```
    pub fn alt_drag_duplicate_requested(&self) -> Option<(crate::types::NodeId, crate::types::Vec2, bool)> {
        self.ctx.state.alt_drag_duplicate_node.map(|node_id| {
            (node_id, self.ctx.state.alt_drag_mouse_pos, self.ctx.state.alt_drag_duplicate_selected)
        })
    }

    //=========================================================================
    // Undo/Redo
    //=========================================================================

    /// Returns whether undo was requested this frame (Cmd/Ctrl+Z pressed).
    ///
    /// The application should handle this by popping from its undo stack
    /// and restoring the previous state.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.undo_requested() {
    ///     if let Some(cmd) = undo_stack.pop() {
    ///         cmd.undo(&mut app_state);
    ///         redo_stack.push(cmd);
    ///     }
    /// }
    /// ```
    pub fn undo_requested(&self) -> bool {
        self.ctx.state.undo_requested
    }

    /// Returns whether redo was requested this frame (Cmd/Ctrl+Shift+Z or Cmd/Ctrl+Y pressed).
    ///
    /// The application should handle this by popping from its redo stack
    /// and re-applying the command.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.redo_requested() {
    ///     if let Some(cmd) = redo_stack.pop() {
    ///         cmd.redo(&mut app_state);
    ///         undo_stack.push(cmd);
    ///     }
    /// }
    /// ```
    pub fn redo_requested(&self) -> bool {
        self.ctx.state.redo_requested
    }

    //=========================================================================
    // Link Style
    //=========================================================================

    /// Returns whether cycle link style was requested this frame (Cmd/Ctrl+E pressed with links selected).
    ///
    /// The application should handle this by cycling through the available link styles
    /// for each selected link.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.cycle_link_style_requested() {
    ///     for &link_id in outer.get_selected_links() {
    ///         if let Some(link) = links.get_mut(&link_id) {
    ///             link.style = link.style.next(); // Cycle to next style
    ///         }
    ///     }
    /// }
    /// ```
    pub fn cycle_link_style_requested(&self) -> bool {
        self.ctx.state.cycle_link_style_requested
    }

    //=========================================================================
    // Select All
    //=========================================================================

    /// Returns whether select all was requested this frame (Cmd/Ctrl+A pressed).
    ///
    /// The application should handle this by selecting all nodes and links.
    ///
    /// # Example
    ///
    /// ```ignore
    /// if outer.select_all_requested() {
    ///     for node in &nodes {
    ///         editor_ctx.select_node(node.id);
    ///     }
    ///     for link in &links {
    ///         editor_ctx.select_link(link.id);
    ///     }
    /// }
    /// ```
    pub fn select_all_requested(&self) -> bool {
        self.ctx.state.select_all_requested
    }
}
