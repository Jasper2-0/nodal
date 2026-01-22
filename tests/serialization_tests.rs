//! Serialization tests for nodal library.
//!
//! Tests for save/load roundtrip of editor state.

mod common;

use nodal::*;

//=============================================================================
// Serialization Roundtrip Tests
//=============================================================================

mod roundtrip_tests {
    use super::*;

    #[test]
    fn save_and_load_preserves_panning() {
        let (ctx, mut editor) = common::create_test_context();

        // Set specific panning
        editor.state.panning = [123.5, 456.7];

        // Save to string
        let ini = editor.save_to_ini_string();

        // Create fresh editor and load
        let editor2 = ctx.create_editor();
        let mut editor2 = editor2;
        editor2.load_from_ini_string(&ini);

        assert!((editor2.state.panning[0] - 123.5).abs() < 0.001);
        assert!((editor2.state.panning[1] - 456.7).abs() < 0.001);
    }

    #[test]
    fn save_and_load_preserves_node_positions() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let node2 = gen.next_node();

        common::add_test_node(&mut editor, node1, [100.0, 200.0]);
        common::add_test_node(&mut editor, node2, [300.0, 400.0]);

        // Save
        let ini = editor.save_to_ini_string();

        // Load into fresh editor
        let editor2 = ctx.create_editor();
        let mut editor2 = editor2;
        editor2.load_from_ini_string(&ini);

        // Check positions are preserved
        let pos1 = editor2.state.nodes.get(&node1).map(|n| n.origin);
        let pos2 = editor2.state.nodes.get(&node2).map(|n| n.origin);

        assert!(pos1.is_some());
        assert!(pos2.is_some());

        let pos1 = pos1.unwrap();
        let pos2 = pos2.unwrap();

        assert!((pos1[0] - 100.0).abs() < 0.001);
        assert!((pos1[1] - 200.0).abs() < 0.001);
        assert!((pos2[0] - 300.0).abs() < 0.001);
        assert!((pos2[1] - 400.0).abs() < 0.001);
    }

    #[test]
    fn save_produces_valid_ini_format() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        common::add_test_node(&mut editor, node1, [50.0, 75.0]);

        let ini = editor.save_to_ini_string();

        // Check format
        assert!(ini.contains("[Editor]"));
        assert!(ini.contains("Panning="));
        assert!(ini.contains("[Nodes]"));
        assert!(ini.contains("Count="));

        drop(ctx);
    }

    #[test]
    fn load_handles_empty_ini() {
        let (ctx, mut editor) = common::create_test_context();

        let result = editor.load_from_ini_string("");

        // Should return true (parsing succeeded, just nothing to apply)
        assert!(result);

        drop(ctx);
    }

    #[test]
    fn load_handles_minimal_ini() {
        let (ctx, mut editor) = common::create_test_context();

        let ini = "[Editor]\nPanning=0,0\n[Nodes]\nCount=0\n";
        let result = editor.load_from_ini_string(ini);

        assert!(result);
        assert!((editor.state.panning[0] - 0.0).abs() < 0.001);
        assert!((editor.state.panning[1] - 0.0).abs() < 0.001);

        drop(ctx);
    }

    #[test]
    fn load_ignores_malformed_lines() {
        let (ctx, mut editor) = common::create_test_context();

        // Set initial panning
        editor.state.panning = [100.0, 100.0];

        // INI with some malformed lines
        let ini = "[Editor]\n\
                   Panning=50,75\n\
                   InvalidLine\n\
                   AnotherBad=\n\
                   [Nodes]\n\
                   Count=0\n";

        let result = editor.load_from_ini_string(ini);

        // Should still parse the valid parts
        assert!(result);
        assert!((editor.state.panning[0] - 50.0).abs() < 0.001);
        assert!((editor.state.panning[1] - 75.0).abs() < 0.001);

        drop(ctx);
    }

    #[test]
    fn multiple_save_load_cycles_preserve_data() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        common::add_test_node(&mut editor, node1, [123.0, 456.0]);
        editor.state.panning = [789.0, 321.0];

        // Multiple cycles
        for _ in 0..5 {
            let ini = editor.save_to_ini_string();
            editor.load_from_ini_string(&ini);
        }

        // Data should still match
        let pos = editor.state.nodes.get(&node1).map(|n| n.origin).unwrap();
        assert!((pos[0] - 123.0).abs() < 0.001);
        assert!((pos[1] - 456.0).abs() < 0.001);
        assert!((editor.state.panning[0] - 789.0).abs() < 0.001);
        assert!((editor.state.panning[1] - 321.0).abs() < 0.001);

        drop(ctx);
    }

    #[test]
    fn negative_coordinates_preserved() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        common::add_test_node(&mut editor, node1, [-100.0, -200.0]);
        editor.state.panning = [-50.0, -75.0];

        let ini = editor.save_to_ini_string();

        let editor2 = ctx.create_editor();
        let mut editor2 = editor2;
        editor2.load_from_ini_string(&ini);

        assert!((editor2.state.panning[0] - (-50.0)).abs() < 0.001);
        assert!((editor2.state.panning[1] - (-75.0)).abs() < 0.001);

        let pos = editor2.state.nodes.get(&node1).map(|n| n.origin).unwrap();
        assert!((pos[0] - (-100.0)).abs() < 0.001);
        assert!((pos[1] - (-200.0)).abs() < 0.001);
    }

    #[test]
    fn fractional_coordinates_preserved() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        common::add_test_node(&mut editor, node1, [123.456, 789.123]);
        editor.state.panning = [0.001, 999.999];

        let ini = editor.save_to_ini_string();

        let editor2 = ctx.create_editor();
        let mut editor2 = editor2;
        editor2.load_from_ini_string(&ini);

        // Allow for some floating point precision loss
        assert!((editor2.state.panning[0] - 0.001).abs() < 0.01);
        assert!((editor2.state.panning[1] - 999.999).abs() < 0.01);

        let pos = editor2.state.nodes.get(&node1).map(|n| n.origin).unwrap();
        assert!((pos[0] - 123.456).abs() < 0.01);
        assert!((pos[1] - 789.123).abs() < 0.01);
    }
}

//=============================================================================
// INI Format Tests
//=============================================================================

mod format_tests {
    use super::*;

    #[test]
    fn save_includes_all_nodes() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        // Add multiple nodes
        let nodes: Vec<_> = (0..5).map(|_| gen.next_node()).collect();
        for (i, &node_id) in nodes.iter().enumerate() {
            common::add_test_node(&mut editor, node_id, [(i * 100) as f32, (i * 50) as f32]);
        }

        let ini = editor.save_to_ini_string();

        // Count should be 5
        assert!(ini.contains("Count=5"));

        // All nodes should be present
        for node_id in &nodes {
            assert!(ini.contains(&format!("Node_{}=", node_id.get())));
        }

        drop(ctx);
    }

    #[test]
    fn load_creates_missing_nodes() {
        let (ctx, mut editor) = common::create_test_context();

        // Load INI that references nodes not in state
        let ini = "[Editor]\n\
                   Panning=0,0\n\
                   [Nodes]\n\
                   Count=2\n\
                   Node_999=100,200\n\
                   Node_888=300,400\n";

        editor.load_from_ini_string(ini);

        // Nodes should be created
        let node999 = NodeId::new(999);
        let node888 = NodeId::new(888);

        assert!(editor.state.nodes.contains_key(&node999));
        assert!(editor.state.nodes.contains_key(&node888));

        let pos999 = editor.state.nodes.get(&node999).map(|n| n.origin).unwrap();
        let pos888 = editor.state.nodes.get(&node888).map(|n| n.origin).unwrap();

        assert!((pos999[0] - 100.0).abs() < 0.001);
        assert!((pos999[1] - 200.0).abs() < 0.001);
        assert!((pos888[0] - 300.0).abs() < 0.001);
        assert!((pos888[1] - 400.0).abs() < 0.001);

        drop(ctx);
    }
}
