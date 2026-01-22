//! Box selection for nodes and links.

use crate::context::EditorContext;
use crate::render;
use crate::state::ClickInteraction;
use crate::types::Vec2;

use super::helper_lines::get_node_size;

/// Starts a box selection operation.
pub fn start_box_selection(ctx: &mut EditorContext, mouse_pos: Vec2, multi_select_held: bool) {
    ctx.state.click_interaction = ClickInteraction::BoxSelection;
    ctx.state.box_selection.start = mouse_pos;
    ctx.state.box_selection.current = mouse_pos;

    // Save current selection for Shift+drag (additive selection)
    if multi_select_held {
        ctx.state.box_selection.pre_selected_nodes = ctx.state.selected_nodes.clone();
        ctx.state.box_selection.pre_selected_links = ctx.state.selected_links.clone();
    } else {
        ctx.state.box_selection.pre_selected_nodes.clear();
        ctx.state.box_selection.pre_selected_links.clear();
        ctx.state.selected_nodes.clear();
        ctx.state.selected_links.clear();
    }
}

/// Handles box selection during mouse drag.
pub fn handle_box_selection(ctx: &mut EditorContext, mouse_pos: Vec2, left_down: bool) {
    if left_down {
        ctx.state.box_selection.current = mouse_pos;

        // Calculate box bounds (min/max corners)
        let (min, max) = calculate_box_bounds(
            ctx.state.box_selection.start,
            ctx.state.box_selection.current,
        );

        // Rebuild selection from pre-selected + currently in box
        ctx.state.selected_nodes = ctx.state.box_selection.pre_selected_nodes.clone();
        ctx.state.selected_links = ctx.state.box_selection.pre_selected_links.clone();

        // Select nodes intersecting the box
        select_nodes_in_box(ctx, min, max);

        // Select links intersecting the box
        select_links_in_box(ctx, min, max);
    } else {
        // Mouse released - end box selection
        end_box_selection(ctx);
    }
}

/// Calculates normalized box bounds (min and max corners).
fn calculate_box_bounds(start: Vec2, current: Vec2) -> (Vec2, Vec2) {
    let min = [start[0].min(current[0]), start[1].min(current[1])];
    let max = [start[0].max(current[0]), start[1].max(current[1])];
    (min, max)
}

/// Selects all nodes that intersect with the selection box.
fn select_nodes_in_box(ctx: &mut EditorContext, box_min: Vec2, box_max: Vec2) {
    for (&node_id, node) in &ctx.state.nodes {
        let screen_pos = ctx.state.grid_to_screen(node.origin);
        let size = get_node_size(ctx, node_id);
        let node_max = [screen_pos[0] + size[0], screen_pos[1] + size[1]];

        // Check if node intersects box (AABB intersection)
        let intersects = screen_pos[0] < box_max[0]
            && node_max[0] > box_min[0]
            && screen_pos[1] < box_max[1]
            && node_max[1] > box_min[1];

        if intersects && !ctx.state.selected_nodes.contains(&node_id) {
            ctx.state.selected_nodes.push(node_id);
        }
    }
}

/// Selects all links that intersect with the selection box.
fn select_links_in_box(ctx: &mut EditorContext, box_min: Vec2, box_max: Vec2) {
    for (link_id, start_pin, end_pin, style, _label) in &ctx.state.frame_links {
        let start_data = ctx.state.pins.get(&(*start_pin).into());
        let end_data = ctx.state.pins.get(&(*end_pin).into());

        if let (Some(start_pin_data), Some(end_pin_data)) = (start_data, end_data) {
            let intersects = render::link_intersects_box(
                start_pin_data.pos,
                end_pin_data.pos,
                box_min,
                box_max,
                *style,
            );

            if intersects && !ctx.state.selected_links.contains(link_id) {
                ctx.state.selected_links.push(*link_id);
            }
        }
    }
}

/// Ends the box selection operation.
fn end_box_selection(ctx: &mut EditorContext) {
    ctx.state.click_interaction = ClickInteraction::None;
    ctx.state.box_selection.pre_selected_nodes.clear();
    ctx.state.box_selection.pre_selected_links.clear();
}
