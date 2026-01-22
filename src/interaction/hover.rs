//! Hover detection for nodes, pins, and links.

use crate::context::EditorContext;
use crate::render;
use crate::types::Vec2;

use super::helper_lines::get_node_size;

/// Updates hover state for nodes, pins, and links.
///
/// Checks what element (if any) is under the mouse cursor.
/// Priority order: pins > nodes > links
///
/// This must be called each frame before interaction handling.
pub fn update_hover_state(ctx: &mut EditorContext, mouse_pos: Vec2) {
    ctx.state.hovered_node = None;
    ctx.state.hovered_pin = None;
    ctx.state.hovered_link = None;

    let pin_hover_radius = ctx.style.pin_hover_radius;
    let link_hover_distance = ctx.style.link_hover_distance;

    // Check pins first (highest priority)
    if let Some(pin_id) = find_hovered_pin(ctx, mouse_pos, pin_hover_radius) {
        ctx.state.hovered_pin = Some(pin_id);
        return;
    }

    // Check nodes (in reverse order for proper z-ordering)
    if let Some(node_id) = find_hovered_node(ctx, mouse_pos) {
        ctx.state.hovered_node = Some(node_id);
        return;
    }

    // Check links
    if let Some(link_id) = find_hovered_link(ctx, mouse_pos, link_hover_distance) {
        ctx.state.hovered_link = Some(link_id);
    }
}

/// Finds a pin under the mouse cursor within the hover radius.
fn find_hovered_pin(
    ctx: &EditorContext,
    mouse_pos: Vec2,
    hover_radius: f32,
) -> Option<crate::types::PinId> {
    let radius_sq = hover_radius * hover_radius;

    for (&pin_id, pin) in &ctx.state.pins {
        let dx = mouse_pos[0] - pin.pos[0];
        let dy = mouse_pos[1] - pin.pos[1];
        if dx * dx + dy * dy <= radius_sq {
            return Some(pin_id);
        }
    }

    None
}

/// Finds a node under the mouse cursor.
/// Checks in reverse render order so topmost node is found first.
fn find_hovered_node(ctx: &EditorContext, mouse_pos: Vec2) -> Option<crate::types::NodeId> {
    for &node_id in ctx.state.node_order.iter().rev() {
        if let Some(node) = ctx.state.nodes.get(&node_id) {
            let screen_pos = ctx.state.grid_to_screen(node.origin);
            let size = get_node_size(ctx, node_id);
            let node_max = [screen_pos[0] + size[0], screen_pos[1] + size[1]];

            if mouse_pos[0] >= screen_pos[0]
                && mouse_pos[0] <= node_max[0]
                && mouse_pos[1] >= screen_pos[1]
                && mouse_pos[1] <= node_max[1]
            {
                return Some(node_id);
            }
        }
    }

    None
}

/// Finds a link under the mouse cursor within the hover distance.
fn find_hovered_link(
    ctx: &EditorContext,
    mouse_pos: Vec2,
    hover_distance: f32,
) -> Option<crate::types::LinkId> {
    for (link_id, start_pin, end_pin, style, _label) in &ctx.state.frame_links {
        let start_data = ctx.state.pins.get(&(*start_pin).into());
        let end_data = ctx.state.pins.get(&(*end_pin).into());

        if let (Some(start_pin_data), Some(end_pin_data)) = (start_data, end_data) {
            let dist = render::link_distance_to_point(
                start_pin_data.pos,
                end_pin_data.pos,
                mouse_pos,
                *style,
            );
            if dist <= hover_distance {
                return Some(*link_id);
            }
        }
    }

    None
}
