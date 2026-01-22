//! Mini-map interaction handling.
//!
//! Handles clicks and hover detection within the mini-map overlay.

use crate::context::EditorContext;
use crate::render;
use crate::types::{NodeId, Vec2};

/// Checks if a mouse click is within the mini-map and calculates new panning.
///
/// Returns `Some(new_panning)` if the click should be handled (consumed),
/// `None` otherwise.
pub fn check_minimap_click(ctx: &EditorContext, mouse_pos: Vec2) -> Option<Vec2> {
    let layout = render::MiniMapLayout::calculate(
        ctx.state.canvas_origin,
        ctx.state.canvas_size,
        ctx.state.mini_map_size_fraction,
        ctx.state.mini_map_location,
        &ctx.state.nodes,
        ctx.style.mini_map_padding,
    )?;

    if !layout.contains(mouse_pos) {
        return None;
    }

    // Convert click position to grid space
    let grid_pos = layout.minimap_to_grid(mouse_pos);

    // Calculate new panning to center the view on the clicked position
    let canvas_size = ctx.state.canvas_size;
    let new_panning = [
        -(grid_pos[0] - canvas_size[0] / 2.0),
        -(grid_pos[1] - canvas_size[1] / 2.0),
    ];

    Some(new_panning)
}

/// Checks if the mouse is hovering over a node in the mini-map.
///
/// Returns `Some(node_id)` if hovering over a node, `None` otherwise.
pub fn check_minimap_hover(ctx: &EditorContext, mouse_pos: Vec2) -> Option<NodeId> {
    let layout = render::MiniMapLayout::calculate(
        ctx.state.canvas_origin,
        ctx.state.canvas_size,
        ctx.state.mini_map_size_fraction,
        ctx.state.mini_map_location,
        &ctx.state.nodes,
        ctx.style.mini_map_padding,
    )?;

    if !layout.contains(mouse_pos) {
        return None;
    }

    // Check each node for hover
    for (&node_id, node) in &ctx.state.nodes {
        // Convert node position to mini-map space
        let node_mm_pos = layout.grid_to_minimap(node.origin);
        let node_mm_w = 120.0 * layout.scale;
        let node_mm_h = 40.0 * layout.scale;

        // Check if mouse is within node bounds
        if mouse_pos[0] >= node_mm_pos[0]
            && mouse_pos[0] <= node_mm_pos[0] + node_mm_w
            && mouse_pos[1] >= node_mm_pos[1]
            && mouse_pos[1] <= node_mm_pos[1] + node_mm_h
        {
            return Some(node_id);
        }
    }

    None
}
