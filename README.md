# nodal

A pure Rust node editor for [imgui-rs](https://github.com/imgui-rs/imgui-rs), inspired by [imnodes](https://github.com/Nelarius/imnodes).

## Overview

`nodal` provides an immediate-mode node editor that integrates seamlessly with imgui-rs. Unlike the original imnodes (C++) or its bindings, this is a **pure Rust implementation** with no C/C++ dependencies.

## Features

- **Pure Rust** - No C++ compilation, FFI, or bindings required
- **Immediate Mode** - Matches imgui's paradigm; rebuild the UI every frame
- **Scope-based API** - Type-safe nested scopes ensure correct structure at compile time
- **Full Interaction** - Node dragging, link creation, box selection, canvas panning
- **Customizable Styling** - Themes, colors, pin shapes, and layout parameters
- **Event Queries** - Detect link creation, destruction, hover, and selection
- **Mini-map** - Optional overview for large graphs with click-to-navigate
- **Serialization** - Save and load editor state in INI format

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
nodal = { git = "https://github.com/Jasper2-0/nodal" }
```

### Basic Usage

```rust
use nodal::{self as imnodes, PinShape};

// One-time setup (store in your application state)
let ctx = imnodes::Context::new();
let mut editor = ctx.create_editor();
let mut id_gen = editor.new_identifier_generator();

// Generate IDs once (store with your graph data)
let node1 = id_gen.next_node();
let out_pin = id_gen.next_output_pin();
let node2 = id_gen.next_node();
let in_pin = id_gen.next_input_pin();

// Per-frame rendering (call inside your imgui frame loop)
let outer = imnodes::editor(ui, &mut editor, |mut scope| {
    // Add source node
    scope.add_node(node1, |mut node| {
        node.add_titlebar_text("Source");
        node.add_output(out_pin, PinShape::CircleFilled, || {
            ui.text("output");
        });
    });

    // Add destination node
    scope.add_node(node2, |mut node| {
        node.add_titlebar_text("Destination");
        node.add_input(in_pin, PinShape::CircleFilled, || {
            ui.text("input");
        });
    });

    // Draw existing links
    for link in &my_links {
        scope.add_link(link.id, link.start_pin, link.end_pin);
    }
});

// Handle events
if let Some(link) = outer.links_created() {
    println!("New link: {:?} -> {:?}", link.start_pin, link.end_pin);
    // Add to your graph data structure
}

for link_id in outer.get_destroyed_links() {
    // Remove from your graph data structure
}
```

## Architecture

The library follows a three-tier architecture:

1. **Context Layer** - `Context` and `EditorContext` manage global and per-editor state
2. **Scope Layer** - `editor()`, `EditorScope`, `NodeScope` provide the immediate-mode API
3. **Query Layer** - `OuterScope` returns events after rendering completes

### Scope Hierarchy

```
editor()           → EditorScope    (add nodes, links, mini-map)
  └─ add_node()    → NodeScope      (add title, pins, attributes)
      ├─ add_input()               (input pin on left)
      ├─ add_output()              (output pin on right)
      └─ add_static_attribute()    (non-connectable content)
  └─ add_link()                    (connect output to input)
→ OuterScope                        (query events after rendering)
```

## Styling

Customize appearance through the `Style` struct:

```rust
let style = editor.get_style();

// Use a preset theme
*style = Style::dark();   // Default dark theme
*style = Style::light();  // Light theme
*style = Style::classic(); // Classic imgui colors

// Or customize individual settings
style.set_color(ColorStyle::NodeBackground, [0.2, 0.2, 0.2, 1.0]);
style.grid_spacing = 32.0;
style.node_corner_rounding = 8.0;
style.link_thickness = 3.0;
```

### Pin Shapes

Available pin shapes:
- `PinShape::Circle` / `PinShape::CircleFilled`
- `PinShape::Triangle` / `PinShape::TriangleFilled`
- `PinShape::Quad` / `PinShape::QuadFilled`

Pins are drawn filled when connected, outlined when disconnected.

## Input Configuration

Configure input behavior for different platforms:

```rust
let io = editor.get_io();

// Enable middle mouse emulation for laptops
io.emulate_three_button_mouse = true;  // Alt + Left Click = Pan

// Change multi-select modifier
io.multi_select_modifier = ModifierKey::Ctrl;  // Default: Shift
```

## Coordinate Systems

The editor uses three coordinate systems:

| System | Origin | Use Case |
|--------|--------|----------|
| Screen Space | Top-left of window | Absolute positioning |
| Editor Space | Top-left of editor widget | Relative to canvas |
| Grid Space | Logical origin (panning-adjusted) | **Save/load positions** |

Always use `CoordinateSystem::GridSpace` when saving node positions.

## Serialization

Save and load editor state:

```rust
// Save to string
let ini = editor.save_to_ini_string();

// Load from string
editor.load_from_ini_string(&ini);

// Or use files
editor.save_to_ini_file(Path::new("layout.ini"))?;
editor.load_from_ini_file(Path::new("layout.ini"))?;
```

## Mini-map

Add a mini-map for navigation in large graphs:

```rust
scope.mini_map(0.2, MiniMapLocation::BottomRight);

// Or with hover callback
scope.mini_map_with_callback(0.2, MiniMapLocation::BottomRight, |node_id| {
    ui.tooltip_text(format!("Node: {:?}", node_id));
});
```

Locations: `TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`

## Comparison with imnodes (C++)

| Feature | imnodes (C++) | nodal (Rust) |
|---------|---------------|----------------------|
| Dependencies | C++ compiler, cimnodes | Pure Rust, imgui only |
| Build complexity | Complex (C++ toolchain) | Simple (`cargo build`) |
| API style | Begin/End pairs | Scope closures |
| Platform support | Via bindings | Native Rust |
| Type safety | Runtime checks | Compile-time enforcement |

## Examples

Example applications demonstrating nodal usage:

- `simple.rs` - Basic two-node setup
- `comprehensive/` - Full-featured demo with multiple node types
- `stress_test/` - Performance testing with large graphs

Note: Examples require additional windowing/rendering dependencies (winit, wgpu, dear-imgui-wgpu).

## License

MIT License - see LICENSE file for details.
