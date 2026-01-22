//! Pin value drag interaction.
//!
//! Handles vertical dragging on unconnected input pins to adjust their default value.
//! This provides a "virtual slider" UX where dragging up increases the value and
//! dragging down decreases it.

use crate::context::EditorContext;
use crate::state::ClickInteraction;
use crate::types::*;

/// Threshold in pixels before we determine drag direction.
const DIRECTION_THRESHOLD: f32 = 5.0;

/// Sensitivity for value changes (value change per pixel of movement).
const DRAG_SENSITIVITY: f32 = 0.01;

/// Starts a pending pin interaction.
///
/// This is called when the user clicks on an unconnected input pin.
/// We don't know yet if they want to:
/// - Drag vertically to adjust the value
/// - Drag horizontally to create a link
///
/// So we enter a "pending" state and wait to see which direction they drag.
pub fn start_pending(ctx: &mut EditorContext, pin_id: PinId, mouse_pos: [f32; 2]) {
    ctx.state.click_interaction = ClickInteraction::PinPending;
    ctx.state.pin_value_drag.pin_id = Some(pin_id);
    ctx.state.pin_value_drag.start_pos = mouse_pos;
    ctx.state.pin_value_drag.direction_determined = false;
}

/// Handles the pending pin interaction.
///
/// Determines whether the user is dragging vertically (value adjust) or
/// horizontally (link creation) based on mouse movement.
pub fn handle_pending(ctx: &mut EditorContext, mouse_pos: [f32; 2], left_down: bool) {
    if !left_down {
        // Mouse released without determining direction - do nothing
        ctx.state.click_interaction = ClickInteraction::None;
        ctx.state.pin_value_drag = Default::default();
        return;
    }

    let Some(pin_id) = ctx.state.pin_value_drag.pin_id else {
        ctx.state.click_interaction = ClickInteraction::None;
        return;
    };

    let start = ctx.state.pin_value_drag.start_pos;
    let dx = (mouse_pos[0] - start[0]).abs();
    let dy = (mouse_pos[1] - start[1]).abs();

    // Check if we've moved enough to determine direction
    if dx >= DIRECTION_THRESHOLD || dy >= DIRECTION_THRESHOLD {
        if dy > dx {
            // Vertical movement dominant - start value drag
            ctx.state.click_interaction = ClickInteraction::PinValueDrag;
            ctx.state.pin_value_drag.direction_determined = true;
            // Update start_pos to current pos so delta starts from here
            ctx.state.pin_value_drag.start_pos = mouse_pos;
        } else {
            // Horizontal movement dominant - switch to link creation
            ctx.state.click_interaction = ClickInteraction::LinkCreation;
            ctx.state.link_creation.start_pin_id = Some(pin_id);
            ctx.state.link_creation.start_pin_is_output = false; // It's an input pin
            ctx.state.link_started = Some(pin_id);
            ctx.state.pin_value_drag = Default::default();
        }
    }
}

/// Handles the pin value drag interaction.
///
/// Updates the value delta based on vertical mouse movement.
pub fn handle_value_drag(ctx: &mut EditorContext, mouse_pos: [f32; 2], left_down: bool) {
    if !left_down {
        // Mouse released - end the drag
        ctx.state.click_interaction = ClickInteraction::None;
        ctx.state.pin_value_drag = Default::default();
        return;
    }

    let Some(pin_id) = ctx.state.pin_value_drag.pin_id else {
        ctx.state.click_interaction = ClickInteraction::None;
        return;
    };

    // Calculate vertical delta (inverted: moving up = positive delta = increase value)
    let start_y = ctx.state.pin_value_drag.start_pos[1];
    let delta_y = start_y - mouse_pos[1]; // Inverted: up is positive

    // Only emit delta if there's actual movement
    if delta_y.abs() > 0.1 {
        let value_delta = delta_y * DRAG_SENSITIVITY;
        ctx.state.pin_value_delta = Some((InputPinId(pin_id.0), value_delta));
        // Update start position for next frame's delta calculation
        ctx.state.pin_value_drag.start_pos = mouse_pos;
    }
}
