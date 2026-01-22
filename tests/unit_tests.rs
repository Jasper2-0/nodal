//! Unit tests for nodal library.

mod common;

use nodal::*;
use nodal::scopes_pub::*;

//=============================================================================
// Coordinate Conversion Tests
//=============================================================================

mod coordinate_tests {
    use super::*;

    #[test]
    fn grid_to_screen_applies_panning_and_canvas_offset() {
        let (_ctx, mut editor) = common::create_test_context();
        editor.state.panning = [100.0, 50.0];
        editor.state.canvas_origin = [200.0, 100.0];

        let result = editor.state.grid_to_screen([10.0, 20.0]);
        // grid -> editor: [10+100, 20+50] = [110, 70]
        // editor -> screen: [110+200, 70+100] = [310, 170]
        assert_eq!(result, [310.0, 170.0]);
    }

    #[test]
    fn screen_to_grid_reverses_grid_to_screen() {
        let (_ctx, mut editor) = common::create_test_context();
        editor.state.panning = [100.0, 50.0];
        editor.state.canvas_origin = [200.0, 100.0];

        let original = [50.0, 75.0];
        let screen = editor.state.grid_to_screen(original);
        let back = editor.state.screen_to_grid(screen);

        assert!((original[0] - back[0]).abs() < 0.001);
        assert!((original[1] - back[1]).abs() < 0.001);
    }

    #[test]
    fn coordinate_conversion_with_zero_panning() {
        let (_ctx, mut editor) = common::create_test_context();
        editor.state.panning = [0.0, 0.0];
        editor.state.canvas_origin = [0.0, 0.0];

        let pos = [100.0, 200.0];
        assert_eq!(editor.state.grid_to_screen(pos), pos);
        assert_eq!(editor.state.screen_to_grid(pos), pos);
    }

    #[test]
    fn coordinate_conversion_with_negative_panning() {
        let (_ctx, mut editor) = common::create_test_context();
        editor.state.panning = [-50.0, -25.0];
        editor.state.canvas_origin = [0.0, 0.0];

        let result = editor.state.grid_to_screen([100.0, 100.0]);
        assert_eq!(result, [50.0, 75.0]);
    }
}

//=============================================================================
// Node Sizing Tests
//=============================================================================

mod node_sizing_tests {
    use super::*;

    #[test]
    fn node_height_with_single_pin() {
        // Title (24) + 1 attribute row (24) = 48, snapped to grid
        let height = calculate_node_height(1, 0);
        assert_eq!(height, 48.0);

        let height = calculate_node_height(0, 1);
        assert_eq!(height, 48.0);
    }

    #[test]
    fn node_height_uses_max_of_inputs_and_outputs() {
        // 3 inputs, 1 output -> uses 3 rows
        let height = calculate_node_height(3, 1);
        // Title (24) + 3 rows (72) = 96
        assert_eq!(height, 96.0);

        // 1 input, 4 outputs -> uses 4 rows
        let height = calculate_node_height(1, 4);
        // Title (24) + 4 rows (96) = 120
        assert_eq!(height, 120.0);
    }

    #[test]
    fn node_height_with_no_pins() {
        // Title (24) + min body (24) = 48
        let height = calculate_node_height(0, 0);
        assert_eq!(height, 48.0);
    }

    #[test]
    fn node_height_snaps_to_grid() {
        // All heights should be multiples of 24 (GRID_UNIT)
        for inputs in 0..10 {
            for outputs in 0..10 {
                let height = calculate_node_height(inputs, outputs);
                assert_eq!(height % 24.0, 0.0, "Height {height} not snapped for {inputs}x{outputs}");
            }
        }
    }

    #[test]
    fn node_width_minimum() {
        // Even with no content, width should be at least MIN_NODE_WIDTH (96)
        let width = calculate_node_width(0.0, 0.0, 0.0);
        assert_eq!(width, MIN_NODE_WIDTH);
    }

    #[test]
    fn node_width_accommodates_title() {
        // Long title should expand width
        let width = calculate_node_width(150.0, 0.0, 0.0);
        // Title needs: 150 + 2*8 (padding) = 166, snapped to 168
        assert!(width >= 168.0);
    }

    #[test]
    fn node_width_accommodates_labels() {
        // Wide input + output labels
        let width = calculate_node_width(0.0, 60.0, 60.0);
        // Body needs: 16 (pin) + 60 + 16 (gap) + 60 + 16 (pin) = 168
        assert!(width >= 168.0);
    }

    #[test]
    fn node_width_snaps_to_grid() {
        // All widths should be multiples of 24 (GRID_UNIT)
        for title in [0.0, 50.0, 100.0, 150.0, 200.0] {
            for input in [0.0, 30.0, 60.0, 90.0] {
                for output in [0.0, 30.0, 60.0, 90.0] {
                    let width = calculate_node_width(title, input, output);
                    assert_eq!(width % 24.0, 0.0, "Width {width} not snapped");
                }
            }
        }
    }
}

//=============================================================================
// State Management Tests
//=============================================================================

mod state_tests {
    use super::*;

    #[test]
    fn begin_frame_clears_per_frame_state() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();

        let node1 = gen.next_node();
        let pin1 = gen.next_input_pin();
        let out1 = gen.next_output_pin();

        // Set some per-frame state
        editor.state.hovered_node = Some(node1);
        editor.state.hovered_pin = Some(pin1.into());
        editor.state.created_link = Some(Link {
            start_node: node1,
            end_node: node1,
            start_pin: out1,
            end_pin: pin1,
            created_from_snap: false,
        });
        editor.state.copy_requested = true;

        // Begin new frame
        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);

        // Per-frame state should be cleared
        assert!(editor.state.hovered_node.is_none());
        assert!(editor.state.hovered_pin.is_none());
        assert!(editor.state.created_link.is_none());
        assert!(!editor.state.copy_requested);

        drop(ctx); // Keep ctx alive
    }

    #[test]
    fn begin_frame_preserves_persistent_state() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();
        let node1 = gen.next_node();

        // Set persistent state
        editor.state.panning = [100.0, 50.0];
        editor.state.selected_nodes.push(node1);
        common::add_test_node(&mut editor, node1, [0.0, 0.0]);

        // Begin new frame
        editor.state.begin_frame([0.0, 0.0], [800.0, 600.0]);

        // Persistent state should be preserved
        assert_eq!(editor.state.panning, [100.0, 50.0]);
        assert!(editor.state.selected_nodes.contains(&node1));
        assert!(editor.state.nodes.contains_key(&node1));

        drop(ctx);
    }

    #[test]
    fn begin_frame_sets_canvas_dimensions() {
        let (_ctx, mut editor) = common::create_test_context();

        editor.state.begin_frame([100.0, 50.0], [1024.0, 768.0]);

        assert_eq!(editor.state.canvas_origin, [100.0, 50.0]);
        assert_eq!(editor.state.canvas_size, [1024.0, 768.0]);
    }
}

//=============================================================================
// ID Generation Tests
//=============================================================================

mod id_tests {
    use super::*;

    #[test]
    fn identifier_generator_produces_unique_node_ids() {
        let ctx = Context::new();
        let editor = ctx.create_editor();
        let mut gen = editor.new_identifier_generator();

        let mut ids = Vec::new();
        for _ in 0..100 {
            ids.push(gen.next_node());
        }

        // Check all IDs are unique by comparing consecutive pairs
        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                assert_ne!(ids[i], ids[j], "Duplicate node IDs at indices {i} and {j}");
            }
        }
    }

    #[test]
    fn identifier_generator_produces_unique_pin_ids() {
        let ctx = Context::new();
        let editor = ctx.create_editor();
        let mut gen = editor.new_identifier_generator();

        let input1 = gen.next_input_pin();
        let input2 = gen.next_input_pin();
        let output1 = gen.next_output_pin();
        let output2 = gen.next_output_pin();

        assert_ne!(input1.get(), input2.get());
        assert_ne!(output1.get(), output2.get());
        // Inputs and outputs share the same ID space
        assert_ne!(input1.get(), output1.get());
    }

    #[test]
    fn identifier_generator_produces_unique_link_ids() {
        let ctx = Context::new();
        let editor = ctx.create_editor();
        let mut gen = editor.new_identifier_generator();

        let link1 = gen.next_link();
        let link2 = gen.next_link();
        let link3 = gen.next_link();

        assert_ne!(link1, link2);
        assert_ne!(link2, link3);
        assert_ne!(link1, link3);
    }
}

//=============================================================================
// Style Tests
//=============================================================================

mod style_tests {
    use super::*;

    #[test]
    fn dark_theme_has_dark_background() {
        let style = Style::dark();
        let bg = style.get_color(ColorStyle::GridBackground);
        // Dark theme background should have low RGB values
        assert!(bg[0] < 0.3);
        assert!(bg[1] < 0.3);
        assert!(bg[2] < 0.3);
    }

    #[test]
    fn classic_theme_has_lighter_background() {
        let style = Style::classic();
        let bg = style.get_color(ColorStyle::GridBackground);
        // Classic theme background should have higher RGB values than dark
        let dark_style = Style::dark();
        let dark_bg = dark_style.get_color(ColorStyle::GridBackground);
        assert!(bg[0] > dark_bg[0] || bg[1] > dark_bg[1] || bg[2] > dark_bg[2]);
    }

    #[test]
    fn set_color_persists() {
        let mut style = Style::dark();
        let custom_color = [1.0, 0.5, 0.25, 1.0];

        style.set_color(ColorStyle::NodeBackground, custom_color);
        assert_eq!(style.get_color(ColorStyle::NodeBackground), custom_color);
    }

    #[test]
    fn style_flags_default_values() {
        let style = Style::dark();

        // Check some default flag values
        assert!(style.flags.grid_lines); // Grid lines on by default
    }
}

//=============================================================================
// Link Style Tests
//=============================================================================

mod link_style_tests {
    use super::*;

    #[test]
    fn link_style_default_is_bezier() {
        let style = LinkStyle::default();
        assert!(matches!(style, LinkStyle::Bezier));
    }

    #[test]
    fn link_marker_default_is_none() {
        let marker = LinkMarker::default();
        assert!(matches!(marker, LinkMarker::None));
    }

    #[test]
    fn link_style_next_cycles_through_all() {
        let style = LinkStyle::Bezier;
        let style = style.next();
        assert!(matches!(style, LinkStyle::Straight));
        let style = style.next();
        assert!(matches!(style, LinkStyle::StepHorizontal));
        let style = style.next();
        assert!(matches!(style, LinkStyle::Smoothstep));
        let style = style.next();
        assert!(matches!(style, LinkStyle::Bezier)); // Wraps around
    }

    #[test]
    fn link_style_prev_cycles_backwards() {
        let style = LinkStyle::Bezier;
        let style = style.prev();
        assert!(matches!(style, LinkStyle::Smoothstep));
        let style = style.prev();
        assert!(matches!(style, LinkStyle::StepHorizontal));
        let style = style.prev();
        assert!(matches!(style, LinkStyle::Straight));
        let style = style.prev();
        assert!(matches!(style, LinkStyle::Bezier)); // Wraps around
    }
}

//=============================================================================
// Selection Tests
//=============================================================================

mod selection_tests {
    use super::*;

    #[test]
    fn selecting_node_adds_to_selection() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();
        let node1 = gen.next_node();

        common::add_test_node(&mut editor, node1, [0.0, 0.0]);

        assert!(!editor.state.selected_nodes.contains(&node1));

        editor.state.selected_nodes.push(node1);

        assert!(editor.state.selected_nodes.contains(&node1));

        drop(ctx);
    }

    #[test]
    fn clear_selection_removes_all() {
        let (ctx, mut editor) = common::create_test_context();
        let mut gen = editor.new_identifier_generator();
        let node1 = gen.next_node();
        let node2 = gen.next_node();
        let link1 = gen.next_link();

        editor.state.selected_nodes.push(node1);
        editor.state.selected_nodes.push(node2);
        editor.state.selected_links.push(link1);

        editor.state.selected_nodes.clear();
        editor.state.selected_links.clear();

        assert!(editor.state.selected_nodes.is_empty());
        assert!(editor.state.selected_links.is_empty());

        drop(ctx);
    }
}
