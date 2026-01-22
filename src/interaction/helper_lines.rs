//! Alignment guides (helper lines) during node dragging.
//!
//! Detects when a dragged node aligns with other nodes and shows
//! visual guides. Optionally snaps to these alignment positions.

use crate::context::EditorContext;
use crate::scopes::{calculate_node_height, MIN_NODE_WIDTH};
use crate::state::AlignmentType;
use crate::types::{NodeId, Vec2};

/// Gets the size of a node, using computed size if available.
///
/// Falls back to calculating from pin counts if no computed size exists.
pub fn get_node_size(ctx: &EditorContext, node_id: NodeId) -> Vec2 {
    if let Some(node) = ctx.state.nodes.get(&node_id) {
        if let Some(size) = node.computed_size {
            return size;
        }
    }

    // Fallback: calculate from pin counts
    let num_inputs = ctx
        .state
        .pins
        .values()
        .filter(|p| p.node_id == node_id && p.is_input)
        .count();
    let num_outputs = ctx
        .state
        .pins
        .values()
        .filter(|p| p.node_id == node_id && !p.is_input)
        .count();
    let height = calculate_node_height(num_inputs, num_outputs);
    [MIN_NODE_WIDTH, height]
}

/// Detects helper lines (alignment guides) for the dragged node.
///
/// Compares the dragged node's position against all other nodes and
/// detects alignments for:
/// - Left/right edge alignment
/// - Top/bottom edge alignment
/// - Center alignment (horizontal and vertical)
///
/// If `snap_to_helper_lines` is enabled, snaps the node to the alignment.
pub fn detect_helper_lines(ctx: &mut EditorContext, dragged_id: NodeId, new_pos: &mut Vec2) {
    ctx.state.helper_lines.horizontal.clear();
    ctx.state.helper_lines.vertical.clear();
    ctx.state.helper_lines.horizontal_types.clear();
    ctx.state.helper_lines.vertical_types.clear();

    let threshold = ctx.style.helper_line_threshold;

    // Verify dragged node exists
    if !ctx.state.nodes.contains_key(&dragged_id) {
        return;
    }

    let dragged_size = get_node_size(ctx, dragged_id);
    let dragged_bounds = NodeBounds::from_origin_size(*new_pos, dragged_size);

    // Collect other node bounds first to avoid borrow issues
    let other_nodes: Vec<_> = ctx
        .state
        .nodes
        .iter()
        .filter(|(&id, _)| id != dragged_id && !ctx.state.multi_drag_offsets.contains_key(&id))
        .map(|(&id, node)| {
            let size = get_node_size(ctx, id);
            NodeBounds::from_origin_size(node.origin, size)
        })
        .collect();

    let mut best_h_offset: Option<f32> = None;
    let mut best_v_offset: Option<f32> = None;
    let mut best_h_dist = f32::MAX;
    let mut best_v_dist = f32::MAX;

    // Collect alignment results first (without modifying ctx)
    let mut vertical_lines: Vec<(f32, AlignmentType)> = Vec::new();
    let mut horizontal_lines: Vec<(f32, AlignmentType)> = Vec::new();

    for other_bounds in &other_nodes {
        // Check vertical alignments (X positions)
        if let Some((offset, screen_x, align_type)) = find_vertical_alignment(
            ctx,
            &dragged_bounds,
            other_bounds,
            new_pos,
            threshold,
            &mut best_v_dist,
        ) {
            best_v_offset = Some(offset);
            if !vertical_lines.iter().any(|(x, _)| *x == screen_x) {
                vertical_lines.push((screen_x, align_type));
            }
        }

        // Check horizontal alignments (Y positions)
        if let Some((offset, screen_y, align_type)) = find_horizontal_alignment(
            ctx,
            &dragged_bounds,
            other_bounds,
            new_pos,
            threshold,
            &mut best_h_dist,
        ) {
            best_h_offset = Some(offset);
            if !horizontal_lines.iter().any(|(y, _)| *y == screen_y) {
                horizontal_lines.push((screen_y, align_type));
            }
        }
    }

    // Now update ctx with results
    for (x, align_type) in vertical_lines {
        ctx.state.helper_lines.vertical.push(x);
        ctx.state.helper_lines.vertical_types.push(align_type);
    }
    for (y, align_type) in horizontal_lines {
        ctx.state.helper_lines.horizontal.push(y);
        ctx.state.helper_lines.horizontal_types.push(align_type);
    }

    // Apply snapping if enabled
    if ctx.style.flags.snap_to_helper_lines {
        if let Some(x) = best_v_offset {
            new_pos[0] = x;
        }
        if let Some(y) = best_h_offset {
            new_pos[1] = y;
        }
    }
}

/// Node bounding box for alignment calculations.
struct NodeBounds {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    center_x: f32,
    center_y: f32,
}

impl NodeBounds {
    fn from_origin_size(origin: Vec2, size: Vec2) -> Self {
        Self {
            left: origin[0],
            right: origin[0] + size[0],
            top: origin[1],
            bottom: origin[1] + size[1],
            center_x: origin[0] + size[0] / 2.0,
            center_y: origin[1] + size[1] / 2.0,
        }
    }
}

/// Finds vertical alignment (X position) between dragged and other node.
/// Returns `Some((snap_offset, screen_x, alignment_type))` if alignment found within threshold.
fn find_vertical_alignment(
    ctx: &EditorContext,
    dragged: &NodeBounds,
    other: &NodeBounds,
    new_pos: &Vec2,
    threshold: f32,
    best_dist: &mut f32,
) -> Option<(f32, f32, AlignmentType)> {
    // Edge alignments
    let edge_checks = [
        (dragged.left, other.left),
        (dragged.left, other.right),
        (dragged.right, other.left),
        (dragged.right, other.right),
    ];
    // Center alignment
    let center_check = (dragged.center_x, other.center_x);

    let mut result = None;

    // Check edge alignments first
    for (drag_val, other_val) in edge_checks {
        let dist = (drag_val - other_val).abs();
        if dist < threshold && dist < *best_dist {
            *best_dist = dist;
            let offset = other_val - drag_val + new_pos[0];
            let screen_x = ctx.state.grid_to_screen([other_val, 0.0])[0];
            result = Some((offset, screen_x, AlignmentType::Edge));
        }
    }

    // Check center alignment
    let (drag_val, other_val) = center_check;
    let dist = (drag_val - other_val).abs();
    if dist < threshold && dist < *best_dist {
        *best_dist = dist;
        let offset = other_val - drag_val + new_pos[0];
        let screen_x = ctx.state.grid_to_screen([other_val, 0.0])[0];
        result = Some((offset, screen_x, AlignmentType::Center));
    }

    result
}

/// Finds horizontal alignment (Y position) between dragged and other node.
/// Returns `Some((snap_offset, screen_y, alignment_type))` if alignment found within threshold.
fn find_horizontal_alignment(
    ctx: &EditorContext,
    dragged: &NodeBounds,
    other: &NodeBounds,
    new_pos: &Vec2,
    threshold: f32,
    best_dist: &mut f32,
) -> Option<(f32, f32, AlignmentType)> {
    // Edge alignments
    let edge_checks = [
        (dragged.top, other.top),
        (dragged.top, other.bottom),
        (dragged.bottom, other.top),
        (dragged.bottom, other.bottom),
    ];
    // Center alignment
    let center_check = (dragged.center_y, other.center_y);

    let mut result = None;

    // Check edge alignments first
    for (drag_val, other_val) in edge_checks {
        let dist = (drag_val - other_val).abs();
        if dist < threshold && dist < *best_dist {
            *best_dist = dist;
            let offset = other_val - drag_val + new_pos[1];
            let screen_y = ctx.state.grid_to_screen([0.0, other_val])[1];
            result = Some((offset, screen_y, AlignmentType::Edge));
        }
    }

    // Check center alignment
    let (drag_val, other_val) = center_check;
    let dist = (drag_val - other_val).abs();
    if dist < threshold && dist < *best_dist {
        *best_dist = dist;
        let offset = other_val - drag_val + new_pos[1];
        let screen_y = ctx.state.grid_to_screen([0.0, other_val])[1];
        result = Some((offset, screen_y, AlignmentType::Center));
    }

    result
}
