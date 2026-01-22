//! Node dragging with grid snapping and multi-select support.

use std::collections::HashSet;

use crate::context::EditorContext;
use crate::state::ClickInteraction;
use crate::types::{NodeId, Vec2};

use super::collision;
use super::helper_lines;

/// Starts dragging a node.
///
/// Updates selection state and calculates drag offsets for multi-select.
pub fn start_node_drag(
    ctx: &mut EditorContext,
    node_id: NodeId,
    mouse_pos: Vec2,
    multi_select_held: bool,
) {
    ctx.state.click_interaction = ClickInteraction::Node;
    ctx.state.dragging_node = Some(node_id);

    // If node not selected, select it (and deselect others if no multi-select modifier)
    if !ctx.state.selected_nodes.contains(&node_id) {
        if !multi_select_held {
            ctx.state.selected_nodes.clear();
            ctx.state.selected_links.clear();
        }
        ctx.state.selected_nodes.push(node_id);
    } else if !multi_select_held {
        // Node already selected, but clear link selection
        ctx.state.selected_links.clear();
    }

    // Calculate drag offset (mouse position relative to node origin)
    if let Some(node) = ctx.state.nodes.get(&node_id) {
        let screen_pos = ctx.state.grid_to_screen(node.origin);
        ctx.state.drag_offset = [mouse_pos[0] - screen_pos[0], mouse_pos[1] - screen_pos[1]];
    }

    // Store offsets for other selected nodes (for multi-drag)
    calculate_multi_drag_offsets(ctx, node_id);
}

/// Calculates offsets for all selected nodes relative to the primary drag node.
fn calculate_multi_drag_offsets(ctx: &mut EditorContext, primary_node_id: NodeId) {
    ctx.state.multi_drag_offsets.clear();

    if let Some(primary_node) = ctx.state.nodes.get(&primary_node_id) {
        let primary_origin = primary_node.origin;

        for &other_id in &ctx.state.selected_nodes {
            if other_id != primary_node_id {
                if let Some(other) = ctx.state.nodes.get(&other_id) {
                    ctx.state.multi_drag_offsets.insert(
                        other_id,
                        [
                            other.origin[0] - primary_origin[0],
                            other.origin[1] - primary_origin[1],
                        ],
                    );
                }
            }
        }
    }
}

/// Handles node dragging during mouse movement.
pub fn handle_node_drag(ctx: &mut EditorContext, mouse_pos: Vec2, left_down: bool) {
    if left_down {
        // Calculate new grid position from mouse
        let mut new_grid_pos = ctx.state.screen_to_grid([
            mouse_pos[0] - ctx.state.drag_offset[0],
            mouse_pos[1] - ctx.state.drag_offset[1],
        ]);

        // Apply grid snapping if enabled
        if ctx.style.flags.grid_snapping {
            apply_grid_snapping(ctx, &mut new_grid_pos);
        }

        // Detect and apply helper lines (alignment guides)
        if ctx.style.flags.helper_lines {
            if let Some(dragged_id) = ctx.state.dragging_node {
                helper_lines::detect_helper_lines(ctx, dragged_id, &mut new_grid_pos);
            }
        } else {
            ctx.state.helper_lines = Default::default();
        }

        // Apply overlap prevention if enabled
        if ctx.style.flags.prevent_node_overlap {
            if let Some(dragged_id) = ctx.state.dragging_node {
                // Build set of all nodes being dragged
                let mut dragged_nodes: HashSet<NodeId> = HashSet::new();
                dragged_nodes.insert(dragged_id);
                for &other_id in ctx.state.multi_drag_offsets.keys() {
                    dragged_nodes.insert(other_id);
                }

                new_grid_pos =
                    collision::apply_overlap_prevention(ctx, &dragged_nodes, new_grid_pos, dragged_id);
            }
        }

        // Update the dragged node position
        if let Some(node_id) = ctx.state.dragging_node {
            if let Some(node) = ctx.state.nodes.get_mut(&node_id) {
                node.origin = new_grid_pos;
            }

            // Update other selected nodes (multi-drag)
            update_multi_drag_positions(ctx, new_grid_pos);
        }
    } else {
        // Mouse released - end drag
        end_node_drag(ctx);
    }
}

/// Applies grid snapping to a position.
fn apply_grid_snapping(ctx: &EditorContext, pos: &mut Vec2) {
    let grid = ctx.style.grid_spacing;
    let threshold = ctx.style.snap_threshold;

    let snap = |v: f32| {
        let rounded = (v / grid).round() * grid;
        if threshold <= 0.0 || (v - rounded).abs() < threshold {
            rounded
        } else {
            v
        }
    };

    pos[0] = snap(pos[0]);
    pos[1] = snap(pos[1]);
}

/// Updates positions of all nodes being dragged together.
fn update_multi_drag_positions(ctx: &mut EditorContext, primary_pos: Vec2) {
    let offsets = ctx.state.multi_drag_offsets.clone();
    for (other_id, offset) in offsets {
        if let Some(other) = ctx.state.nodes.get_mut(&other_id) {
            other.origin = [primary_pos[0] + offset[0], primary_pos[1] + offset[1]];
        }
    }
}

/// Ends the node drag operation.
fn end_node_drag(ctx: &mut EditorContext) {
    ctx.state.click_interaction = ClickInteraction::None;
    ctx.state.dragging_node = None;
    ctx.state.helper_lines = Default::default();
}
