//! Interaction handling for the node editor.
//!
//! This module is organized into focused submodules:
//! - [`hover`]: Hover detection for nodes, pins, and links
//! - [`drag`]: Node dragging with grid snapping and multi-select
//! - [`link_creation`]: Link creation state machine with validation
//! - [`box_selection`]: Box selection for nodes and links
//! - [`helper_lines`]: Alignment guides during node dragging
//! - [`keyboard`]: Keyboard shortcuts (delete, clipboard, undo/redo)
//! - [`minimap`]: Mini-map click and hover handling
//! - [`collision`]: Node collision detection and overlap prevention
//!
//! ## Panning Methods
//!
//! The canvas can be panned using:
//! - **Middle mouse button**: Click and drag
//! - **Alt + Left click**: When `emulate_three_button_mouse` is enabled
//! - **Scroll wheel / Trackpad**: Two-finger scroll on macOS trackpad or mouse wheel
//!   (enabled by default via `scroll_to_pan`)
//! - **Space + Left drag**: Hold space and drag with left mouse button
//!   (enabled by default via `space_to_pan`)

// Made public for testing via interaction_pub module
pub mod box_selection;
pub mod collision;
pub mod drag;
mod helper_lines;
pub mod hover;
mod keyboard;
pub mod link_creation;
mod minimap;
pub mod pin_value_drag;

use dear_imgui_rs::Ui;
use crate::context::EditorContext;
use crate::context::ModifierKey;
use crate::state::ClickInteraction;

/// Checks if a modifier key is currently pressed.
pub fn is_modifier_pressed(ui: &Ui, modifier: ModifierKey) -> bool {
    match modifier {
        ModifierKey::None => true,
        ModifierKey::Ctrl => ui.io().key_ctrl(),
        ModifierKey::Shift => ui.io().key_shift(),
        ModifierKey::Alt => ui.io().key_alt(),
        ModifierKey::Super => ui.io().key_super(),
    }
}

/// Clamps panning to keep the viewport center near the content center.
///
/// Limits how far the viewport center can stray from the content center,
/// expressed as a fraction of the canvas size. This provides consistent
/// behavior regardless of content size.
fn clamp_panning_to_bounds(ctx: &mut EditorContext) {
    if !ctx.io.bounded_panning || ctx.state.nodes.is_empty() {
        return;
    }

    // Compute AABB of all nodes in grid space
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;

    for node in ctx.state.nodes.values() {
        let size = node.computed_size.unwrap_or([120.0, 60.0]);
        min_x = min_x.min(node.origin[0]);
        min_y = min_y.min(node.origin[1]);
        max_x = max_x.max(node.origin[0] + size[0]);
        max_y = max_y.max(node.origin[1] + size[1]);
    }

    // Content center in grid space
    let content_center_x = (min_x + max_x) / 2.0;
    let content_center_y = (min_y + max_y) / 2.0;

    // Canvas size
    let canvas_w = ctx.state.canvas_size[0];
    let canvas_h = ctx.state.canvas_size[1];

    // Viewport center in grid space: grid_pos = editor_pos - panning
    // Editor center is (canvas_w/2, canvas_h/2), so grid center is:
    // viewport_center = canvas_center - panning
    //
    // We want: |viewport_center - content_center| <= max_distance
    // Which means: |canvas_center - panning - content_center| <= max_distance
    //
    // Solving for panning:
    // canvas_center - content_center - max_distance <= panning <= canvas_center - content_center + max_distance

    // Maximum distance viewport center can be from content center (as fraction of canvas)
    let max_offset_fraction = ctx.io.pan_bounds_margin;
    let max_offset_x = canvas_w * max_offset_fraction;
    let max_offset_y = canvas_h * max_offset_fraction;

    // Panning that would center content perfectly
    let center_pan_x = canvas_w / 2.0 - content_center_x;
    let center_pan_y = canvas_h / 2.0 - content_center_y;

    // Clamp panning to stay within max offset from centered position
    ctx.state.panning[0] = ctx.state.panning[0].clamp(
        center_pan_x - max_offset_x,
        center_pan_x + max_offset_x,
    );
    ctx.state.panning[1] = ctx.state.panning[1].clamp(
        center_pan_y - max_offset_y,
        center_pan_y + max_offset_y,
    );
}

/// Handles all user interaction (mouse, keyboard) for the node editor.
///
/// This is the main entry point for interaction handling, called once per frame
/// after nodes and links have been submitted but before rendering.
///
/// # Interaction Flow
///
/// 1. Update hover state (what's under the mouse)
/// 2. Handle deletion (Delete/Backspace keys)
/// 3. Handle clipboard shortcuts (Cmd/Ctrl+C/X/V/D/Z)
/// 4. Handle panning (middle mouse or Alt+left click)
/// 5. Handle mini-map clicks
/// 6. Process click state machine (None → Node/Link/BoxSelection/LinkCreation)
///
/// # Panics (debug builds only)
///
/// Panics if pin positions haven't been updated (i.e., if NodeScope::finalize()
/// wasn't called for all nodes before this function).
pub fn handle_interaction(ui: &Ui, ctx: &mut EditorContext, is_canvas_hovered: bool) {
    // Verify pin positions are valid before doing any interaction that depends on them
    #[cfg(debug_assertions)]
    ctx.state.assert_pins_valid();
    let mouse_pos = ui.io().mouse_pos();
    let mouse_delta = ui.io().mouse_delta();
    let left_clicked = ui.is_mouse_clicked(dear_imgui_rs::MouseButton::Left);
    let left_down = ui.is_mouse_down(dear_imgui_rs::MouseButton::Left);
    let middle_down = ui.is_mouse_down(dear_imgui_rs::MouseButton::Middle);
    let delete_pressed = ui.is_key_pressed(dear_imgui_rs::Key::Delete)
        || ui.is_key_pressed(dear_imgui_rs::Key::Backspace);

    // Check multi-select modifier using IO config
    let multi_select_modifier = ctx.io.multi_select_modifier;
    let multi_select_held = is_modifier_pressed(ui, multi_select_modifier);
    let alt_held = ui.io().key_alt();
    let space_held = ui.is_key_down(dear_imgui_rs::Key::Space);

    // Emulate middle mouse button if configured
    let emulated_middle = ctx.io.emulate_three_button_mouse
        && left_down
        && is_modifier_pressed(ui, ctx.io.alt_mouse_button);
    let effective_middle_down = middle_down || emulated_middle;

    // Update hover state
    hover::update_hover_state(ctx, mouse_pos);

    // Update mini-map hover state
    if ctx.state.show_mini_map {
        ctx.state.mini_map_hovered_node = minimap::check_minimap_hover(ctx, mouse_pos);
    }

    // Handle deletion
    if delete_pressed {
        keyboard::handle_deletion(ctx);
    }

    // Handle copy/paste keyboard shortcuts
    keyboard::handle_clipboard_shortcuts(ui, ctx);

    // Handle panning (middle mouse or emulated)
    if effective_middle_down && is_canvas_hovered {
        ctx.state.panning[0] += mouse_delta[0];
        ctx.state.panning[1] += mouse_delta[1];
        clamp_panning_to_bounds(ctx);
    }

    // Handle scroll/trackpad panning
    if ctx.io.scroll_to_pan && is_canvas_hovered {
        let wheel_v = ui.io().mouse_wheel();
        let wheel_h = ui.io().mouse_wheel_h();

        if wheel_v != 0.0 || wheel_h != 0.0 {
            let speed = ctx.io.scroll_pan_speed;
            // Vertical scroll moves canvas up/down (inverted for natural scrolling feel)
            // Horizontal scroll moves canvas left/right
            ctx.state.panning[0] += wheel_h * speed;
            ctx.state.panning[1] += wheel_v * speed;
            clamp_panning_to_bounds(ctx);
        }
    }

    // Handle space + left mouse drag panning
    if ctx.io.space_to_pan && space_held && is_canvas_hovered {
        ui.set_mouse_cursor(Some(dear_imgui_rs::MouseCursor::Hand));
        if left_down {
            ctx.state.panning[0] += mouse_delta[0];
            ctx.state.panning[1] += mouse_delta[1];
            clamp_panning_to_bounds(ctx);
        }
    }

    // Handle mini-map click-to-pan
    if left_clicked && ctx.state.show_mini_map {
        if let Some(new_panning) = minimap::check_minimap_click(ctx, mouse_pos) {
            ctx.state.panning = new_panning;
            clamp_panning_to_bounds(ctx);
            return; // Consume the click
        }
    }

    // Skip interaction handling when panning via space+drag or emulating middle mouse
    let is_panning_with_space = ctx.io.space_to_pan && space_held;
    let is_emulating_middle = ctx.io.emulate_three_button_mouse
        && is_modifier_pressed(ui, ctx.io.alt_mouse_button);
    let is_panning = is_panning_with_space || is_emulating_middle;

    // State machine for click interactions
    match ctx.state.click_interaction {
        ClickInteraction::None => {
            handle_click_none(
                ctx,
                mouse_pos,
                left_clicked,
                is_canvas_hovered,
                is_panning,
                multi_select_held,
                alt_held,
            );
        }
        ClickInteraction::Node => {
            drag::handle_node_drag(ctx, mouse_pos, left_down);
        }
        ClickInteraction::LinkCreation => {
            link_creation::handle_link_creation(ctx, ui, left_down);
        }
        ClickInteraction::BoxSelection => {
            box_selection::handle_box_selection(ctx, mouse_pos, left_down);
        }
        ClickInteraction::Link => {
            if !left_down {
                ctx.state.click_interaction = ClickInteraction::None;
            }
        }
        ClickInteraction::PinPending => {
            pin_value_drag::handle_pending(ctx, mouse_pos, left_down);
        }
        ClickInteraction::PinValueDrag => {
            pin_value_drag::handle_value_drag(ctx, mouse_pos, left_down);
        }
    }
}

/// Handles click when no interaction is in progress.
/// Routes to the appropriate handler based on what was clicked.
fn handle_click_none(
    ctx: &mut EditorContext,
    mouse_pos: [f32; 2],
    left_clicked: bool,
    is_canvas_hovered: bool,
    is_panning: bool,
    multi_select_held: bool,
    alt_held: bool,
) {
    if !left_clicked || !is_canvas_hovered || is_panning {
        return;
    }

    // Check what was clicked (in priority order)
    if let Some(pin_id) = ctx.state.hovered_pin {
        // Check if this is an unconnected input pin - if so, start pending interaction
        // to determine if user wants to drag value or create link
        let pin_data = ctx.state.pins.get(&pin_id);
        let is_input = pin_data.map(|p| p.is_input).unwrap_or(false);

        // Check if this input pin has an existing connection
        let is_connected = is_input
            && ctx
                .state
                .frame_links
                .iter()
                .any(|(_, _start, end, _, _)| end.0 == pin_id.0);

        if is_input && !is_connected {
            // Unconnected input pin - start pending to detect drag direction
            pin_value_drag::start_pending(ctx, pin_id, mouse_pos);
        } else {
            // Output pin or connected input - go directly to link creation
            link_creation::start_from_pin(ctx, pin_id);
        }
    } else if let Some(node_id) = ctx.state.hovered_node {
        // Alt+click on node triggers duplicate-and-drag
        if alt_held {
            ctx.state.alt_drag_duplicate_node = Some(node_id);
            ctx.state.alt_drag_mouse_pos = mouse_pos;
            // If the clicked node is part of a multi-selection, duplicate all selected nodes
            ctx.state.alt_drag_duplicate_selected = ctx.state.selected_nodes.len() > 1
                && ctx.state.selected_nodes.contains(&node_id);
        } else {
            drag::start_node_drag(ctx, node_id, mouse_pos, multi_select_held);
        }
    } else if let Some(link_id) = ctx.state.hovered_link {
        handle_link_click(ctx, link_id, multi_select_held);
    } else {
        box_selection::start_box_selection(ctx, mouse_pos, multi_select_held);
    }
}

/// Handles clicking on a link (select it).
fn handle_link_click(ctx: &mut EditorContext, link_id: crate::types::LinkId, multi_select_held: bool) {
    ctx.state.click_interaction = ClickInteraction::Link;
    if !multi_select_held {
        ctx.state.selected_links.clear();
        ctx.state.selected_nodes.clear();
    }
    if !ctx.state.selected_links.contains(&link_id) {
        ctx.state.selected_links.push(link_id);
    }
}
