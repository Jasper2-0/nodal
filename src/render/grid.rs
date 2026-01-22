//! Background grid rendering.
//!
//! Draws the dotted or lined grid background that provides visual reference
//! for node positioning. The grid scrolls with panning and highlights
//! primary lines every N cells.

use dear_imgui_rs::DrawListMut;
use crate::style::{ColorStyle, Style};
use crate::types::{Color, Vec2};

/// Draws the background grid.
///
/// The grid consists of:
/// - Regular grid lines at `style.grid_spacing` intervals
/// - Primary (brighter) lines every 5 cells
///
/// The grid automatically adjusts to panning, creating the illusion of
/// an infinite canvas.
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `style`: style configuration for colors and spacing
/// - `canvas_origin`: top-left corner of the canvas in screen space
/// - `canvas_size`: dimensions of the canvas
/// - `panning`: current pan offset
///
/// # Example
///
/// ```ignore
/// draw_grid(&draw_list, &style, [100.0, 100.0], [800.0, 600.0], [50.0, 50.0]);
/// ```
pub fn draw_grid(
    draw_list: &DrawListMut,
    style: &Style,
    canvas_origin: Vec2,
    canvas_size: Vec2,
    panning: Vec2,
) {
    if !style.flags.grid_lines {
        return;
    }

    let grid_spacing = style.grid_spacing;
    let line_color = style.get_color(ColorStyle::GridLine);
    let primary_color = style.get_color(ColorStyle::GridLinePrimary);

    // Calculate grid offset based on panning
    let offset_x = panning[0] % grid_spacing;
    let offset_y = panning[1] % grid_spacing;

    // Draw vertical lines
    let mut x = offset_x;
    let mut line_idx = (panning[0] / grid_spacing).floor() as i32;
    while x < canvas_size[0] {
        let is_primary = line_idx % 5 == 0;
        let color = if is_primary { primary_color } else { line_color };
        draw_list.add_line(
            [canvas_origin[0] + x, canvas_origin[1]],
            [canvas_origin[0] + x, canvas_origin[1] + canvas_size[1]],
            color,
        ).build();
        x += grid_spacing;
        line_idx += 1;
    }

    // Draw horizontal lines
    let mut y = offset_y;
    line_idx = (panning[1] / grid_spacing).floor() as i32;
    while y < canvas_size[1] {
        let is_primary = line_idx % 5 == 0;
        let color = if is_primary { primary_color } else { line_color };
        draw_list.add_line(
            [canvas_origin[0], canvas_origin[1] + y],
            [canvas_origin[0] + canvas_size[0], canvas_origin[1] + y],
            color,
        ).build();
        y += grid_spacing;
        line_idx += 1;
    }
}

/// Draws the box selection rectangle.
///
/// Renders a semi-transparent filled rectangle with an outline to indicate
/// the current box selection area.
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `start`: starting corner of the selection box
/// - `end`: current corner of the selection box
/// - `style`: style configuration for colors
pub fn draw_box_selection(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    style: &Style,
) {
    let min = [start[0].min(end[0]), start[1].min(end[1])];
    let max = [start[0].max(end[0]), start[1].max(end[1])];

    let fill_color = style.get_color(ColorStyle::BoxSelector);
    let outline_color = style.get_color(ColorStyle::BoxSelectorOutline);

    draw_list.add_rect(min, max, fill_color)
        .filled(true)
        .build();
    draw_list.add_rect(min, max, outline_color)
        .thickness(1.0)
        .build();
}

/// Parameters for drawing helper lines.
pub struct HelperLineParams<'a> {
    pub horizontal: &'a [f32],
    pub horizontal_types: &'a [crate::state::AlignmentType],
    pub vertical: &'a [f32],
    pub vertical_types: &'a [crate::state::AlignmentType],
    pub canvas_pos: Vec2,
    pub canvas_size: Vec2,
    pub edge_color: Color,
    pub center_color: Color,
}

/// Draws helper lines (alignment guides) during node dragging.
///
/// Helper lines appear when a dragged node aligns with other nodes,
/// providing visual feedback for precise positioning. Edge alignments
/// (left/right/top/bottom) use one color, center alignments use another.
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `params`: helper line configuration parameters
pub fn draw_helper_lines(
    draw_list: &DrawListMut,
    params: HelperLineParams,
) {
    use crate::state::AlignmentType;

    // Draw horizontal lines (full width across canvas)
    for (i, &y) in params.horizontal.iter().enumerate() {
        // Only draw if within canvas bounds
        if y >= params.canvas_pos[1] && y <= params.canvas_pos[1] + params.canvas_size[1] {
            let color = match params.horizontal_types.get(i) {
                Some(AlignmentType::Center) => params.center_color,
                _ => params.edge_color,
            };
            draw_list
                .add_line(
                    [params.canvas_pos[0], y],
                    [params.canvas_pos[0] + params.canvas_size[0], y],
                    color,
                )
                .thickness(1.0)
                .build();
        }
    }

    // Draw vertical lines (full height across canvas)
    for (i, &x) in params.vertical.iter().enumerate() {
        // Only draw if within canvas bounds
        if x >= params.canvas_pos[0] && x <= params.canvas_pos[0] + params.canvas_size[0] {
            let color = match params.vertical_types.get(i) {
                Some(AlignmentType::Center) => params.center_color,
                _ => params.edge_color,
            };
            draw_list
                .add_line(
                    [x, params.canvas_pos[1]],
                    [x, params.canvas_pos[1] + params.canvas_size[1]],
                    color,
                )
                .thickness(1.0)
                .build();
        }
    }
}
