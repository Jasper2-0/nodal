//! Debug visualization rendering.
//!
//! Provides visual overlays for debugging link routing, interaction issues,
//! and coordinate transformations.

use dear_imgui_rs::{DrawListMut, Ui};
use crate::context::EditorContext;
use crate::state::ClickInteraction;
use crate::style::ColorStyle;
use crate::types::{Color, LinkStyle, Vec2};
use super::links::{compute_link_bezier, bezier_point};

/// Renders all enabled debug visualizations.
pub fn render_debug_overlay(
    draw_list: &DrawListMut,
    ui: &Ui,
    ctx: &EditorContext,
) {
    let flags = ctx.debug.effective_flags();

    if !flags.any_enabled() {
        return;
    }

    // Draw in order from back to front
    if flags.show_node_bounds {
        draw_node_bounds(draw_list, ctx);
    }

    if flags.show_link_hit_zones {
        draw_link_hit_zones(draw_list, ctx);
    }

    if flags.show_bezier_controls {
        draw_bezier_controls(draw_list, ctx);
    }

    if flags.show_pin_radii {
        draw_pin_radii(draw_list, ctx);
    }

    if flags.show_helper_line_bounds {
        draw_helper_line_bounds(draw_list, ctx);
    }

    if flags.show_link_creation_state {
        draw_link_creation_state(draw_list, ctx);
    }

    // Info overlays (text) drawn last on top
    if flags.show_coordinate_info {
        draw_coordinate_info(draw_list, ui, ctx);
    }

    if flags.show_interaction_state {
        draw_interaction_state(draw_list, ui, ctx);
    }
}

//=============================================================================
// Bezier Control Points
//=============================================================================

/// Draws bezier control points and control polygon for all links.
/// Also shows the straight segments at each end of the bezier.
fn draw_bezier_controls(draw_list: &DrawListMut, ctx: &EditorContext) {
    let p0_color = ctx.style.get_color(ColorStyle::DebugBezierP0);
    let p1_color = ctx.style.get_color(ColorStyle::DebugBezierP1);
    let p2_color = ctx.style.get_color(ColorStyle::DebugBezierP2);
    let p3_color = ctx.style.get_color(ColorStyle::DebugBezierP3);
    let polygon_color = ctx.style.get_color(ColorStyle::DebugBezierPolygon);
    let straight_color = [0.5, 0.5, 0.5, 0.8]; // Gray for straight segments

    for (_, start_pin, end_pin, style, _) in &ctx.state.frame_links {
        // Only draw for bezier style links
        if *style != LinkStyle::Bezier {
            continue;
        }

        let start_data = ctx.state.pins.get(&(*start_pin).into());
        let end_data = ctx.state.pins.get(&(*end_pin).into());

        if let (Some(start_pin_data), Some(end_pin_data)) = (start_data, end_data) {
            let start = start_pin_data.pos;
            let end = end_pin_data.pos;

            let (p0, p1, p2, p3) = compute_link_bezier(start, end);

            // Draw straight segments (solid lines in gray)
            draw_list.add_line(start, p0, straight_color).thickness(1.5).build();
            draw_list.add_line(p3, end, straight_color).thickness(1.5).build();

            // Draw control polygon (dashed effect using segments)
            draw_dashed_line(draw_list, p0, p1, polygon_color, 1.0, 4.0);
            draw_dashed_line(draw_list, p1, p2, polygon_color, 1.0, 4.0);
            draw_dashed_line(draw_list, p2, p3, polygon_color, 1.0, 4.0);

            // Draw control points
            let radius = 4.0;
            draw_list.add_circle(p0, radius, p0_color).filled(true).build();
            draw_list.add_circle(p1, radius, p1_color).filled(true).build();
            draw_list.add_circle(p2, radius, p2_color).filled(true).build();
            draw_list.add_circle(p3, radius, p3_color).filled(true).build();

            // Draw pin positions (smaller circles)
            draw_list.add_circle(start, 2.0, straight_color).filled(true).build();
            draw_list.add_circle(end, 2.0, straight_color).filled(true).build();

            // Draw sample points along curve
            for i in 1..4 {
                let t = i as f32 * 0.25;
                let point = bezier_point(p0, p1, p2, p3, t);
                draw_list.add_circle(point, 2.0, [1.0, 1.0, 1.0, 0.5]).filled(true).build();
            }
        }
    }
}

/// Draws a dashed line using segments.
fn draw_dashed_line(
    draw_list: &DrawListMut,
    start: Vec2,
    end: Vec2,
    color: Color,
    thickness: f32,
    dash_length: f32,
) {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length = (dx * dx + dy * dy).sqrt();

    if length < 0.001 {
        return;
    }

    let dir = [dx / length, dy / length];
    let num_dashes = (length / (dash_length * 2.0)).ceil() as i32;

    for i in 0..num_dashes {
        let t0 = (i as f32 * dash_length * 2.0) / length;
        let t1 = ((i as f32 * 2.0 + 1.0) * dash_length / length).min(1.0);

        let p0 = [start[0] + dir[0] * t0 * length, start[1] + dir[1] * t0 * length];
        let p1 = [start[0] + dir[0] * t1 * length, start[1] + dir[1] * t1 * length];

        draw_list.add_line(p0, p1, color).thickness(thickness).build();
    }
}

//=============================================================================
// Pin Hover Radii
//=============================================================================

/// Draws pin positions and hover detection radii.
fn draw_pin_radii(draw_list: &DrawListMut, ctx: &EditorContext) {
    let radius_color = ctx.style.get_color(ColorStyle::DebugPinRadius);
    let hover_radius = ctx.style.pin_hover_radius;

    for (pin_id, pin) in &ctx.state.pins {
        // Draw hover radius circle
        draw_list.add_circle(pin.pos, hover_radius, radius_color).thickness(1.0).build();

        // Draw pin center as small dot
        let center_color = if pin.is_input {
            [0.3, 0.5, 1.0, 1.0] // Blue for inputs
        } else {
            [1.0, 0.5, 0.3, 1.0] // Orange for outputs
        };
        draw_list.add_circle(pin.pos, 3.0, center_color).filled(true).build();

        // Draw pin ID as tiny label
        let label = format!("{}", pin_id.0);
        let label_pos = [pin.pos[0] + hover_radius + 2.0, pin.pos[1] - 6.0];
        draw_list.add_text(label_pos, [1.0, 1.0, 1.0, 0.6], &label);
    }
}

//=============================================================================
// Node Bounds
//=============================================================================

/// Draws node bounding boxes with state-based colors.
fn draw_node_bounds(draw_list: &DrawListMut, ctx: &EditorContext) {
    let normal_color = ctx.style.get_color(ColorStyle::DebugNodeBounds);
    let hovered_color = ctx.style.get_color(ColorStyle::DebugNodeBoundsHovered);
    let selected_color = ctx.style.get_color(ColorStyle::DebugNodeBoundsSelected);

    for &node_id in &ctx.state.node_order {
        if let Some(node) = ctx.state.nodes.get(&node_id) {
            let screen_pos = ctx.state.grid_to_screen(node.origin);
            let size = node.computed_size.unwrap_or([120.0, 60.0]);
            let max_pos = [screen_pos[0] + size[0], screen_pos[1] + size[1]];

            let is_selected = ctx.state.selected_nodes.contains(&node_id);
            let is_hovered = ctx.state.hovered_node == Some(node_id);

            let color = if is_selected {
                selected_color
            } else if is_hovered {
                hovered_color
            } else {
                normal_color
            };

            // Draw bounding box
            draw_list.add_rect(screen_pos, max_pos, color).thickness(1.0).build();

            // Draw origin crosshair
            let cross_size = 5.0;
            draw_list.add_line(
                [screen_pos[0] - cross_size, screen_pos[1]],
                [screen_pos[0] + cross_size, screen_pos[1]],
                color,
            ).thickness(1.0).build();
            draw_list.add_line(
                [screen_pos[0], screen_pos[1] - cross_size],
                [screen_pos[0], screen_pos[1] + cross_size],
                color,
            ).thickness(1.0).build();

            // Draw node ID label
            let label = format!("#{}", node_id.get());
            let label_pos = [screen_pos[0] + 2.0, screen_pos[1] - 14.0];
            draw_list.add_text(label_pos, color, &label);
        }
    }
}

//=============================================================================
// Link Hit Zones
//=============================================================================

/// Draws link hover detection zones as semi-transparent tubes.
fn draw_link_hit_zones(draw_list: &DrawListMut, ctx: &EditorContext) {
    let zone_color = ctx.style.get_color(ColorStyle::DebugLinkHitZone);
    let hover_dist = ctx.style.link_hover_distance;

    for (_, start_pin, end_pin, style, _) in &ctx.state.frame_links {
        let start_data = ctx.state.pins.get(&(*start_pin).into());
        let end_data = ctx.state.pins.get(&(*end_pin).into());

        if let (Some(start_pin_data), Some(end_pin_data)) = (start_data, end_data) {
            let start = start_pin_data.pos;
            let end = end_pin_data.pos;

            match style {
                LinkStyle::Bezier => {
                    // Sample points along bezier and draw hit zone segments
                    let (p0, p1, p2, p3) = compute_link_bezier(start, end);
                    let num_samples = 10;

                    for i in 0..num_samples {
                        let t0 = i as f32 / num_samples as f32;
                        let t1 = (i + 1) as f32 / num_samples as f32;
                        let a = bezier_point(p0, p1, p2, p3, t0);
                        let b = bezier_point(p0, p1, p2, p3, t1);

                        draw_tube_segment(draw_list, a, b, hover_dist, zone_color);
                    }
                }
                LinkStyle::Straight => {
                    draw_tube_segment(draw_list, start, end, hover_dist, zone_color);
                }
                LinkStyle::StepHorizontal => {
                    let mid_x = (start[0] + end[0]) / 2.0;
                    let p1 = [mid_x, start[1]];
                    let p2 = [mid_x, end[1]];
                    draw_tube_segment(draw_list, start, p1, hover_dist, zone_color);
                    draw_tube_segment(draw_list, p1, p2, hover_dist, zone_color);
                    draw_tube_segment(draw_list, p2, end, hover_dist, zone_color);
                }
                LinkStyle::Smoothstep => {
                    // Approximate with step for now
                    let mid_x = (start[0] + end[0]) / 2.0;
                    let p1 = [mid_x, start[1]];
                    let p2 = [mid_x, end[1]];
                    draw_tube_segment(draw_list, start, p1, hover_dist, zone_color);
                    draw_tube_segment(draw_list, p1, p2, hover_dist, zone_color);
                    draw_tube_segment(draw_list, p2, end, hover_dist, zone_color);
                }
            }
        }
    }
}

/// Draws a semi-transparent tube segment around a line.
fn draw_tube_segment(draw_list: &DrawListMut, a: Vec2, b: Vec2, radius: f32, color: Color) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = (dx * dx + dy * dy).sqrt();

    if len < 0.001 {
        return;
    }

    // Perpendicular direction
    let perp = [-dy / len * radius, dx / len * radius];

    // Draw quad for tube
    let corners = [
        [a[0] + perp[0], a[1] + perp[1]],
        [b[0] + perp[0], b[1] + perp[1]],
        [b[0] - perp[0], b[1] - perp[1]],
        [a[0] - perp[0], a[1] - perp[1]],
    ];

    // Draw filled quad using triangles
    draw_list.add_triangle(corners[0], corners[1], corners[2], color).filled(true).build();
    draw_list.add_triangle(corners[0], corners[2], corners[3], color).filled(true).build();
}

//=============================================================================
// Helper Line Bounds
//=============================================================================

/// Draws helper line detection information.
fn draw_helper_line_bounds(draw_list: &DrawListMut, ctx: &EditorContext) {
    // Draw threshold circles around dragged node bounds during drag
    if ctx.state.click_interaction == ClickInteraction::Node {
        if let Some(dragged_id) = ctx.state.dragging_node {
            if let Some(node) = ctx.state.nodes.get(&dragged_id) {
                let screen_pos = ctx.state.grid_to_screen(node.origin);
                let size = node.computed_size.unwrap_or([120.0, 60.0]);
                let threshold = ctx.style.helper_line_threshold;

                // Draw threshold zones around edges
                let edge_color = [0.5, 0.8, 1.0, 0.3];
                let center_color = [0.5, 1.0, 0.5, 0.3];

                // Left edge
                draw_list.add_rect(
                    [screen_pos[0] - threshold, screen_pos[1]],
                    [screen_pos[0] + threshold, screen_pos[1] + size[1]],
                    edge_color,
                ).filled(true).build();

                // Right edge
                draw_list.add_rect(
                    [screen_pos[0] + size[0] - threshold, screen_pos[1]],
                    [screen_pos[0] + size[0] + threshold, screen_pos[1] + size[1]],
                    edge_color,
                ).filled(true).build();

                // Top edge
                draw_list.add_rect(
                    [screen_pos[0], screen_pos[1] - threshold],
                    [screen_pos[0] + size[0], screen_pos[1] + threshold],
                    edge_color,
                ).filled(true).build();

                // Bottom edge
                draw_list.add_rect(
                    [screen_pos[0], screen_pos[1] + size[1] - threshold],
                    [screen_pos[0] + size[0], screen_pos[1] + size[1] + threshold],
                    edge_color,
                ).filled(true).build();

                // Center point
                let center = [screen_pos[0] + size[0] / 2.0, screen_pos[1] + size[1] / 2.0];
                draw_list.add_circle(center, threshold, center_color).filled(true).build();
            }
        }
    }
}

//=============================================================================
// Link Creation State
//=============================================================================

/// Draws link creation state visualization.
fn draw_link_creation_state(draw_list: &DrawListMut, ctx: &EditorContext) {
    if ctx.state.click_interaction != ClickInteraction::LinkCreation {
        return;
    }

    let link_state = &ctx.state.link_creation;

    // Draw snap target highlight
    if let Some(end_pin) = link_state.end_pin_id {
        if let Some(pin_data) = ctx.state.pins.get(&end_pin) {
            let snap_color = match link_state.validation_result {
                crate::types::ConnectionResult::Allow => [0.2, 1.0, 0.2, 0.5],
                crate::types::ConnectionResult::Deny => [0.5, 0.5, 0.5, 0.3],
                crate::types::ConnectionResult::DenyWithFeedback => [1.0, 0.2, 0.2, 0.5],
            };
            draw_list.add_circle(pin_data.pos, 12.0, snap_color).filled(true).build();
        }
    }

    // Draw proximity connect zone
    if ctx.style.enable_proximity_connect {
        if let Some(start_pin) = link_state.start_pin_id {
            if let Some(pin_data) = ctx.state.pins.get(&start_pin) {
                let radius = ctx.style.proximity_connect_radius;
                let prox_color = [1.0, 1.0, 0.0, 0.2];
                draw_list.add_circle(pin_data.pos, radius, prox_color).thickness(1.0).build();
            }
        }
    }
}

//=============================================================================
// Coordinate Info Overlay
//=============================================================================

/// Draws coordinate system information overlay.
fn draw_coordinate_info(draw_list: &DrawListMut, ui: &Ui, ctx: &EditorContext) {
    let text_color = ctx.style.get_color(ColorStyle::DebugCoordinateText);
    let mouse_pos = ui.io().mouse_pos();

    // Calculate position in different coordinate systems
    let editor_pos = ctx.state.screen_to_editor(mouse_pos);
    let grid_pos = ctx.state.screen_to_grid(mouse_pos);

    // Draw info panel in top-right corner
    let panel_x = ctx.state.canvas_origin[0] + ctx.state.canvas_size[0] - 180.0;
    let panel_y = ctx.state.canvas_origin[1] + 10.0;

    // Background
    let bg_min = [panel_x - 5.0, panel_y - 5.0];
    let bg_max = [panel_x + 175.0, panel_y + 75.0];
    draw_list.add_rect(bg_min, bg_max, [0.0, 0.0, 0.0, 0.7]).filled(true).rounding(4.0).build();

    // Text lines
    let line_height = 14.0;
    let mut y = panel_y;

    draw_list.add_text([panel_x, y], text_color, "Coordinates:");
    y += line_height;

    draw_list.add_text([panel_x, y], text_color, format!("Screen: [{:.0}, {:.0}]", mouse_pos[0], mouse_pos[1]));
    y += line_height;

    draw_list.add_text([panel_x, y], text_color, format!("Editor: [{:.0}, {:.0}]", editor_pos[0], editor_pos[1]));
    y += line_height;

    draw_list.add_text([panel_x, y], text_color, format!("Grid:   [{:.0}, {:.0}]", grid_pos[0], grid_pos[1]));
    y += line_height;

    draw_list.add_text([panel_x, y], text_color, format!("Pan:    [{:.0}, {:.0}]", ctx.state.panning[0], ctx.state.panning[1]));
}

//=============================================================================
// Interaction State Overlay
//=============================================================================

/// Draws current interaction state information.
fn draw_interaction_state(draw_list: &DrawListMut, ui: &Ui, ctx: &EditorContext) {
    let text_color = ctx.style.get_color(ColorStyle::DebugInteractionText);

    // Draw info panel below coordinate panel
    let panel_x = ctx.state.canvas_origin[0] + ctx.state.canvas_size[0] - 180.0;
    let panel_y = ctx.state.canvas_origin[1] + 95.0;

    // Background
    let bg_min = [panel_x - 5.0, panel_y - 5.0];
    let bg_max = [panel_x + 175.0, panel_y + 90.0];
    draw_list.add_rect(bg_min, bg_max, [0.0, 0.0, 0.0, 0.7]).filled(true).rounding(4.0).build();

    let line_height = 14.0;
    let mut y = panel_y;

    draw_list.add_text([panel_x, y], text_color, "Interaction:");
    y += line_height;

    let state_name = match ctx.state.click_interaction {
        ClickInteraction::None => "None",
        ClickInteraction::Node => "Node Drag",
        ClickInteraction::Link => "Link Select",
        ClickInteraction::LinkCreation => "Link Create",
        ClickInteraction::BoxSelection => "Box Select",
        ClickInteraction::PinPending => "Pin Pending",
        ClickInteraction::PinValueDrag => "Pin Value Drag",
    };
    draw_list.add_text([panel_x, y], text_color, format!("State: {}", state_name));
    y += line_height;

    // Hover info
    let hover_info = if let Some(pin) = ctx.state.hovered_pin {
        format!("Hover: Pin {}", pin.0)
    } else if let Some(node) = ctx.state.hovered_node {
        format!("Hover: Node {}", node.get())
    } else if let Some(link) = ctx.state.hovered_link {
        format!("Hover: Link {}", link.get())
    } else {
        "Hover: -".to_string()
    };
    draw_list.add_text([panel_x, y], text_color, hover_info);
    y += line_height;

    // Selection counts
    draw_list.add_text([panel_x, y], text_color, format!("Sel Nodes: {}", ctx.state.selected_nodes.len()));
    y += line_height;

    draw_list.add_text([panel_x, y], text_color, format!("Sel Links: {}", ctx.state.selected_links.len()));

    let _ = ui; // Suppress unused warning
}
