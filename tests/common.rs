//! Common test utilities for nodal tests.

use nodal::*;

/// Creates a fresh EditorContext for testing.
pub fn create_test_context() -> (Context, EditorContext) {
    let ctx = Context::new();
    let editor = ctx.create_editor();
    (ctx, editor)
}

/// Adds a node to the editor state at the given position.
pub fn add_test_node(editor: &mut EditorContext, node_id: NodeId, origin: [f32; 2]) {
    editor.state.nodes.insert(node_id, NodeData::new(origin));
    editor.state.node_order.push(node_id);
}

/// Adds a node with input and output pins.
#[allow(dead_code)]
pub fn add_node_with_pins(
    editor: &mut EditorContext,
    node_id: NodeId,
    origin: [f32; 2],
    inputs: &[InputPinId],
    outputs: &[OutputPinId],
) {
    let mut node = NodeData::new(origin);
    node.input_pins = inputs.to_vec();
    node.output_pins = outputs.to_vec();
    node.computed_size = Some([120.0, 72.0]); // Default size

    editor.state.nodes.insert(node_id, node);
    editor.state.node_order.push(node_id);

    // Add pin data
    for (i, &pin_id) in inputs.iter().enumerate() {
        editor.state.pins.insert(
            pin_id.into(),
            PinData {
                node_id,
                is_input: true,
                shape: PinShape::CircleFilled,
                pos: [origin[0], origin[1] + 24.0 + (i as f32 + 0.5) * 24.0],
                color: None,
            },
        );
    }

    for (i, &pin_id) in outputs.iter().enumerate() {
        editor.state.pins.insert(
            pin_id.into(),
            PinData {
                node_id,
                is_input: false,
                shape: PinShape::CircleFilled,
                pos: [origin[0] + 120.0, origin[1] + 24.0 + (i as f32 + 0.5) * 24.0],
                color: None,
            },
        );
    }
}
