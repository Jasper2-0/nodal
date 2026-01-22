//! Node and pin rendering.
//!
//! Handles drawing of node backgrounds, title bars, outlines, and pins.
//! Nodes are rendered with rounded corners and support selection/hover states.

use dear_imgui_rs::DrawListMut;
use crate::style::{ColorStyle, PinShape, Style};
use crate::types::{Color, Vec2};

/// Draws a node background with title bar.
///
/// Renders the complete node visual including:
/// - Rounded rectangle body
/// - Title bar with custom or theme color
/// - Selection/hover highlighting
/// - Border outline
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `pos`: top-left corner of the node in screen space
/// - `size`: node dimensions `[width, height]`
/// - `title_height`: height of the title bar
/// - `style`: style configuration
/// - `is_hovered`: whether the node is currently hovered
/// - `is_selected`: whether the node is currently selected
/// - `title_color`: optional custom title bar color
///
/// # Visual Structure
///
/// ```text
/// ┌─────────────────────────┐ ← title bar (colored)
/// │       Title Text        │
/// ├─────────────────────────┤
/// │                         │
/// │        Node Body        │ ← body (darker)
/// │                         │
/// └─────────────────────────┘ ← rounded corners
/// ```
#[allow(clippy::too_many_arguments)]
pub fn draw_node_background(
    draw_list: &DrawListMut,
    pos: Vec2,
    size: Vec2,
    title_height: f32,
    style: &Style,
    is_hovered: bool,
    is_selected: bool,
    title_color: Option<Color>,
) {
    let bg_color = if is_selected {
        style.get_color(ColorStyle::NodeBackgroundSelected)
    } else if is_hovered {
        style.get_color(ColorStyle::NodeBackgroundHovered)
    } else {
        style.get_color(ColorStyle::NodeBackground)
    };

    let rounding = style.node_corner_rounding;
    let end = [pos[0] + size[0], pos[1] + size[1]];

    // Draw node body
    draw_list.add_rect(pos, end, bg_color)
        .rounding(rounding)
        .filled(true)
        .build();

    // Draw title bar
    let title_color = title_color.unwrap_or_else(|| {
        if is_selected {
            style.get_color(ColorStyle::TitleBarSelected)
        } else if is_hovered {
            style.get_color(ColorStyle::TitleBarHovered)
        } else {
            style.get_color(ColorStyle::TitleBar)
        }
    });

    // Title bar with top rounding only
    let title_end = [pos[0] + size[0], pos[1] + title_height];
    draw_list.add_rect(pos, title_end, title_color)
        .rounding(rounding)
        .filled(true)
        .build();
    // Cover bottom corners of title bar
    draw_list.add_rect(
        [pos[0], pos[1] + title_height - rounding],
        title_end,
        title_color,
    ).filled(true).build();

    // Draw outline
    if style.flags.node_outline || is_selected {
        let outline_color = if is_selected {
            // Bright selection outline
            [0.4, 0.6, 1.0, 1.0]
        } else {
            style.get_color(ColorStyle::NodeOutline)
        };
        let thickness = if is_selected {
            style.node_border_thickness * 2.5
        } else {
            style.node_border_thickness
        };
        draw_list.add_rect(pos, end, outline_color)
            .rounding(rounding)
            .thickness(thickness)
            .build();
    }
}

/// Draws text on a node (title and attribute labels).
///
/// Renders the node's title centered in the title bar, and attribute labels
/// aligned appropriately (inputs left-aligned, outputs right-aligned).
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `pos`: top-left corner of the node
/// - `title_height`: height of the title bar
/// - `attribute_height`: height of each attribute row
/// - `title`: title bar text
/// - `attribute_labels`: list of (label, is_input, measured_width) tuples
/// - `text_color`: color for all text
/// - `node_width`: width of the node (for right-alignment)
///
/// # Layout
///
/// ```text
/// │ Title Text              │  ← left-aligned in title bar
/// ├─────────────────────────┤
/// │ ● Input1      Output1 ● │  ← left/right aligned
/// │ ● Input2      Output2 ● │
/// └─────────────────────────┘
/// ```
#[allow(clippy::too_many_arguments)]
pub fn draw_node_text(
    draw_list: &DrawListMut,
    pos: Vec2,
    title_height: f32,
    attribute_height: f32,
    title: &str,
    attribute_labels: &[(String, bool, f32)],
    text_color: Color,
    node_width: f32,
) {
    let padding = 8.0;
    let pin_offset = 4.0; // Space for pin circles (pin radius + small gap)

    // Approximate text height for vertical centering (Roboto at default size)
    let text_half_height = 7.0;

    // Draw title in title bar
    if !title.is_empty() {
        let title_y = pos[1] + title_height / 2.0 - text_half_height;
        let title_x = pos[0] + padding;
        draw_list.add_text([title_x, title_y], text_color, title);
    }

    // Draw attribute labels - inputs and outputs have separate Y counters
    let mut input_index = 0;
    let mut output_index = 0;

    for (label, is_input, measured_width) in attribute_labels.iter() {
        if *is_input {
            // Input: left-aligned, text after the pin
            let attr_y = pos[1] + title_height + (input_index as f32 * attribute_height) + attribute_height / 2.0 - text_half_height;
            let label_x = pos[0] + pin_offset + padding;
            draw_list.add_text([label_x, attr_y], text_color, label);
            input_index += 1;
        } else {
            // Output: right-aligned, text before the pin (use measured width for proper alignment)
            let attr_y = pos[1] + title_height + (output_index as f32 * attribute_height) + attribute_height / 2.0 - text_half_height;
            let label_x = pos[0] + node_width - pin_offset - padding - measured_width;
            draw_list.add_text([label_x, attr_y], text_color, label);
            output_index += 1;
        }
    }
}

/// Draws a pin at the specified position.
///
/// Pins are the connection points on nodes. They can have various shapes.
/// - Connected pins: filled with the pin color
/// - Unconnected pins: filled with node background, outlined with node outline color (or hover color when hovered)
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `pos`: center position of the pin
/// - `shape`: pin shape (circle, triangle, quad, diamond)
/// - `color`: pin color (used when connected, or for outline when hovered)
/// - `style`: style configuration for dimensions and colors
/// - `is_connected`: whether the pin has a link attached
/// - `is_hovered`: whether the pin is currently hovered
///
/// # Shapes
///
/// ```text
/// Circle:    ●  or  ○
/// Triangle:  ▲  or  △
/// Quad:      ■  or  □
/// Diamond:   ◆  or  ◇
/// ```
#[allow(clippy::too_many_arguments)]
pub fn draw_pin(
    draw_list: &DrawListMut,
    pos: Vec2,
    shape: PinShape,
    color: Color,
    style: &Style,
    is_connected: bool,
    is_hovered: bool,
) {
    let radius = style.pin_circle_radius;
    let thickness = style.pin_line_thickness;

    // Unconnected pins use node colors to blend with the node
    // But when hovered, use the hover color for the outline
    let outline_color = if is_hovered {
        color // Use pin hover color
    } else {
        style.get_color(ColorStyle::NodeOutline)
    };
    let fill_color = style.get_color(ColorStyle::NodeBackground);

    match shape {
        PinShape::Circle | PinShape::CircleFilled => {
            if is_connected {
                draw_list.add_circle(pos, radius, color)
                    .num_segments(12)
                    .filled(true)
                    .build();
            } else {
                // Fill with node background
                draw_list.add_circle(pos, radius, fill_color)
                    .num_segments(12)
                    .filled(true)
                    .build();
                // Outline with node outline color (or hover color when hovered)
                draw_list.add_circle(pos, radius, outline_color)
                    .num_segments(12)
                    .thickness(thickness)
                    .build();
            }
        }
        PinShape::Triangle | PinShape::TriangleFilled => {
            let size = style.pin_triangle_side_length;
            let h = size * 0.866; // sqrt(3)/2
            let points = [
                [pos[0] - size / 2.0, pos[1] + h / 2.0],
                [pos[0] + size / 2.0, pos[1] + h / 2.0],
                [pos[0], pos[1] - h / 2.0],
            ];
            if is_connected {
                draw_list.add_triangle(points[0], points[1], points[2], color)
                    .filled(true)
                    .build();
            } else {
                // Fill with node background
                draw_list.add_triangle(points[0], points[1], points[2], fill_color)
                    .filled(true)
                    .build();
                // Outline with node outline color (or hover color when hovered)
                draw_list.add_triangle(points[0], points[1], points[2], outline_color)
                    .thickness(thickness)
                    .build();
            }
        }
        PinShape::Quad | PinShape::QuadFilled => {
            let size = style.pin_quad_side_length / 2.0;
            if is_connected {
                draw_list.add_rect(
                    [pos[0] - size, pos[1] - size],
                    [pos[0] + size, pos[1] + size],
                    color,
                ).filled(true).build();
            } else {
                // Fill with node background
                draw_list.add_rect(
                    [pos[0] - size, pos[1] - size],
                    [pos[0] + size, pos[1] + size],
                    fill_color,
                ).filled(true).build();
                // Outline with node outline color (or hover color when hovered)
                draw_list.add_rect(
                    [pos[0] - size, pos[1] - size],
                    [pos[0] + size, pos[1] + size],
                    outline_color,
                ).thickness(thickness).build();
            }
        }
    }
}
