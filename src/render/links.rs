//! Link/edge rendering with various styles.
//!
//! Provides rendering and geometry calculations for links (edges) connecting
//! pins. This library uses horizontal flow: outputs on the right side of nodes
//! connect to inputs on the left side.
//!
//! # Link Styles
//!
//! - **Bezier**: Smooth curved links (default)
//! - **Straight**: Direct line between pins
//! - **StepHorizontal**: Orthogonal routing, horizontal first
//! - **Smoothstep**: Orthogonal with rounded corners

use dear_imgui_rs::DrawListMut;
use crate::style::{ColorStyle, Style};
use crate::types::{Color, LinkStyle, Vec2};

/// Length of the straight segment at each end of a bezier link.
/// This prevents the curve from bending immediately at the pin.
const BEZIER_STRAIGHT_SEGMENT: f32 = 5.0;

//=============================================================================
// Bezier Curve Calculations
//=============================================================================

/// Evaluates a cubic bezier curve at parameter t.
///
/// Given control points p0, p1, p2, p3 and parameter t ∈ [0, 1],
/// returns the point on the curve at t.
pub fn bezier_point(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;

    [
        uuu * p0[0] + 3.0 * uu * t * p1[0] + 3.0 * u * tt * p2[0] + ttt * p3[0],
        uuu * p0[1] + 3.0 * uu * t * p1[1] + 3.0 * u * tt * p2[1] + ttt * p3[1],
    ]
}

/// Computes bezier control points for a horizontal link.
///
/// Links flow from right (output) to left (input), with control points
/// calculated to create smooth curves that avoid cutting through nodes.
///
/// Note: The actual bezier curve is drawn between the straight segments
/// at each end. Use `compute_link_bezier_with_segments` for the full
/// geometry including straight segments.
///
/// # Parameters
///
/// - `start`: position of the output pin (right side of source node)
/// - `end`: position of the input pin (left side of target node)
///
/// # Returns
///
/// A tuple of (p0, p1, p2, p3) representing the cubic bezier control points.
/// p0 and p3 are offset inward by `BEZIER_STRAIGHT_SEGMENT` from the actual
/// pin positions to accommodate the straight segments.
///
/// # Control Point Logic
///
/// ```text
/// For normal left-to-right connections:
///   pin --straight-- p0 ----→ p1
///                              \
///                               \
///                                p2 ←---- p3 --straight-- pin
///
/// For backwards connections (output to the right of input):
///   The curve loops around to avoid crossing through nodes
/// ```
pub fn compute_link_bezier(start: Vec2, end: Vec2) -> (Vec2, Vec2, Vec2, Vec2) {
    // The bezier starts after the straight segment from start pin
    let p0 = [start[0] + BEZIER_STRAIGHT_SEGMENT, start[1]];
    // The bezier ends before the straight segment to end pin
    let p3 = [end[0] - BEZIER_STRAIGHT_SEGMENT, end[1]];

    // Check if link goes "backwards" (output is to the right of input)
    let is_backwards = start[0] > end[0];

    if is_backwards {
        // For backwards links, curve around the nodes (not through them)
        let horizontal_dist = start[0] - end[0];
        let vertical_dist = end[1] - start[1];

        // Horizontal offset to extend outward from pins
        let h_offset = (horizontal_dist * 0.5).max(60.0);

        // Vertical offset - determine which way to curve around
        let v_offset = if vertical_dist.abs() < 100.0 {
            80.0 + horizontal_dist * 0.25
        } else if vertical_dist > 0.0 {
            40.0 + vertical_dist * 0.3
        } else {
            -40.0 + vertical_dist * 0.3
        };

        let p1 = [p0[0] + h_offset, p0[1] + v_offset];
        let p2 = [p3[0] - h_offset, p3[1] + v_offset];

        (p0, p1, p2, p3)
    } else {
        // Normal forward link
        let dx = (p3[0] - p0[0]).abs() * 0.25;
        let dx = dx.max(30.0);

        let p1 = [p0[0] + dx, p0[1]];
        let p2 = [p3[0] - dx, p3[1]];

        (p0, p1, p2, p3)
    }
}

//=============================================================================
// Link Drawing Functions
//=============================================================================

/// Draws a bezier curve link between two points.
#[allow(dead_code)]
pub fn draw_link(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    color: Color,
    thickness: f32,
) {
    draw_link_styled(draw_list, start, end, LinkStyle::Bezier, color, thickness);
}

/// Draws a link with the specified style.
///
/// This is the main link drawing function that dispatches to the appropriate
/// renderer based on the link style.
pub fn draw_link_styled(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    style: LinkStyle,
    color: Color,
    thickness: f32,
) {
    match style {
        LinkStyle::Bezier => {
            let (p0, p1, p2, p3) = compute_link_bezier(start, end);
            // Draw straight segment from start pin to bezier start
            draw_list.add_line(start, p0, color)
                .thickness(thickness)
                .build();
            // Draw the bezier curve
            draw_list.add_bezier_curve(p0, p1, p2, p3, color)
                .thickness(thickness)
                .build();
            // Draw straight segment from bezier end to end pin
            draw_list.add_line(p3, end, color)
                .thickness(thickness)
                .build();
        }
        LinkStyle::Straight => {
            draw_list.add_line(start, end, color)
                .thickness(thickness)
                .build();
        }
        LinkStyle::StepHorizontal => {
            draw_step_link(draw_list, start, end, true, color, thickness);
        }
        LinkStyle::Smoothstep => {
            draw_smoothstep_link(draw_list, start, end, color, thickness);
        }
    }
}

/// Draws a step (orthogonal) link.
///
/// Creates a link with 90-degree corners, useful for circuit-style diagrams.
///
/// ```text
/// Horizontal first:       Vertical first:
///   ●────┐                  ●
///        │                  │
///        └────●             └──────●
/// ```
fn draw_step_link(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    horizontal_first: bool,
    color: Color,
    thickness: f32,
) {
    let mid_x = (start[0] + end[0]) / 2.0;
    let mid_y = (start[1] + end[1]) / 2.0;

    if horizontal_first {
        // Horizontal → Vertical → Horizontal
        let p1 = [mid_x, start[1]];
        let p2 = [mid_x, end[1]];

        draw_list.add_line(start, p1, color).thickness(thickness).build();
        draw_list.add_line(p1, p2, color).thickness(thickness).build();
        draw_list.add_line(p2, end, color).thickness(thickness).build();
    } else {
        // Vertical → Horizontal → Vertical
        let p1 = [start[0], mid_y];
        let p2 = [end[0], mid_y];

        draw_list.add_line(start, p1, color).thickness(thickness).build();
        draw_list.add_line(p1, p2, color).thickness(thickness).build();
        draw_list.add_line(p2, end, color).thickness(thickness).build();
    }
}

/// Draws a smoothstep link (orthogonal with rounded corners).
///
/// Like step links but with smooth curved corners for a more polished look.
fn draw_smoothstep_link(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    color: Color,
    thickness: f32,
) {
    let mid_x = (start[0] + end[0]) / 2.0;
    let corner_radius = 8.0_f32;

    // Clamp corner radius based on available space
    let dx = (mid_x - start[0]).abs();
    let dy = (end[1] - start[1]).abs();
    let max_radius = (dx / 2.0).min(dy / 2.0).min(corner_radius);

    if max_radius < 2.0 {
        // Fall back to step if not enough space for curves
        draw_step_link(draw_list, start, end, true, color, thickness);
        return;
    }

    let going_down = end[1] > start[1];

    // First horizontal segment
    let h1_end = [mid_x - max_radius, start[1]];
    draw_list.add_line(start, h1_end, color).thickness(thickness).build();

    // First corner (top)
    let corner1_center = if going_down {
        [mid_x - max_radius, start[1] + max_radius]
    } else {
        [mid_x - max_radius, start[1] - max_radius]
    };
    let (a1_min, a1_max) = if going_down {
        (-std::f32::consts::FRAC_PI_2, 0.0)
    } else {
        (0.0, std::f32::consts::FRAC_PI_2)
    };
    draw_arc(draw_list, corner1_center, max_radius, a1_min, a1_max, color, thickness);

    // Vertical segment
    let v_start = if going_down {
        [mid_x, start[1] + max_radius]
    } else {
        [mid_x, start[1] - max_radius]
    };
    let v_end = if going_down {
        [mid_x, end[1] - max_radius]
    } else {
        [mid_x, end[1] + max_radius]
    };
    draw_list.add_line(v_start, v_end, color).thickness(thickness).build();

    // Second corner (bottom)
    let corner2_center = if going_down {
        [mid_x + max_radius, end[1] - max_radius]
    } else {
        [mid_x + max_radius, end[1] + max_radius]
    };
    let (a2_min, a2_max) = if going_down {
        (std::f32::consts::FRAC_PI_2, std::f32::consts::PI)
    } else {
        (-std::f32::consts::PI, -std::f32::consts::FRAC_PI_2)
    };
    draw_arc(draw_list, corner2_center, max_radius, a2_min, a2_max, color, thickness);

    // Last horizontal segment
    let h2_start = [mid_x + max_radius, end[1]];
    draw_list.add_line(h2_start, end, color).thickness(thickness).build();
}

/// Draws an arc using line segments.
fn draw_arc(
    draw_list: &DrawListMut,
    center: Vec2,
    radius: f32,
    angle_min: f32,
    angle_max: f32,
    color: Color,
    thickness: f32,
) {
    let segments = 8;
    let angle_range = angle_max - angle_min;

    for i in 0..segments {
        let a1 = angle_min + (i as f32 / segments as f32) * angle_range;
        let a2 = angle_min + ((i + 1) as f32 / segments as f32) * angle_range;

        let p1 = [
            center[0] + radius * a1.cos(),
            center[1] + radius * a1.sin(),
        ];
        let p2 = [
            center[0] + radius * a2.cos(),
            center[1] + radius * a2.sin(),
        ];

        draw_list.add_line(p1, p2, color).thickness(thickness).build();
    }
}

/// Draws the link being created (from pin to mouse).
#[allow(dead_code)]
pub fn draw_link_creation(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    color: Color,
    thickness: f32,
) {
    draw_link(draw_list, start, end, color, thickness);
}

//=============================================================================
// Link Geometry / Hit Testing
//=============================================================================

/// Calculates the midpoint of a link based on its style.
///
/// Used for positioning labels at the center of links.
pub fn calculate_link_midpoint(start: Vec2, end: Vec2, style: LinkStyle) -> Vec2 {
    match style {
        LinkStyle::Bezier => {
            let (p0, p1, p2, p3) = compute_link_bezier(start, end);
            bezier_point(p0, p1, p2, p3, 0.5)
        }
        LinkStyle::Straight => {
            [(start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0]
        }
        LinkStyle::StepHorizontal | LinkStyle::Smoothstep => {
            // Midpoint of the vertical segment
            let mid_x = (start[0] + end[0]) / 2.0;
            let mid_y = (start[1] + end[1]) / 2.0;
            [mid_x, mid_y]
        }
    }
}

/// Draws a label at the midpoint of a link.
///
/// Renders text in a small rounded box at the link's center.
pub fn draw_link_label(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    style: LinkStyle,
    label: &str,
    render_style: &Style,
) {
    if label.is_empty() {
        return;
    }

    let midpoint = calculate_link_midpoint(start, end, style);

    // Estimate text dimensions (rough approximation)
    let char_width = 7.0;
    let text_height = 14.0;
    let padding = 4.0;
    let text_width = label.len() as f32 * char_width;

    let bg_min = [
        midpoint[0] - text_width / 2.0 - padding,
        midpoint[1] - text_height / 2.0 - padding / 2.0,
    ];
    let bg_max = [
        midpoint[0] + text_width / 2.0 + padding,
        midpoint[1] + text_height / 2.0 + padding / 2.0,
    ];

    // Draw background
    let bg_color = [0.15, 0.15, 0.18, 0.9];
    draw_list.add_rect(bg_min, bg_max, bg_color)
        .filled(true)
        .rounding(4.0)
        .build();

    // Draw border
    let border_color = render_style.get_color(ColorStyle::NodeOutline);
    draw_list.add_rect(bg_min, bg_max, border_color)
        .rounding(4.0)
        .thickness(1.0)
        .build();

    // Draw text
    let text_pos = [
        midpoint[0] - text_width / 2.0,
        midpoint[1] - text_height / 2.0,
    ];
    draw_list.add_text(text_pos, [1.0, 1.0, 1.0, 1.0], label);
}

//=============================================================================
// Distance Calculations (for hover detection)
//=============================================================================

/// Computes the minimum distance from a point to a bezier link.
///
/// Includes the straight segments at each end of the bezier curve.
/// Uses sampling for efficiency - divides the curve into segments
/// and calculates point-to-segment distance.
pub fn bezier_distance_to_point(start: Vec2, end: Vec2, point: Vec2, num_samples: usize) -> f32 {
    let (p0, p1, p2, p3) = compute_link_bezier(start, end);
    let mut min_dist_sq = f32::MAX;

    // Check distance to the straight segment at the start (pin to bezier start)
    min_dist_sq = min_dist_sq.min(
        crate::state::EditorState::point_to_segment_distance_sq(point, start, p0)
    );

    // Check distance to the bezier curve
    for i in 0..num_samples {
        let t0 = i as f32 / num_samples as f32;
        let t1 = (i + 1) as f32 / num_samples as f32;
        let a = bezier_point(p0, p1, p2, p3, t0);
        let b = bezier_point(p0, p1, p2, p3, t1);

        let dist_sq = crate::state::EditorState::point_to_segment_distance_sq(point, a, b);
        min_dist_sq = min_dist_sq.min(dist_sq);
    }

    // Check distance to the straight segment at the end (bezier end to pin)
    min_dist_sq = min_dist_sq.min(
        crate::state::EditorState::point_to_segment_distance_sq(point, p3, end)
    );

    min_dist_sq.sqrt()
}

/// Computes the minimum distance from a point to a straight line segment.
pub fn straight_distance_to_point(start: Vec2, end: Vec2, point: Vec2) -> f32 {
    crate::state::EditorState::point_to_segment_distance_sq(point, start, end).sqrt()
}

/// Computes the minimum distance from a point to a step link.
pub fn step_distance_to_point(start: Vec2, end: Vec2, point: Vec2, horizontal_first: bool) -> f32 {
    let mid_x = (start[0] + end[0]) / 2.0;
    let mid_y = (start[1] + end[1]) / 2.0;
    let mut min_dist_sq = f32::MAX;

    if horizontal_first {
        // Horizontal → Vertical → Horizontal
        let p1 = [mid_x, start[1]];
        let p2 = [mid_x, end[1]];

        min_dist_sq = min_dist_sq.min(
            crate::state::EditorState::point_to_segment_distance_sq(point, start, p1)
        );
        min_dist_sq = min_dist_sq.min(
            crate::state::EditorState::point_to_segment_distance_sq(point, p1, p2)
        );
        min_dist_sq = min_dist_sq.min(
            crate::state::EditorState::point_to_segment_distance_sq(point, p2, end)
        );
    } else {
        // Vertical → Horizontal → Vertical
        let p1 = [start[0], mid_y];
        let p2 = [end[0], mid_y];

        min_dist_sq = min_dist_sq.min(
            crate::state::EditorState::point_to_segment_distance_sq(point, start, p1)
        );
        min_dist_sq = min_dist_sq.min(
            crate::state::EditorState::point_to_segment_distance_sq(point, p1, p2)
        );
        min_dist_sq = min_dist_sq.min(
            crate::state::EditorState::point_to_segment_distance_sq(point, p2, end)
        );
    }

    min_dist_sq.sqrt()
}

/// Computes the minimum distance from a point to a smoothstep link.
pub fn smoothstep_distance_to_point(start: Vec2, end: Vec2, point: Vec2) -> f32 {
    let mid_x = (start[0] + end[0]) / 2.0;
    let corner_radius = 8.0_f32;

    // Clamp corner radius based on available space
    let dx = (mid_x - start[0]).abs();
    let dy = (end[1] - start[1]).abs();
    let max_radius = (dx / 2.0).min(dy / 2.0).min(corner_radius);

    if max_radius < 2.0 {
        // Fall back to step distance if not enough space for curves
        return step_distance_to_point(start, end, point, true);
    }

    let going_down = end[1] > start[1];
    let mut min_dist_sq = f32::MAX;

    // First horizontal segment
    let h1_end = [mid_x - max_radius, start[1]];
    min_dist_sq = min_dist_sq.min(
        crate::state::EditorState::point_to_segment_distance_sq(point, start, h1_end)
    );

    // First corner - sample arc points
    let corner1_center = if going_down {
        [mid_x - max_radius, start[1] + max_radius]
    } else {
        [mid_x - max_radius, start[1] - max_radius]
    };
    let (a1_min, a1_max) = if going_down {
        (-std::f32::consts::FRAC_PI_2, 0.0)
    } else {
        (0.0, std::f32::consts::FRAC_PI_2)
    };
    min_dist_sq = min_dist_sq.min(arc_distance_sq(corner1_center, max_radius, a1_min, a1_max, point));

    // Vertical segment
    let v_start = if going_down {
        [mid_x, start[1] + max_radius]
    } else {
        [mid_x, start[1] - max_radius]
    };
    let v_end = if going_down {
        [mid_x, end[1] - max_radius]
    } else {
        [mid_x, end[1] + max_radius]
    };
    min_dist_sq = min_dist_sq.min(
        crate::state::EditorState::point_to_segment_distance_sq(point, v_start, v_end)
    );

    // Second corner
    let corner2_center = if going_down {
        [mid_x + max_radius, end[1] - max_radius]
    } else {
        [mid_x + max_radius, end[1] + max_radius]
    };
    let (a2_min, a2_max) = if going_down {
        (std::f32::consts::PI, std::f32::consts::PI + std::f32::consts::FRAC_PI_2)
    } else {
        (-std::f32::consts::PI - std::f32::consts::FRAC_PI_2, -std::f32::consts::PI)
    };
    min_dist_sq = min_dist_sq.min(arc_distance_sq(corner2_center, max_radius, a2_min, a2_max, point));

    // Last horizontal segment
    let h2_start = [mid_x + max_radius, end[1]];
    min_dist_sq = min_dist_sq.min(
        crate::state::EditorState::point_to_segment_distance_sq(point, h2_start, end)
    );

    min_dist_sq.sqrt()
}

/// Computes minimum squared distance from a point to an arc.
fn arc_distance_sq(center: Vec2, radius: f32, angle_min: f32, angle_max: f32, point: Vec2) -> f32 {
    let dx = point[0] - center[0];
    let dy = point[1] - center[1];
    let point_angle = dy.atan2(dx);
    let point_dist = (dx * dx + dy * dy).sqrt();

    // Check if point angle is within arc range
    let normalized_angle = if point_angle < angle_min {
        point_angle + 2.0 * std::f32::consts::PI
    } else {
        point_angle
    };

    let angle_in_range = normalized_angle >= angle_min && normalized_angle <= angle_max;

    if angle_in_range {
        // Point projects onto arc - distance is |point_dist - radius|
        let radial_diff = point_dist - radius;
        radial_diff * radial_diff
    } else {
        // Point is outside arc range - find closest endpoint
        let p1 = [center[0] + radius * angle_min.cos(), center[1] + radius * angle_min.sin()];
        let p2 = [center[0] + radius * angle_max.cos(), center[1] + radius * angle_max.sin()];

        let d1 = (point[0] - p1[0]).powi(2) + (point[1] - p1[1]).powi(2);
        let d2 = (point[0] - p2[0]).powi(2) + (point[1] - p2[1]).powi(2);

        d1.min(d2)
    }
}

/// Computes the minimum distance from a point to a link with the given style.
pub fn link_distance_to_point(start: Vec2, end: Vec2, point: Vec2, style: LinkStyle) -> f32 {
    match style {
        LinkStyle::Bezier => bezier_distance_to_point(start, end, point, 10),
        LinkStyle::Straight => straight_distance_to_point(start, end, point),
        LinkStyle::StepHorizontal => step_distance_to_point(start, end, point, true),
        LinkStyle::Smoothstep => smoothstep_distance_to_point(start, end, point),
    }
}

/// Checks if a link intersects with an axis-aligned bounding box.
///
/// Uses sampling along the link curve to detect intersection.
/// Returns true if any point on the link falls within the box.
///
/// # Parameters
///
/// - `start`: Start position of the link (output pin)
/// - `end`: End position of the link (input pin)
/// - `box_min`: Minimum corner of the bounding box
/// - `box_max`: Maximum corner of the bounding box
/// - `style`: Link rendering style
pub fn link_intersects_box(
    start: Vec2,
    end: Vec2,
    box_min: Vec2,
    box_max: Vec2,
    style: LinkStyle,
) -> bool {
    // Check if start or end points are inside the box
    if point_in_box(start, box_min, box_max) || point_in_box(end, box_min, box_max) {
        return true;
    }

    match style {
        LinkStyle::Bezier => bezier_intersects_box(start, end, box_min, box_max),
        LinkStyle::Straight => line_intersects_box(start, end, box_min, box_max),
        LinkStyle::StepHorizontal => step_intersects_box(start, end, box_min, box_max, true),
        LinkStyle::Smoothstep => smoothstep_intersects_box(start, end, box_min, box_max),
    }
}

/// Checks if a point is inside a box.
#[inline]
fn point_in_box(point: Vec2, box_min: Vec2, box_max: Vec2) -> bool {
    point[0] >= box_min[0] && point[0] <= box_max[0]
        && point[1] >= box_min[1] && point[1] <= box_max[1]
}

/// Checks if a line segment intersects a box.
fn line_intersects_box(start: Vec2, end: Vec2, box_min: Vec2, box_max: Vec2) -> bool {
    // Use parametric line intersection with box edges
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];

    // Check intersection with each edge
    let mut t_min = 0.0_f32;
    let mut t_max = 1.0_f32;

    // X axis
    if dx.abs() < 0.0001 {
        // Line is vertical - check if x is within box
        if start[0] < box_min[0] || start[0] > box_max[0] {
            return false;
        }
    } else {
        let t1 = (box_min[0] - start[0]) / dx;
        let t2 = (box_max[0] - start[0]) / dx;
        let (t1, t2) = if t1 > t2 { (t2, t1) } else { (t1, t2) };
        t_min = t_min.max(t1);
        t_max = t_max.min(t2);
        if t_min > t_max {
            return false;
        }
    }

    // Y axis
    if dy.abs() < 0.0001 {
        // Line is horizontal - check if y is within box
        if start[1] < box_min[1] || start[1] > box_max[1] {
            return false;
        }
    } else {
        let t1 = (box_min[1] - start[1]) / dy;
        let t2 = (box_max[1] - start[1]) / dy;
        let (t1, t2) = if t1 > t2 { (t2, t1) } else { (t1, t2) };
        t_min = t_min.max(t1);
        t_max = t_max.min(t2);
        if t_min > t_max {
            return false;
        }
    }

    true
}

/// Checks if a bezier link (including straight segments) intersects a box.
fn bezier_intersects_box(start: Vec2, end: Vec2, box_min: Vec2, box_max: Vec2) -> bool {
    let (p0, p1, p2, p3) = compute_link_bezier(start, end);

    // Check the straight segment at the start (pin to bezier start)
    if line_intersects_box(start, p0, box_min, box_max) {
        return true;
    }

    // Check the straight segment at the end (bezier end to pin)
    if line_intersects_box(p3, end, box_min, box_max) {
        return true;
    }

    // Sample along the bezier curve
    const SAMPLES: usize = 16;
    for i in 1..SAMPLES {
        let t = i as f32 / SAMPLES as f32;
        let point = bezier_point(p0, p1, p2, p3, t);
        if point_in_box(point, box_min, box_max) {
            return true;
        }
    }

    // Also check line segments between sample points for better accuracy
    let mut prev = p0;
    for i in 1..=SAMPLES {
        let t = i as f32 / SAMPLES as f32;
        let curr = bezier_point(p0, p1, p2, p3, t);
        if line_intersects_box(prev, curr, box_min, box_max) {
            return true;
        }
        prev = curr;
    }

    false
}

/// Checks if a step path intersects a box.
fn step_intersects_box(
    start: Vec2,
    end: Vec2,
    box_min: Vec2,
    box_max: Vec2,
    horizontal_first: bool,
) -> bool {
    let mid = if horizontal_first {
        [(start[0] + end[0]) / 2.0, start[1]]
    } else {
        [start[0], (start[1] + end[1]) / 2.0]
    };
    let mid2 = if horizontal_first {
        [(start[0] + end[0]) / 2.0, end[1]]
    } else {
        [end[0], (start[1] + end[1]) / 2.0]
    };

    // Check all three segments
    line_intersects_box(start, mid, box_min, box_max)
        || line_intersects_box(mid, mid2, box_min, box_max)
        || line_intersects_box(mid2, end, box_min, box_max)
}

/// Checks if a smoothstep curve intersects a box using sampling.
fn smoothstep_intersects_box(start: Vec2, end: Vec2, box_min: Vec2, box_max: Vec2) -> bool {
    // Sample along the smoothstep curve
    const SAMPLES: usize = 12;
    let mut prev = start;
    for i in 1..=SAMPLES {
        let t = i as f32 / SAMPLES as f32;
        // Smoothstep interpolation
        let smooth_t = t * t * (3.0 - 2.0 * t);
        let x = start[0] + (end[0] - start[0]) * t;
        let y = start[1] + (end[1] - start[1]) * smooth_t;
        let curr = [x, y];

        if point_in_box(curr, box_min, box_max) || line_intersects_box(prev, curr, box_min, box_max) {
            return true;
        }
        prev = curr;
    }

    false
}

//=============================================================================
// Direction Calculations (for markers)
//=============================================================================

/// Calculates the direction vector at the end of a link.
///
/// For horizontal flow, output pins are on the right and input pins on the left.
pub fn get_link_end_direction(start: Vec2, end: Vec2, style: LinkStyle) -> Vec2 {
    let dir = match style {
        LinkStyle::Bezier => {
            // For bezier, calculate tangent at t=1
            let (_p0, _p1, p2, p3) = compute_link_bezier(start, end);
            // Tangent at t=1 is 3*(p3 - p2)
            let dx = p3[0] - p2[0];
            let dy = p3[1] - p2[1];
            [dx, dy]
        }
        LinkStyle::Straight => {
            [end[0] - start[0], end[1] - start[1]]
        }
        LinkStyle::StepHorizontal | LinkStyle::Smoothstep => {
            // Last segment is horizontal (going right to end)
            [1.0, 0.0]
        }
    };

    // Normalize
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if len > 0.001 {
        [dir[0] / len, dir[1] / len]
    } else {
        [1.0, 0.0]
    }
}

/// Calculates the direction vector at the start of a link.
///
/// For horizontal flow, output pins are on the right and input pins on the left.
pub fn get_link_start_direction(start: Vec2, end: Vec2, style: LinkStyle) -> Vec2 {
    let dir = match style {
        LinkStyle::Bezier => {
            // For bezier, calculate tangent at t=0
            let (p0, p1, _p2, _p3) = compute_link_bezier(start, end);
            // Tangent at t=0 is 3*(p1 - p0)
            let dx = p1[0] - p0[0];
            let dy = p1[1] - p0[1];
            [dx, dy]
        }
        LinkStyle::Straight => {
            [end[0] - start[0], end[1] - start[1]]
        }
        LinkStyle::StepHorizontal | LinkStyle::Smoothstep => {
            // First segment is horizontal (going right from start)
            [1.0, 0.0]
        }
    };

    // Normalize
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if len > 0.001 {
        [dir[0] / len, dir[1] / len]
    } else {
        [1.0, 0.0]
    }
}
