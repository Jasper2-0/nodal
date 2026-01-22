//! Keyboard shortcut handling.
//!
//! Handles:
//! - Delete/Backspace for deletion
//! - Cmd/Ctrl+C/X/V/D for clipboard operations
//! - Cmd/Ctrl+Z/Y for undo/redo
//! - Cmd/Ctrl+E for cycling link styles
//! - Cmd/Ctrl+A for select all

use dear_imgui_rs::Ui;

use crate::context::EditorContext;

/// Handles deletion of selected nodes and links.
pub fn handle_deletion(ctx: &mut EditorContext) {
    // Delete selected links
    for link_id in ctx.state.selected_links.clone() {
        ctx.state.destroyed_links.push(link_id);
        ctx.state.links.remove(&link_id);
    }
    ctx.state.selected_links.clear();

    // Delete selected nodes
    for node_id in ctx.state.selected_nodes.clone() {
        ctx.state.nodes.remove(&node_id);
        ctx.state.destroyed_nodes.push(node_id);
    }
    ctx.state.selected_nodes.clear();
}

/// Handles clipboard and editor keyboard shortcuts.
///
/// Shortcuts handled:
/// - Cmd/Ctrl+C - Copy selected nodes
/// - Cmd/Ctrl+X - Cut selected nodes
/// - Cmd/Ctrl+V - Paste
/// - Cmd/Ctrl+D - Duplicate selected nodes
/// - Cmd/Ctrl+Z - Undo
/// - Cmd/Ctrl+Shift+Z / Cmd/Ctrl+Y - Redo
/// - Cmd/Ctrl+E - Cycle link style (when links are selected)
/// - Cmd/Ctrl+A - Select all nodes and links
///
/// On macOS, uses Command key instead of Ctrl.
///
/// This function only sets flags that the application can query via OuterScope.
/// The application is responsible for implementing the actual operations.
pub fn handle_clipboard_shortcuts(ui: &Ui, ctx: &mut EditorContext) {
    // On macOS, key_super is Command. On other platforms, use Ctrl.
    let modifier_held = if cfg!(target_os = "macos") {
        ui.io().key_super()
    } else {
        ui.io().key_ctrl()
    };

    if !modifier_held {
        return;
    }

    let has_node_selection = !ctx.state.selected_nodes.is_empty();
    let has_link_selection = !ctx.state.selected_links.is_empty();

    // Cmd/Ctrl+C - Copy
    if ui.is_key_pressed(dear_imgui_rs::Key::C) && has_node_selection {
        ctx.state.copy_requested = true;
    }

    // Cmd/Ctrl+X - Cut
    if ui.is_key_pressed(dear_imgui_rs::Key::X) && has_node_selection {
        ctx.state.cut_requested = true;
    }

    // Cmd/Ctrl+V - Paste
    if ui.is_key_pressed(dear_imgui_rs::Key::V) {
        ctx.state.paste_requested = true;
    }

    // Cmd/Ctrl+D - Duplicate (copy then paste)
    if ui.is_key_pressed(dear_imgui_rs::Key::D) && has_node_selection {
        ctx.state.duplicate_requested = true;
    }

    // Cmd/Ctrl+Z - Undo
    if ui.is_key_pressed(dear_imgui_rs::Key::Z) && !ui.io().key_shift() {
        ctx.state.undo_requested = true;
    }

    // Cmd/Ctrl+Shift+Z or Cmd/Ctrl+Y - Redo
    if (ui.is_key_pressed(dear_imgui_rs::Key::Z) && ui.io().key_shift())
        || ui.is_key_pressed(dear_imgui_rs::Key::Y)
    {
        ctx.state.redo_requested = true;
    }

    // Cmd/Ctrl+E - Cycle link style
    if ui.is_key_pressed(dear_imgui_rs::Key::E) && has_link_selection {
        ctx.state.cycle_link_style_requested = true;
    }

    // Cmd/Ctrl+A - Select all
    if ui.is_key_pressed(dear_imgui_rs::Key::A) {
        ctx.state.select_all_requested = true;
    }
}
