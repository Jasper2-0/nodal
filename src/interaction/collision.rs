//! Node collision detection and overlap prevention.
//!
//! Provides AABB-based collision detection to prevent nodes from overlapping
//! during drag operations, and utilities for finding non-overlapping positions.

use std::collections::HashSet;

use crate::context::EditorContext;
use crate::types::{NodeId, Vec2};

/// Axis-aligned bounding box for a node.
#[derive(Debug, Clone, Copy)]
pub struct NodeBounds {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    /// The node this bounds belongs to (for debugging/identification).
    #[allow(dead_code)]
    pub node_id: NodeId,
}

impl NodeBounds {
    /// Creates a new NodeBounds from position and size.
    pub fn new(node_id: NodeId, origin: Vec2, size: Vec2) -> Self {
        Self {
            left: origin[0],
            right: origin[0] + size[0],
            top: origin[1],
            bottom: origin[1] + size[1],
            node_id,
        }
    }

    /// Checks if two bounds overlap (with optional padding).
    pub fn overlaps(&self, other: &NodeBounds, padding: f32) -> bool {
        self.left < other.right + padding
            && self.right + padding > other.left
            && self.top < other.bottom + padding
            && self.bottom + padding > other.top
    }

}

/// Default fallback size for nodes that haven't been rendered yet.
const DEFAULT_NODE_SIZE: Vec2 = [120.0, 60.0];

/// Collects bounds of all nodes except the excluded ones.
pub fn collect_static_node_bounds(
    ctx: &EditorContext,
    exclude: &HashSet<NodeId>,
) -> Vec<NodeBounds> {
    ctx.state
        .nodes
        .iter()
        .filter_map(|(&node_id, node)| {
            if exclude.contains(&node_id) {
                return None;
            }
            // Use computed size if available, otherwise use default
            let size = node.computed_size.unwrap_or(DEFAULT_NODE_SIZE);
            Some(NodeBounds::new(node_id, node.origin, size))
        })
        .collect()
}

/// Checks if a proposed position would overlap with any static nodes.
///
/// Returns `true` if there would be an overlap.
pub fn would_overlap(
    proposed_origin: Vec2,
    size: Vec2,
    static_bounds: &[NodeBounds],
    padding: f32,
) -> bool {
    let proposed = NodeBounds::new(NodeId(0), proposed_origin, size);
    static_bounds
        .iter()
        .any(|other| proposed.overlaps(other, padding))
}

/// Finds a non-overlapping position using a spiral search pattern.
///
/// Starts from `target` and searches outward in a spiral pattern
/// until finding a position that doesn't overlap with any existing nodes.
pub fn find_non_overlapping_position(
    target: Vec2,
    size: Vec2,
    static_bounds: &[NodeBounds],
    padding: f32,
    step_size: f32,
) -> Vec2 {
    // First check if target position is already clear
    if !would_overlap(target, size, static_bounds, padding) {
        return target;
    }

    // Spiral search: right, down, left, up with increasing radius
    let directions: [(f32, f32); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let mut current = target;
    let mut steps_in_dir = 1;
    let mut dir_changes = 0;
    let max_attempts = 200;

    for _ in 0..max_attempts {
        for _ in 0..steps_in_dir {
            let (dx, dy) = directions[dir_changes % 4];
            current[0] += dx * step_size;
            current[1] += dy * step_size;

            if !would_overlap(current, size, static_bounds, padding) {
                return current;
            }
        }

        dir_changes += 1;
        if dir_changes % 2 == 0 {
            steps_in_dir += 1;
        }
    }

    // Fallback: just return the target (shouldn't normally reach here)
    target
}

/// Finds non-overlapping positions for a group of nodes being pasted.
///
/// Maintains relative positions within the group while finding a location
/// where none of the pasted nodes overlap with existing nodes.
pub fn find_non_overlapping_positions_for_group(
    positions_and_sizes: &[(Vec2, Vec2)], // (position, size) for each node in the group
    static_bounds: &[NodeBounds],
    padding: f32,
    step_size: f32,
) -> Vec<Vec2> {
    if positions_and_sizes.is_empty() {
        return vec![];
    }

    // Calculate relative offsets from first node
    let first_pos = positions_and_sizes[0].0;
    let offsets: Vec<Vec2> = positions_and_sizes
        .iter()
        .map(|(pos, _)| [pos[0] - first_pos[0], pos[1] - first_pos[1]])
        .collect();

    // Check if group would overlap at a given anchor position
    let group_overlaps = |anchor: Vec2| -> bool {
        for (i, (_, size)) in positions_and_sizes.iter().enumerate() {
            let pos = [anchor[0] + offsets[i][0], anchor[1] + offsets[i][1]];
            if would_overlap(pos, *size, static_bounds, padding) {
                return true;
            }
        }
        false
    };

    // First check if current position is clear
    if !group_overlaps(first_pos) {
        return positions_and_sizes.iter().map(|(p, _)| *p).collect();
    }

    // Spiral search for the entire group
    let directions: [(f32, f32); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let mut anchor = first_pos;
    let mut steps_in_dir = 1;
    let mut dir_changes = 0;
    let max_attempts = 200;

    for _ in 0..max_attempts {
        for _ in 0..steps_in_dir {
            let (dx, dy) = directions[dir_changes % 4];
            anchor[0] += dx * step_size;
            anchor[1] += dy * step_size;

            if !group_overlaps(anchor) {
                // Found a clear spot - return all positions
                return offsets
                    .iter()
                    .map(|off| [anchor[0] + off[0], anchor[1] + off[1]])
                    .collect();
            }
        }

        dir_changes += 1;
        if dir_changes % 2 == 0 {
            steps_in_dir += 1;
        }
    }

    // Fallback: return original positions
    positions_and_sizes.iter().map(|(p, _)| *p).collect()
}

/// Applies overlap prevention during node drag.
///
/// Uses axis-independent collision detection: if moving on one axis would
/// cause overlap, that axis is blocked while the other axis can still move.
/// This allows sliding along edges of other nodes.
pub fn apply_overlap_prevention(
    ctx: &mut EditorContext,
    dragged_nodes: &HashSet<NodeId>,
    proposed_origin: Vec2,
    primary_node_id: NodeId,
) -> Vec2 {
    // Get the size and current position of the primary dragged node
    let (size, current_origin) = match ctx.state.nodes.get(&primary_node_id) {
        Some(node) => (
            node.computed_size.unwrap_or([100.0, 50.0]),
            node.origin,
        ),
        None => return proposed_origin,
    };

    let padding = ctx.style.node_overlap_padding;

    // Collect bounds of non-dragged nodes
    let static_bounds = collect_static_node_bounds(ctx, dragged_nodes);

    // First, check if the full proposed movement is valid
    if !would_overlap(proposed_origin, size, &static_bounds, padding) {
        ctx.state.collision.movement_blocked = false;
        return proposed_origin;
    }

    // Full movement blocked - try each axis independently
    let mut result = current_origin;
    let mut any_blocked = false;

    // Try moving only on X axis (keep current Y)
    let try_x = [proposed_origin[0], current_origin[1]];
    if !would_overlap(try_x, size, &static_bounds, padding) {
        result[0] = proposed_origin[0];
    } else {
        any_blocked = true;
    }

    // Try moving only on Y axis (keep current X)
    let try_y = [current_origin[0], proposed_origin[1]];
    if !would_overlap(try_y, size, &static_bounds, padding) {
        result[1] = proposed_origin[1];
    } else {
        any_blocked = true;
    }

    // If we found valid movement on both axes independently, check if the
    // combined result is also valid (corner case)
    if result != current_origin && would_overlap(result, size, &static_bounds, padding) {
        // Combined movement causes overlap - fall back to single-axis movement
        // Prefer the axis with larger movement
        let dx = (proposed_origin[0] - current_origin[0]).abs();
        let dy = (proposed_origin[1] - current_origin[1]).abs();

        if dx >= dy {
            // Prefer X movement
            if !would_overlap(try_x, size, &static_bounds, padding) {
                result = try_x;
            } else if !would_overlap(try_y, size, &static_bounds, padding) {
                result = try_y;
            } else {
                result = current_origin;
            }
        } else {
            // Prefer Y movement
            if !would_overlap(try_y, size, &static_bounds, padding) {
                result = try_y;
            } else if !would_overlap(try_x, size, &static_bounds, padding) {
                result = try_x;
            } else {
                result = current_origin;
            }
        }
        any_blocked = true;
    }

    ctx.state.collision.movement_blocked = any_blocked;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounds_no_overlap() {
        let a = NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0]);
        let b = NodeBounds::new(NodeId(2), [200.0, 0.0], [100.0, 50.0]);
        assert!(!a.overlaps(&b, 0.0));
    }

    #[test]
    fn test_bounds_overlap() {
        let a = NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0]);
        let b = NodeBounds::new(NodeId(2), [50.0, 25.0], [100.0, 50.0]);
        assert!(a.overlaps(&b, 0.0));
    }

    #[test]
    fn test_bounds_overlap_with_padding() {
        let a = NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0]);
        let b = NodeBounds::new(NodeId(2), [110.0, 0.0], [100.0, 50.0]);
        // Without padding - no overlap
        assert!(!a.overlaps(&b, 0.0));
        // With 15px padding - overlap
        assert!(a.overlaps(&b, 15.0));
    }

    #[test]
    fn test_find_non_overlapping_position_clear() {
        let static_bounds = vec![NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0])];
        let target = [200.0, 200.0];
        let size = [100.0, 50.0];

        let result = find_non_overlapping_position(target, size, &static_bounds, 0.0, 20.0);
        assert_eq!(result, target); // Should return target as-is
    }

    #[test]
    fn test_find_non_overlapping_position_blocked() {
        let static_bounds = vec![NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0])];
        let target = [50.0, 25.0]; // Overlapping with the existing node
        let size = [100.0, 50.0];

        let result = find_non_overlapping_position(target, size, &static_bounds, 0.0, 20.0);
        // Should find a different position
        assert!(!would_overlap(result, size, &static_bounds, 0.0));
    }

    #[test]
    fn test_find_non_overlapping_positions_for_group_blocked() {
        // Existing node at origin
        let static_bounds = vec![NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0])];

        // Try to paste a node at a position that overlaps
        let positions_and_sizes = vec![
            ([20.0, 20.0], [100.0, 50.0]), // Overlaps with existing node
        ];

        let result = find_non_overlapping_positions_for_group(
            &positions_and_sizes,
            &static_bounds,
            0.0,
            20.0,
        );

        // Should find a non-overlapping position
        assert_eq!(result.len(), 1);
        assert!(
            !would_overlap(result[0], [100.0, 50.0], &static_bounds, 0.0),
            "Result {:?} should not overlap with static bounds",
            result[0]
        );
    }

    #[test]
    fn test_find_non_overlapping_positions_for_group_clear() {
        // Existing node at origin
        let static_bounds = vec![NodeBounds::new(NodeId(1), [0.0, 0.0], [100.0, 50.0])];

        // Try to paste a node at a position that does NOT overlap
        let positions_and_sizes = vec![
            ([200.0, 200.0], [100.0, 50.0]), // Far from existing node
        ];

        let result = find_non_overlapping_positions_for_group(
            &positions_and_sizes,
            &static_bounds,
            0.0,
            20.0,
        );

        // Should return the original position
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], [200.0, 200.0]);
    }

    #[test]
    fn test_paste_scenario_realistic() {
        // Simulate the actual paste scenario:
        // - Original node at [50, 50] with size [120, 60]
        // - Copy and paste with offset [20, 20] -> paste at [70, 70]
        // - Should detect overlap and find new position

        let static_bounds = vec![NodeBounds::new(NodeId(1), [50.0, 50.0], [120.0, 60.0])];

        // Paste position is original + offset
        let paste_pos = [50.0 + 20.0, 50.0 + 20.0]; // [70, 70]
        let node_size = [120.0, 60.0];

        // First verify they DO overlap
        assert!(
            would_overlap(paste_pos, node_size, &static_bounds, 0.0),
            "Paste position {:?} should overlap with node at [50,50]",
            paste_pos
        );

        let positions_and_sizes = vec![(paste_pos, node_size)];

        let result = find_non_overlapping_positions_for_group(
            &positions_and_sizes,
            &static_bounds,
            0.0,
            20.0,
        );

        assert_eq!(result.len(), 1);
        assert!(
            !would_overlap(result[0], node_size, &static_bounds, 0.0),
            "Result {:?} should NOT overlap with node at [50,50]",
            result[0]
        );
        // Should have moved from [70, 70]
        assert_ne!(result[0], paste_pos, "Position should have changed");
    }
}
