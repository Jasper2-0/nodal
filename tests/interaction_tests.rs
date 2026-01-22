//! Interaction tests for nodal library.
//!
//! Tests for hover detection, box selection, node dragging, and link creation.

mod common;

use nodal::*;
use nodal::interaction_pub::*;

//=============================================================================
// Hover Detection Tests
//=============================================================================

mod hover_tests {
    use super::*;

    #[test]
    fn hover_detects_node_under_mouse() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        common::add_test_node(&mut editor, node1, [0.0, 0.0]);

        // Set up canvas dimensions
        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];

        // Re-add node after begin_frame clears
        common::add_test_node(&mut editor, node1, [0.0, 0.0]);

        // Mouse over the node (default size is 96x48)
        update_hover_state(&mut editor, [50.0, 24.0]);

        assert_eq!(editor.state.hovered_node, Some(node1));
        assert!(editor.state.hovered_pin.is_none());

        drop(ctx);
    }

    #[test]
    fn hover_detects_pin_with_priority_over_node() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let input1 = gen.next_input_pin();

        // Set up canvas
        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];

        // Add node with pins using helper
        common::add_node_with_pins(&mut editor, node1, [100.0, 100.0], &[input1], &[]);

        // Pin position is at [100, 100 + 24 + 12] = [100, 136] for first input
        // The helper sets pin positions, let's check and hover near the pin
        let pin_pos = editor.state.pins.get(&input1.into()).map(|p| p.pos).unwrap_or([0.0, 0.0]);

        // Hover exactly on the pin
        update_hover_state(&mut editor, pin_pos);

        assert!(editor.state.hovered_pin.is_some());
        // Pin hover takes priority, so node should not be hovered
        assert!(editor.state.hovered_node.is_none());

        drop(ctx);
    }

    #[test]
    fn hover_clears_when_mouse_moves_away() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        common::add_test_node(&mut editor, node1, [0.0, 0.0]);

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_test_node(&mut editor, node1, [0.0, 0.0]);

        // Hover over node
        update_hover_state(&mut editor, [50.0, 24.0]);
        assert!(editor.state.hovered_node.is_some());

        // Move far away
        update_hover_state(&mut editor, [500.0, 500.0]);
        assert!(editor.state.hovered_node.is_none());

        drop(ctx);
    }

    #[test]
    fn hover_respects_z_order() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let node2 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];

        // Add overlapping nodes
        common::add_test_node(&mut editor, node1, [0.0, 0.0]);
        common::add_test_node(&mut editor, node2, [20.0, 20.0]); // Overlaps node1

        // Mouse at overlap point - should detect node2 (added later, on top)
        update_hover_state(&mut editor, [60.0, 40.0]);

        // node_order is checked in reverse, so node2 (last) should be found first
        assert_eq!(editor.state.hovered_node, Some(node2));

        drop(ctx);
    }
}

//=============================================================================
// Box Selection Tests
//=============================================================================

mod box_selection_tests {
    use super::*;

    #[test]
    fn box_selection_starts_correctly() {
        let (ctx, mut editor) = common::create_test_context();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);

        start_box_selection(&mut editor, [100.0, 100.0], false);

        assert_eq!(editor.state.click_interaction, ClickInteraction::BoxSelection);
        assert_eq!(editor.state.box_selection.start, [100.0, 100.0]);
        assert_eq!(editor.state.box_selection.current, [100.0, 100.0]);

        drop(ctx);
    }

    #[test]
    fn box_selection_clears_selection_when_not_shift() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        editor.state.selected_nodes.push(node1);

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        // Re-add selection (begin_frame doesn't clear selected_nodes)
        editor.state.selected_nodes.push(node1);

        start_box_selection(&mut editor, [100.0, 100.0], false);

        // Selection should be cleared when not using multi-select
        assert!(editor.state.selected_nodes.is_empty());

        drop(ctx);
    }

    #[test]
    fn box_selection_preserves_selection_with_shift() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.selected_nodes.push(node1);

        start_box_selection(&mut editor, [100.0, 100.0], true);

        // Pre-selected nodes should be saved for additive selection
        assert!(editor.state.box_selection.pre_selected_nodes.contains(&node1));

        drop(ctx);
    }

    #[test]
    fn box_selection_selects_intersecting_nodes() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let node2 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];

        // Add nodes at different positions
        common::add_test_node(&mut editor, node1, [50.0, 50.0]);  // Will be inside box
        common::add_test_node(&mut editor, node2, [300.0, 300.0]); // Will be outside box

        // Start box selection
        start_box_selection(&mut editor, [0.0, 0.0], false);

        // Drag to create a box that intersects node1 but not node2
        handle_box_selection(&mut editor, [200.0, 200.0], true);

        assert!(editor.state.selected_nodes.contains(&node1));
        assert!(!editor.state.selected_nodes.contains(&node2));

        drop(ctx);
    }

    #[test]
    fn box_selection_ends_on_mouse_release() {
        let (ctx, mut editor) = common::create_test_context();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);

        start_box_selection(&mut editor, [100.0, 100.0], false);
        assert_eq!(editor.state.click_interaction, ClickInteraction::BoxSelection);

        // Mouse released (left_down = false)
        handle_box_selection(&mut editor, [200.0, 200.0], false);

        assert_eq!(editor.state.click_interaction, ClickInteraction::None);

        drop(ctx);
    }
}

//=============================================================================
// Node Drag Tests
//=============================================================================

mod drag_tests {
    use super::*;

    #[test]
    fn node_drag_starts_correctly() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_test_node(&mut editor, node1, [100.0, 100.0]);

        start_node_drag(&mut editor, node1, [120.0, 110.0], false);

        assert_eq!(editor.state.click_interaction, ClickInteraction::Node);
        assert_eq!(editor.state.dragging_node, Some(node1));
        assert!(editor.state.selected_nodes.contains(&node1));

        drop(ctx);
    }

    #[test]
    fn node_drag_selects_clicked_node() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let node2 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_test_node(&mut editor, node1, [100.0, 100.0]);
        common::add_test_node(&mut editor, node2, [300.0, 100.0]);

        // Select node1 initially
        editor.state.selected_nodes.push(node1);

        // Start dragging node2 without shift - should clear node1 and select node2
        start_node_drag(&mut editor, node2, [320.0, 110.0], false);

        assert!(!editor.state.selected_nodes.contains(&node1));
        assert!(editor.state.selected_nodes.contains(&node2));

        drop(ctx);
    }

    #[test]
    fn node_drag_adds_to_selection_with_shift() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let node2 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_test_node(&mut editor, node1, [100.0, 100.0]);
        common::add_test_node(&mut editor, node2, [300.0, 100.0]);

        // Select node1 initially
        editor.state.selected_nodes.push(node1);

        // Start dragging node2 with shift - should add to selection
        start_node_drag(&mut editor, node2, [320.0, 110.0], true);

        assert!(editor.state.selected_nodes.contains(&node1));
        assert!(editor.state.selected_nodes.contains(&node2));

        drop(ctx);
    }

    #[test]
    fn node_drag_moves_node() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_test_node(&mut editor, node1, [100.0, 100.0]);

        // Disable grid snapping for predictable results
        editor.get_style().flags.grid_snapping = false;
        editor.get_style().flags.helper_lines = false;

        // Start drag at node origin
        start_node_drag(&mut editor, node1, [100.0, 100.0], false);

        // Drag to new position
        handle_node_drag(&mut editor, [150.0, 150.0], true);

        let new_origin = editor.state.nodes.get(&node1).map(|n| n.origin);
        assert_eq!(new_origin, Some([150.0, 150.0]));

        drop(ctx);
    }

    #[test]
    fn node_drag_ends_on_mouse_release() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_test_node(&mut editor, node1, [100.0, 100.0]);

        start_node_drag(&mut editor, node1, [100.0, 100.0], false);
        assert_eq!(editor.state.click_interaction, ClickInteraction::Node);

        // Release mouse
        handle_node_drag(&mut editor, [150.0, 150.0], false);

        assert_eq!(editor.state.click_interaction, ClickInteraction::None);
        assert!(editor.state.dragging_node.is_none());

        drop(ctx);
    }
}

//=============================================================================
// Link Creation Tests
//=============================================================================

mod link_creation_tests {
    use super::*;

    #[test]
    fn link_creation_starts_from_output_pin() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let output1 = gen.next_output_pin();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_node_with_pins(&mut editor, node1, [100.0, 100.0], &[], &[output1]);

        start_from_pin(&mut editor, output1.into());

        assert_eq!(editor.state.click_interaction, ClickInteraction::LinkCreation);
        assert_eq!(editor.state.link_creation.start_pin_id, Some(output1.into()));
        assert!(editor.state.link_creation.start_pin_is_output);

        drop(ctx);
    }

    #[test]
    fn link_creation_starts_from_input_pin() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let input1 = gen.next_input_pin();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_node_with_pins(&mut editor, node1, [100.0, 100.0], &[input1], &[]);

        start_from_pin(&mut editor, input1.into());

        assert_eq!(editor.state.click_interaction, ClickInteraction::LinkCreation);
        assert_eq!(editor.state.link_creation.start_pin_id, Some(input1.into()));
        assert!(!editor.state.link_creation.start_pin_is_output);

        drop(ctx);
    }

    #[test]
    fn link_started_event_is_set() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let output1 = gen.next_output_pin();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);
        editor.state.panning = [0.0, 0.0];
        common::add_node_with_pins(&mut editor, node1, [100.0, 100.0], &[], &[output1]);

        start_from_pin(&mut editor, output1.into());

        assert_eq!(editor.state.link_started, Some(output1.into()));

        drop(ctx);
    }
}

//=============================================================================
// State Transition Tests
//=============================================================================

mod state_tests {
    use super::*;

    #[test]
    fn click_interaction_transitions() {
        let (ctx, mut editor) = common::create_test_context();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);

        // Initial state
        assert_eq!(editor.state.click_interaction, ClickInteraction::None);

        // Start box selection
        start_box_selection(&mut editor, [0.0, 0.0], false);
        assert_eq!(editor.state.click_interaction, ClickInteraction::BoxSelection);

        // End box selection
        handle_box_selection(&mut editor, [100.0, 100.0], false);
        assert_eq!(editor.state.click_interaction, ClickInteraction::None);

        drop(ctx);
    }
}

//=============================================================================
// Helper Line Tests
//=============================================================================

mod helper_line_tests {
    use super::*;
    use nodal::AlignmentType;

    #[test]
    fn helper_lines_start_empty() {
        let (ctx, mut editor) = common::create_test_context();

        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);

        assert!(editor.state.helper_lines.horizontal.is_empty());
        assert!(editor.state.helper_lines.vertical.is_empty());
        assert!(editor.state.helper_lines.horizontal_types.is_empty());
        assert!(editor.state.helper_lines.vertical_types.is_empty());

        drop(ctx);
    }

    #[test]
    fn alignment_type_default_is_edge() {
        let align = AlignmentType::default();
        assert_eq!(align, AlignmentType::Edge);
    }

    #[test]
    fn alignment_types_are_distinct() {
        assert_ne!(AlignmentType::Edge, AlignmentType::Center);
    }

    #[test]
    fn helper_line_state_clears_correctly() {
        let (ctx, mut editor) = common::create_test_context();

        // Set some values
        editor.state.helper_lines.horizontal.push(100.0);
        editor.state.helper_lines.vertical.push(200.0);
        editor.state.helper_lines.horizontal_types.push(AlignmentType::Center);
        editor.state.helper_lines.vertical_types.push(AlignmentType::Edge);

        // Clear
        editor.state.helper_lines = Default::default();

        assert!(editor.state.helper_lines.horizontal.is_empty());
        assert!(editor.state.helper_lines.vertical.is_empty());
        assert!(editor.state.helper_lines.horizontal_types.is_empty());
        assert!(editor.state.helper_lines.vertical_types.is_empty());

        drop(ctx);
    }
}
