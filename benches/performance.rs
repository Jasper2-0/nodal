//! Performance benchmarks for the nodal editor.
//!
//! Run with: `cargo bench -p nodal`
//!
//! These benchmarks measure the per-frame cost of various operations
//! at different node counts to identify scaling bottlenecks.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use nodal::{
    Context, CoordinateSystem, EditorContext, InputPinId, LinkData, LinkId, NodeData, NodeId,
    OutputPinId, PinData, PinShape,
};

/// Creates a test graph with the specified number of nodes in a grid layout.
///
/// Each node has 2 input pins and 2 output pins.
/// Nodes are laid out in a square grid with 200px horizontal and 120px vertical spacing.
fn create_test_graph(node_count: usize) -> (Context, EditorContext) {
    let ctx = Context::new();
    let mut editor = ctx.create_editor();

    // Calculate grid dimensions
    let cols = (node_count as f32).sqrt().ceil() as usize;
    let spacing_x = 200.0;
    let spacing_y = 120.0;

    // Pre-generate all IDs
    let mut id_gen = editor.new_identifier_generator();
    let mut nodes: Vec<(NodeId, Vec<InputPinId>, Vec<OutputPinId>)> = Vec::with_capacity(node_count);

    for _ in 0..node_count {
        let node_id = id_gen.next_node();
        let inputs = vec![id_gen.next_input_pin(), id_gen.next_input_pin()];
        let outputs = vec![id_gen.next_output_pin(), id_gen.next_output_pin()];
        nodes.push((node_id, inputs, outputs));
    }

    // Set up node positions and register pins
    for (i, (node_id, inputs, outputs)) in nodes.iter().enumerate() {
        let x = (i % cols) as f32 * spacing_x;
        let y = (i / cols) as f32 * spacing_y;

        editor.set_node_position(*node_id, [x, y], CoordinateSystem::GridSpace);

        // Register pins with the editor state
        for (pin_idx, pin_id) in inputs.iter().enumerate() {
            let pin_y = y + 30.0 + (pin_idx as f32 * 24.0);
            editor.state.pins.insert(
                (*pin_id).into(),
                PinData {
                    node_id: *node_id,
                    is_input: true,
                    shape: PinShape::CircleFilled,
                    pos: [x, pin_y],
                    color: None,
                },
            );
        }

        for (pin_idx, pin_id) in outputs.iter().enumerate() {
            let pin_y = y + 30.0 + (pin_idx as f32 * 24.0);
            editor.state.pins.insert(
                (*pin_id).into(),
                PinData {
                    node_id: *node_id,
                    is_input: false,
                    shape: PinShape::CircleFilled,
                    pos: [x + 150.0, pin_y],
                    color: None,
                },
            );
        }

        // Create node data
        editor.state.nodes.insert(
            *node_id,
            NodeData {
                origin: [x, y],
                title_bar_color: None,
                input_pins: inputs.clone(),
                output_pins: outputs.clone(),
                title_label: format!("Node {}", i),
                attribute_labels: vec![],
                computed_size: Some([150.0, 80.0]),
            },
        );
        editor.state.node_order.push(*node_id);
    }

    // Create links between adjacent nodes (each node connects to the next)
    for i in 0..(node_count.saturating_sub(1)) {
        let (_, _, outputs) = &nodes[i];
        let (_, inputs, _) = &nodes[i + 1];

        if !outputs.is_empty() && !inputs.is_empty() {
            let link_id = LinkId::new(i as i32);
            editor.state.links.insert(
                link_id,
                LinkData {
                    start_pin: outputs[0],
                    end_pin: inputs[0],
                    color: None,
                },
            );
        }
    }

    // Set canvas size for visibility calculations
    editor.state.canvas_size = [1920.0, 1080.0];
    editor.state.canvas_origin = [0.0, 0.0];

    (ctx, editor)
}

/// Benchmark hover detection at different node counts.
fn bench_hover_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("hover_detection");

    for count in [100, 500, 1000, 5000, 10000] {
        let (_ctx, mut editor) = create_test_graph(count);

        // Mouse position in the middle of the canvas
        let mouse_pos = [500.0, 500.0];

        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| {
                nodal::interaction_pub::update_hover_state(black_box(&mut editor), mouse_pos);
            });
        });
    }

    group.finish();
}

/// Benchmark box selection at different node counts.
fn bench_box_selection(c: &mut Criterion) {
    let mut group = c.benchmark_group("box_selection");

    for count in [100, 500, 1000, 5000, 10000] {
        let (_ctx, mut editor) = create_test_graph(count);

        // Start a box selection
        nodal::interaction_pub::start_box_selection(&mut editor, [100.0, 100.0], false);

        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| {
                // Simulate dragging the box selection
                nodal::interaction_pub::handle_box_selection(
                    black_box(&mut editor),
                    [800.0, 600.0],
                    true, // left_down
                );
            });
        });
    }

    group.finish();
}

/// Benchmark panning bounds calculation at different node counts.
fn bench_panning_bounds(c: &mut Criterion) {
    let mut group = c.benchmark_group("panning_bounds");

    for count in [100, 500, 1000, 5000, 10000] {
        let (_ctx, editor) = create_test_graph(count);

        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| {
                // Simulate computing bounds by iterating all nodes
                let mut min_x = f32::MAX;
                let mut min_y = f32::MAX;
                let mut max_x = f32::MIN;
                let mut max_y = f32::MIN;

                for node in editor.state.nodes.values() {
                    let size = node.computed_size.unwrap_or([120.0, 60.0]);
                    min_x = min_x.min(node.origin[0]);
                    min_y = min_y.min(node.origin[1]);
                    max_x = max_x.max(node.origin[0] + size[0]);
                    max_y = max_y.max(node.origin[1] + size[1]);
                }

                black_box((min_x, min_y, max_x, max_y))
            });
        });
    }

    group.finish();
}

/// Benchmark node iteration (simulating render pass without actual drawing).
fn bench_node_iteration(c: &mut Criterion) {
    let mut group = c.benchmark_group("node_iteration");

    for count in [100, 500, 1000, 5000, 10000] {
        let (_ctx, editor) = create_test_graph(count);

        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| {
                // Simulate iterating nodes for rendering
                let mut visible_count = 0;
                let canvas_min = [0.0, 0.0];
                let canvas_max = [1920.0, 1080.0];

                for &node_id in &editor.state.node_order {
                    if let Some(node) = editor.state.nodes.get(&node_id) {
                        let size = node.computed_size.unwrap_or([150.0, 80.0]);
                        let node_max = [node.origin[0] + size[0], node.origin[1] + size[1]];

                        // Simple AABB visibility check
                        if node.origin[0] <= canvas_max[0]
                            && node_max[0] >= canvas_min[0]
                            && node.origin[1] <= canvas_max[1]
                            && node_max[1] >= canvas_min[1]
                        {
                            visible_count += 1;
                        }
                    }
                }

                black_box(visible_count)
            });
        });
    }

    group.finish();
}

/// Benchmark link iteration (simulating link rendering).
fn bench_link_iteration(c: &mut Criterion) {
    let mut group = c.benchmark_group("link_iteration");

    for count in [100, 500, 1000, 5000, 10000] {
        let (_ctx, editor) = create_test_graph(count);

        group.bench_with_input(BenchmarkId::from_parameter(count), &count, |b, _| {
            b.iter(|| {
                let mut link_count = 0;

                for link in editor.state.links.values() {
                    // Simulate looking up pin positions
                    let start_pin = editor.state.pins.get(&link.start_pin.into());
                    let end_pin = editor.state.pins.get(&link.end_pin.into());

                    if start_pin.is_some() && end_pin.is_some() {
                        link_count += 1;
                    }
                }

                black_box(link_count)
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_hover_detection,
    bench_box_selection,
    bench_panning_bounds,
    bench_node_iteration,
    bench_link_iteration,
);

criterion_main!(benches);
