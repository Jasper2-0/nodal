//! Link endpoint markers (arrows, circles, diamonds).
//!
//! Markers are decorative shapes drawn at the start and/or end of links
//! to indicate direction or connection type. Common in dataflow diagrams
//! to show signal direction.
//!
//! # Available Markers
//!
//! ```text
//! None:         (no marker)
//! Arrow:        ───▷    (open arrow)
//! ArrowFilled:  ───▶    (filled arrow)
//! Circle:       ───○    (open circle)
//! CircleFilled: ───●    (filled circle)
//! Diamond:      ───◇    (open diamond)
//! DiamondFilled:───◆    (filled diamond)
//! ```

use dear_imgui_rs::DrawListMut;
use crate::types::{Color, LinkMarker, LinkStyle, Vec2};
use super::links::{
    draw_link_styled,
    get_link_start_direction,
    get_link_end_direction,
};

/// Draws a link marker at the specified position.
///
/// The direction vector should be normalized and point in the direction of flow
/// (from start toward end for end markers, from end toward start for start markers).
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `position`: center position of the marker
/// - `direction`: normalized direction vector the marker points in
/// - `marker`: type of marker to draw
/// - `size`: size of the marker in pixels
/// - `color`: marker color
pub fn draw_marker(
    draw_list: &DrawListMut,
    position: Vec2,
    direction: Vec2,
    marker: LinkMarker,
    size: f32,
    color: Color,
) {
    match marker {
        LinkMarker::None => {}
        LinkMarker::Arrow => draw_arrow_marker(draw_list, position, direction, size, color, false),
        LinkMarker::ArrowFilled => draw_arrow_marker(draw_list, position, direction, size, color, true),
        LinkMarker::Circle => draw_circle_marker(draw_list, position, size, color, false),
        LinkMarker::CircleFilled => draw_circle_marker(draw_list, position, size, color, true),
        LinkMarker::Diamond => draw_diamond_marker(draw_list, position, direction, size, color, false),
        LinkMarker::DiamondFilled => draw_diamond_marker(draw_list, position, direction, size, color, true),
    }
}

/// Draws an arrow marker (open or filled).
///
/// ```text
///     ╱
/// ───▶    (filled)
///     ╲
///
///     ╱
/// ───▷    (open)
///     ╲
/// ```
fn draw_arrow_marker(
    draw_list: &DrawListMut,
    pos: Vec2,
    dir: Vec2,
    size: f32,
    color: Color,
    filled: bool,
) {
    let perp = [-dir[1], dir[0]]; // Perpendicular vector
    let half_size = size * 0.5;

    // Tip is at pos, base is behind (opposite direction)
    let tip = pos;
    let left = [
        pos[0] - dir[0] * size + perp[0] * half_size,
        pos[1] - dir[1] * size + perp[1] * half_size,
    ];
    let right = [
        pos[0] - dir[0] * size - perp[0] * half_size,
        pos[1] - dir[1] * size - perp[1] * half_size,
    ];

    if filled {
        draw_list.add_triangle(tip, left, right, color).filled(true).build();
    } else {
        draw_list.add_line(tip, left, color).thickness(1.5).build();
        draw_list.add_line(tip, right, color).thickness(1.5).build();
    }
}

/// Draws a circle marker (open or filled).
///
/// ```text
/// ───●    (filled)
/// ───○    (open)
/// ```
fn draw_circle_marker(
    draw_list: &DrawListMut,
    pos: Vec2,
    size: f32,
    color: Color,
    filled: bool,
) {
    let radius = size * 0.4;
    if filled {
        draw_list.add_circle(pos, radius, color).filled(true).build();
    } else {
        draw_list.add_circle(pos, radius, color).thickness(1.5).build();
    }
}

/// Draws a diamond marker (open or filled).
///
/// ```text
/// ───◆    (filled)
/// ───◇    (open)
/// ```
fn draw_diamond_marker(
    draw_list: &DrawListMut,
    pos: Vec2,
    dir: Vec2,
    size: f32,
    color: Color,
    filled: bool,
) {
    let half = size * 0.5;
    let perp = [-dir[1], dir[0]];

    let points = [
        [pos[0] + dir[0] * half, pos[1] + dir[1] * half],       // tip
        [pos[0] + perp[0] * half * 0.6, pos[1] + perp[1] * half * 0.6], // left
        [pos[0] - dir[0] * half, pos[1] - dir[1] * half],       // back
        [pos[0] - perp[0] * half * 0.6, pos[1] - perp[1] * half * 0.6], // right
    ];

    if filled {
        // Draw as two triangles
        draw_list.add_triangle(points[0], points[1], points[2], color).filled(true).build();
        draw_list.add_triangle(points[0], points[2], points[3], color).filled(true).build();
    } else {
        draw_list.add_line(points[0], points[1], color).thickness(1.5).build();
        draw_list.add_line(points[1], points[2], color).thickness(1.5).build();
        draw_list.add_line(points[2], points[3], color).thickness(1.5).build();
        draw_list.add_line(points[3], points[0], color).thickness(1.5).build();
    }
}

/// Draws a link with markers at the endpoints.
///
/// This function draws the link line and optional markers at both ends.
/// Markers are drawn pointing in the direction of flow (output to input).
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `start`: start pin position (output, right side of node)
/// - `end`: end pin position (input, left side of node)
/// - `style`: link rendering style
/// - `color`: link and marker color
/// - `thickness`: link line thickness
/// - `start_marker`: marker type at start
/// - `end_marker`: marker type at end
/// - `marker_size`: size of markers
#[allow(clippy::too_many_arguments)]
pub fn draw_link_with_markers(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    style: LinkStyle,
    color: Color,
    thickness: f32,
    start_marker: LinkMarker,
    end_marker: LinkMarker,
    marker_size: f32,
) {
    // Get direction for markers (horizontal flow: right to left)
    let start_dir = get_link_start_direction(start, end, style);
    let end_dir = get_link_end_direction(start, end, style);

    // Adjust link endpoints to not overlap with markers
    let adjusted_start = if start_marker != LinkMarker::None {
        [
            start[0] + start_dir[0] * marker_size * 0.5,
            start[1] + start_dir[1] * marker_size * 0.5,
        ]
    } else {
        start
    };

    let adjusted_end = if end_marker != LinkMarker::None {
        [
            end[0] - end_dir[0] * marker_size * 0.5,
            end[1] - end_dir[1] * marker_size * 0.5,
        ]
    } else {
        end
    };

    // Draw the link
    draw_link_styled(draw_list, adjusted_start, adjusted_end, style, color, thickness);

    // Draw start marker (pointing away from start, i.e., in direction of flow)
    if start_marker != LinkMarker::None {
        draw_marker(draw_list, start, start_dir, start_marker, marker_size, color);
    }

    // Draw end marker (pointing in direction of flow)
    if end_marker != LinkMarker::None {
        draw_marker(draw_list, end, end_dir, end_marker, marker_size, color);
    }
}
