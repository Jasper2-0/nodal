//! Link creation state machine.
//!
//! Handles the creation of links between pins, including:
//! - Starting link creation from a pin click
//! - Detaching existing links
//! - Validation during drag
//! - Proximity connect (auto-connect when hovering near a pin)
//! - Completing or canceling link creation

use dear_imgui_rs::Ui;
use std::time::Instant;

use crate::context::EditorContext;
use crate::state::ClickInteraction;
use crate::types::*;

/// Starts link creation from a clicked pin.
///
/// Behavior depends on pin type:
/// - **Output pins**: Always start a new link (fan-out allowed - one output can
///   connect to multiple inputs)
/// - **Input pins**: If already connected, detaches the existing link and starts
///   dragging from the source output. Otherwise starts a new link.
pub fn start_from_pin(ctx: &mut EditorContext, pin_id: PinId) {
    let is_input = ctx
        .state
        .pins
        .get(&pin_id)
        .map(|p| p.is_input)
        .unwrap_or(false);

    // For output pins: always allow new connections (fan-out)
    // For input pins: check if already connected and detach if so
    if is_input {
        // Check if this input pin has a link connected that we should detach
        let connected_link = ctx
            .state
            .frame_links
            .iter()
            .find(|(_, _start, end, _, _)| end.0 == pin_id.0)
            .map(|(id, start, end, _, _)| (*id, *start, *end));

        if let Some((link_id, start_pin, _end_pin)) = connected_link {
            // Detach the existing link and start dragging from the source output
            ctx.state.click_interaction = ClickInteraction::LinkCreation;
            ctx.state.destroyed_links.push(link_id);
            ctx.state.links.remove(&link_id);

            // Start from the output end of the detached link
            ctx.state.link_creation.start_pin_id = Some(start_pin.into());
            ctx.state.link_creation.start_pin_is_output = true;
            ctx.state.link_started = ctx.state.link_creation.start_pin_id;
            return;
        }
    }

    // No existing link to detach (or it's an output pin) - start new link creation
    ctx.state.click_interaction = ClickInteraction::LinkCreation;
    ctx.state.link_creation.start_pin_id = Some(pin_id);
    ctx.state.link_creation.start_pin_is_output = !is_input;
    ctx.state.link_started = Some(pin_id);
}

/// Handles link creation interaction during mouse drag.
pub fn handle_link_creation(ctx: &mut EditorContext, ui: &Ui, left_down: bool) {
    if left_down {
        let mouse_pos = ui.io().mouse_pos();

        // Update snap target
        ctx.state.link_creation.end_pin_id = ctx.state.hovered_pin;

        // Check for proximity connect if enabled
        if ctx.style.enable_proximity_connect && ctx.state.hovered_pin.is_none() {
            update_proximity_state(ctx, mouse_pos);

            // Check if proximity connect should trigger
            if let (Some(proximity_pin), Some(start_time)) = (
                ctx.state.link_creation.proximity_pin,
                ctx.state.link_creation.proximity_start_time,
            ) {
                let elapsed = start_time.elapsed().as_secs_f32();
                if elapsed >= ctx.style.proximity_connect_delay {
                    // Trigger proximity connect
                    ctx.state.link_creation.end_pin_id = Some(proximity_pin);
                    complete_link_creation(ctx);
                    ctx.state.click_interaction = ClickInteraction::None;
                    ctx.state.link_creation = Default::default();
                    return;
                }
            }
        } else {
            // Clear proximity state if directly hovering a pin
            ctx.state.link_creation.proximity_pin = None;
            ctx.state.link_creation.proximity_start_time = None;
        }

        // Validate the potential connection
        validate_connection(ctx);
    } else {
        // Mouse released - complete or cancel link creation
        complete_link_creation(ctx);
        ctx.state.click_interaction = ClickInteraction::None;
        ctx.state.link_creation = Default::default();
    }
}

/// Validates the current potential connection and updates validation_result.
fn validate_connection(ctx: &mut EditorContext) {
    let (Some(start_pin), Some(end_pin)) = (
        ctx.state.link_creation.start_pin_id,
        ctx.state.hovered_pin,
    ) else {
        // No end pin hovered, reset validation
        ctx.state.link_creation.validation_result = ConnectionResult::Allow;
        return;
    };

    // Determine output and input pins
    let start_is_output = ctx.state.link_creation.start_pin_is_output;
    let end_is_input = ctx
        .state
        .pins
        .get(&end_pin)
        .map(|p| p.is_input)
        .unwrap_or(false);

    let (output_pin, input_pin) = if start_is_output && end_is_input {
        (OutputPinId(start_pin.0), InputPinId(end_pin.0))
    } else if !start_is_output && !end_is_input {
        // Reversed: input started, hovering output
        (OutputPinId(end_pin.0), InputPinId(start_pin.0))
    } else {
        // Invalid combination (both same type) - mark as denied
        ctx.state.link_creation.validation_result = ConnectionResult::Deny;
        return;
    };

    // Call the validator if one is set
    ctx.state.link_creation.validation_result = ctx.validate_connection(output_pin, input_pin);
}

/// Updates proximity connect state during link creation.
fn update_proximity_state(ctx: &mut EditorContext, mouse_pos: [f32; 2]) {
    let radius = ctx.style.proximity_connect_radius;
    let start_is_output = ctx.state.link_creation.start_pin_is_output;
    let Some(start_pin) = ctx.state.link_creation.start_pin_id else {
        return;
    };

    // Find nearest compatible pin within radius
    let proximity_pin = find_proximity_pin(ctx, mouse_pos, start_is_output, radius, start_pin);

    match (ctx.state.link_creation.proximity_pin, proximity_pin) {
        (Some(old), Some(new)) if old == new => {
            // Same pin - keep timer running
        }
        (_, Some(new)) => {
            // New pin entered proximity - validate and start timer
            if is_proximity_pin_valid(ctx, start_pin, new, start_is_output) {
                ctx.state.link_creation.proximity_pin = Some(new);
                ctx.state.link_creation.proximity_start_time = Some(Instant::now());
            } else {
                ctx.state.link_creation.proximity_pin = None;
                ctx.state.link_creation.proximity_start_time = None;
            }
        }
        (_, None) => {
            // No pin in proximity
            ctx.state.link_creation.proximity_pin = None;
            ctx.state.link_creation.proximity_start_time = None;
        }
    }
}

/// Checks if a proximity pin is valid for connection.
fn is_proximity_pin_valid(
    ctx: &EditorContext,
    start_pin: PinId,
    end_pin: PinId,
    start_is_output: bool,
) -> bool {
    let end_is_input = ctx
        .state
        .pins
        .get(&end_pin)
        .map(|p| p.is_input)
        .unwrap_or(false);

    // Check direction compatibility: must be opposite types (output→input or input→output)
    // Valid: start_is_output=true && end_is_input=true, or start_is_output=false && end_is_input=false
    if start_is_output != end_is_input {
        return false;
    }

    // Check validator
    let (output_pin, input_pin) = if start_is_output && end_is_input {
        (OutputPinId(start_pin.0), InputPinId(end_pin.0))
    } else {
        (OutputPinId(end_pin.0), InputPinId(start_pin.0))
    };

    ctx.validate_connection(output_pin, input_pin) == ConnectionResult::Allow
}

/// Finds the nearest compatible pin within the proximity radius.
fn find_proximity_pin(
    ctx: &EditorContext,
    mouse_pos: [f32; 2],
    start_is_output: bool,
    radius: f32,
    start_pin: PinId,
) -> Option<PinId> {
    let radius_sq = radius * radius;
    let mut best_pin: Option<PinId> = None;
    let mut best_dist_sq = radius_sq;

    // Get start node to prevent self-connection
    let start_node = ctx.state.pins.get(&start_pin).map(|p| p.node_id);

    for (&pin_id, pin_data) in &ctx.state.pins {
        // Skip the start pin
        if pin_id == start_pin {
            continue;
        }

        // Skip pins on the same node
        if Some(pin_data.node_id) == start_node {
            continue;
        }

        // Check direction compatibility (need opposite types)
        if start_is_output && !pin_data.is_input {
            continue; // Need input pin
        }
        if !start_is_output && pin_data.is_input {
            continue; // Need output pin
        }

        // Calculate distance
        let dx = pin_data.pos[0] - mouse_pos[0];
        let dy = pin_data.pos[1] - mouse_pos[1];
        let dist_sq = dx * dx + dy * dy;

        if dist_sq < best_dist_sq {
            best_dist_sq = dist_sq;
            best_pin = Some(pin_id);
        }
    }

    best_pin
}

/// Completes link creation, validating and creating the link if valid.
fn complete_link_creation(ctx: &mut EditorContext) {
    let (Some(start_pin), Some(end_pin)) = (
        ctx.state.link_creation.start_pin_id,
        ctx.state.link_creation.end_pin_id,
    ) else {
        // Link was dropped without connecting
        if ctx.state.link_creation.start_pin_id.is_some() {
            ctx.state.link_dropped = ctx.state.link_creation.start_pin_id;
        }
        return;
    };

    // Check if the connection was denied by validator
    if ctx.state.link_creation.validation_result != ConnectionResult::Allow {
        ctx.state.link_dropped = Some(start_pin);
        return;
    }

    // Prevent connecting a pin to itself
    if start_pin == end_pin {
        ctx.state.link_dropped = Some(start_pin);
        return;
    }

    // Verify pins are compatible (output -> input)
    let start_is_output = ctx.state.link_creation.start_pin_is_output;
    let start_data = ctx.state.pins.get(&start_pin);
    let end_data = ctx.state.pins.get(&end_pin);
    let end_is_input = end_data.map(|p| p.is_input).unwrap_or(false);

    // Get node IDs for both pins
    let start_node = start_data.map(|p| p.node_id).unwrap_or(NodeId(0));
    let end_node = end_data.map(|p| p.node_id).unwrap_or(NodeId(0));

    // Prevent connecting pins on the same node
    if start_node == end_node {
        ctx.state.link_dropped = Some(start_pin);
        return;
    }

    if start_is_output && end_is_input {
        // Create link: output -> input
        ctx.state.created_link = Some(Link {
            start_node,
            end_node,
            start_pin: OutputPinId(start_pin.0),
            end_pin: InputPinId(end_pin.0),
            created_from_snap: false,
        });
    } else if !start_is_output && !end_is_input {
        // Reverse: input -> output (swap them)
        ctx.state.created_link = Some(Link {
            start_node: end_node,
            end_node: start_node,
            start_pin: OutputPinId(end_pin.0),
            end_pin: InputPinId(start_pin.0),
            created_from_snap: false,
        });
    } else {
        // Incompatible pin types (both input or both output)
        ctx.state.link_dropped = Some(start_pin);
    }
}
