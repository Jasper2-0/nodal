//! Internal rendering orchestration.
//!
//! This module contains the `render_all` function which draws all elements
//! in the correct order.

use dear_imgui_rs::Ui;
use crate::context::EditorContext;
use crate::render;
use crate::state::ClickInteraction;
use crate::style::ColorStyle;
use crate::types::{ConnectionResult, NodeId};
use super::editor::{TITLE_BAR_HEIGHT, ATTRIBUTE_HEIGHT, MIN_NODE_WIDTH, calculate_node_height};

/// Gets the size of a node, using computed size if available, otherwise falling back to defaults.
fn get_node_size(ctx: &EditorContext, node_id: NodeId) -> [f32; 2] {
    if let Some(node) = ctx.state.nodes.get(&node_id) {
        if let Some(size) = node.computed_size {
            return size;
        }
    }
    // Fallback: calculate from pin counts
    let num_inputs = ctx.state.pins.values()
        .filter(|p| p.node_id == node_id && p.is_input)
        .count();
    let num_outputs = ctx.state.pins.values()
        .filter(|p| p.node_id == node_id && !p.is_input)
        .count();
    let height = calculate_node_height(num_inputs, num_outputs);
    [MIN_NODE_WIDTH, height]
}

/// Renders all nodes, pins, and links.
///
/// This is called after the user's node-building code and after interaction
/// handling, ensuring all elements are drawn in the correct z-order.
///
/// Note: Pin positions are computed eagerly in `NodeScope::finalize()` as each
/// node is built, ensuring they're valid before interaction handling.
pub(crate) fn render_all(draw_list: &dear_imgui_rs::DrawListMut, ui: &Ui, ctx: &mut EditorContext) {
    // Draw links first (behind nodes)
    for (link_id, start_pin, end_pin, style, label) in &ctx.state.frame_links {
        let start_data = ctx.state.pins.get(&(*start_pin).into());
        let end_data = ctx.state.pins.get(&(*end_pin).into());

        if let (Some(start_pin_data), Some(end_pin_data)) = (start_data, end_data) {
            let start = start_pin_data.pos;
            let end = end_pin_data.pos;

            let is_selected = ctx.state.selected_links.contains(link_id);
            let is_hovered = ctx.state.hovered_link == Some(*link_id);

            let color = if is_selected {
                ctx.style.get_color(ColorStyle::LinkSelected)
            } else if is_hovered {
                ctx.style.get_color(ColorStyle::LinkHovered)
            } else {
                ctx.style.get_color(ColorStyle::Link)
            };

            // Draw link with markers
            render::draw_link_with_markers(
                draw_list,
                start,
                end,
                *style,
                color,
                ctx.style.link_thickness,
                ctx.style.link_start_marker,
                ctx.style.link_end_marker,
                ctx.style.link_marker_size,
            );

            // Draw label if present
            if let Some(label_text) = label {
                render::draw_link_label(draw_list, start, end, *style, label_text, &ctx.style);
            }
        }
    }

    // Draw link creation preview
    if ctx.state.click_interaction == ClickInteraction::LinkCreation {
        if let Some(start_pin) = ctx.state.link_creation.start_pin_id {
            if let Some(start_data) = ctx.state.pins.get(&start_pin) {
                let start_pos = start_data.pos;
                let end_pos = if let Some(end_pin) = ctx.state.link_creation.end_pin_id {
                    ctx.state.pins.get(&end_pin).map(|p| p.pos).unwrap_or(ui.io().mouse_pos())
                } else {
                    ui.io().mouse_pos()
                };

                // Use denied color if validation failed
                let color = match ctx.state.link_creation.validation_result {
                    ConnectionResult::Allow => [1.0, 1.0, 0.6, 0.9], // Link creation color (yellowish)
                    ConnectionResult::Deny => [0.5, 0.5, 0.5, 0.6], // Dimmed gray, no feedback
                    ConnectionResult::DenyWithFeedback => ctx.style.get_color(ColorStyle::LinkDenied), // Red
                };
                // Use the configured link creation style
                render::draw_link_styled(draw_list, start_pos, end_pos, ctx.style.link_creation_style, color, ctx.style.link_thickness);
            }
        }
    }

    // Draw box selection
    if ctx.state.click_interaction == ClickInteraction::BoxSelection {
        render::draw_box_selection(
            draw_list,
            ctx.state.box_selection.start,
            ctx.state.box_selection.current,
            &ctx.style,
        );
    }

    // Draw helper lines (alignment guides)
    if !ctx.state.helper_lines.horizontal.is_empty() || !ctx.state.helper_lines.vertical.is_empty() {
        let edge_color = ctx.style.get_color(ColorStyle::HelperLine);
        let center_color = ctx.style.get_color(ColorStyle::HelperLineCenter);
        render::draw_helper_lines(
            draw_list,
            render::HelperLineParams {
                horizontal: &ctx.state.helper_lines.horizontal,
                horizontal_types: &ctx.state.helper_lines.horizontal_types,
                vertical: &ctx.state.helper_lines.vertical,
                vertical_types: &ctx.state.helper_lines.vertical_types,
                canvas_pos: ctx.state.canvas_origin,
                canvas_size: ctx.state.canvas_size,
                edge_color,
                center_color,
            },
        );
    }

    // Draw nodes
    for &node_id in &ctx.state.node_order.clone() {
        if let Some(node) = ctx.state.nodes.get(&node_id) {
            let screen_pos = ctx.state.grid_to_screen(node.origin);
            let size = get_node_size(ctx, node_id);

            let is_selected = ctx.state.selected_nodes.contains(&node_id);
            let is_hovered = ctx.state.hovered_node == Some(node_id);

            render::draw_node_background(
                draw_list,
                screen_pos,
                size,
                TITLE_BAR_HEIGHT,
                &ctx.style,
                is_hovered,
                is_selected,
                node.title_bar_color,
            );

            // Draw node text (title and attribute labels)
            let text_color = [1.0, 1.0, 1.0, 1.0]; // White text
            render::draw_node_text(
                draw_list,
                screen_pos,
                TITLE_BAR_HEIGHT,
                ATTRIBUTE_HEIGHT,
                &node.title_label,
                &node.attribute_labels,
                text_color,
                size[0], // Use actual node width
            );
        }
    }

    // Draw pins
    for (&pin_id, pin) in &ctx.state.pins {
        let is_hovered = ctx.state.hovered_pin == Some(pin_id);
        let color = if is_hovered {
            ctx.style.get_color(ColorStyle::PinHovered)
        } else {
            pin.color.unwrap_or_else(|| ctx.style.get_color(ColorStyle::Pin))
        };

        // Check if this pin has a link connected
        let is_connected = ctx.state.frame_links.iter().any(|(_, start, end, _, _)| {
            if pin.is_input {
                end.0 == pin_id.0
            } else {
                start.0 == pin_id.0
            }
        });

        render::draw_pin(draw_list, pin.pos, pin.shape, color, &ctx.style, is_connected, is_hovered);
    }

    // Draw mini-map last (on top of everything except debug)
    if ctx.state.show_mini_map {
        render::draw_mini_map(
            draw_list,
            &ctx.style,
            ctx.state.canvas_origin,
            ctx.state.canvas_size,
            ctx.state.panning,
            &ctx.state.nodes,
            &ctx.state.frame_links,
            &ctx.state.pins,
            &ctx.state.selected_nodes,
            ctx.state.mini_map_size_fraction,
            ctx.state.mini_map_location,
        );
    }

    // Draw debug overlay on top of everything
    if ctx.debug.any_enabled() {
        render::render_debug_overlay(draw_list, ui, ctx);
    }
}
