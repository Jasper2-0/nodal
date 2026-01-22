//! Mini-map rendering and layout calculations.
//!
//! The mini-map provides an overview of the entire node graph, showing:
//! - Node positions as small rectangles
//! - Links as simple lines
//! - Current viewport as a highlighted region
//!
//! Users can click on the mini-map to navigate to different parts of the graph.

use dear_imgui_rs::DrawListMut;
use crate::state::NodeData;
use crate::style::{ColorStyle, MiniMapLocation, Style};
use crate::types::{LinkId, LinkStyle, NodeId, OutputPinId, InputPinId, PinId, Vec2};
use std::collections::HashMap;

/// Mini-map layout calculations.
///
/// Contains pre-computed values for mini-map rendering and interaction.
/// This struct is used to maintain consistency between rendering and
/// hit-testing for mini-map clicks.
pub struct MiniMapLayout {
    /// Position of the mini-map (top-left corner) in screen space.
    pub pos: Vec2,
    /// Width of the mini-map.
    pub width: f32,
    /// Height of the mini-map.
    pub height: f32,
    /// Minimum X in grid space (with margin).
    pub grid_min_x: f32,
    /// Minimum Y in grid space (with margin).
    pub grid_min_y: f32,
    /// Scale factor from grid space to mini-map space.
    pub scale: f32,
}

impl MiniMapLayout {
    /// Calculates mini-map layout from canvas and node data.
    ///
    /// Returns `None` if there are no nodes (nothing to show in mini-map).
    ///
    /// # Parameters
    ///
    /// - `canvas_pos`: top-left corner of the canvas in screen space
    /// - `canvas_size`: dimensions of the canvas
    /// - `size_fraction`: mini-map size as fraction of canvas (0.1 to 0.5)
    /// - `location`: which corner to place the mini-map
    /// - `nodes`: map of all nodes
    /// - `padding`: padding from canvas edge
    pub fn calculate(
        canvas_pos: Vec2,
        canvas_size: Vec2,
        size_fraction: f32,
        location: MiniMapLocation,
        nodes: &HashMap<NodeId, NodeData>,
        padding: f32,
    ) -> Option<Self> {
        if nodes.is_empty() {
            return None;
        }

        // Calculate mini-map dimensions
        let mm_size = canvas_size[0].min(canvas_size[1]) * size_fraction;
        let width = mm_size;
        let height = mm_size * 0.75; // 4:3 aspect ratio

        // Calculate position based on location
        let pos = match location {
            MiniMapLocation::TopLeft => [
                canvas_pos[0] + padding,
                canvas_pos[1] + padding,
            ],
            MiniMapLocation::TopRight => [
                canvas_pos[0] + canvas_size[0] - width - padding,
                canvas_pos[1] + padding,
            ],
            MiniMapLocation::BottomLeft => [
                canvas_pos[0] + padding,
                canvas_pos[1] + canvas_size[1] - height - padding,
            ],
            MiniMapLocation::BottomRight => [
                canvas_pos[0] + canvas_size[0] - width - padding,
                canvas_pos[1] + canvas_size[1] - height - padding,
            ],
        };

        // Calculate bounding box of all nodes in grid space
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;

        for node in nodes.values() {
            let size = node.computed_size.unwrap_or([120.0, 60.0]);
            min_x = min_x.min(node.origin[0]);
            min_y = min_y.min(node.origin[1]);
            max_x = max_x.max(node.origin[0] + size[0]);
            max_y = max_y.max(node.origin[1] + size[1]);
        }

        // Add some margin
        let margin = 50.0;
        min_x -= margin;
        min_y -= margin;
        max_x += margin;
        max_y += margin;

        let content_width = max_x - min_x;
        let content_height = max_y - min_y;

        // Calculate scale to fit content in mini-map
        let scale_x = width / content_width;
        let scale_y = height / content_height;
        let scale = scale_x.min(scale_y);

        Some(Self {
            pos,
            width,
            height,
            grid_min_x: min_x,
            grid_min_y: min_y,
            scale,
        })
    }

    /// Checks if a point is inside the mini-map bounds.
    pub fn contains(&self, point: Vec2) -> bool {
        point[0] >= self.pos[0] && point[0] <= self.pos[0] + self.width
            && point[1] >= self.pos[1] && point[1] <= self.pos[1] + self.height
    }

    /// Converts a grid-space position to mini-map position.
    pub fn grid_to_minimap(&self, grid_pos: Vec2) -> Vec2 {
        [
            self.pos[0] + (grid_pos[0] - self.grid_min_x) * self.scale,
            self.pos[1] + (grid_pos[1] - self.grid_min_y) * self.scale,
        ]
    }

    /// Converts a mini-map position to grid-space position.
    pub fn minimap_to_grid(&self, mm_pos: Vec2) -> Vec2 {
        [
            (mm_pos[0] - self.pos[0]) / self.scale + self.grid_min_x,
            (mm_pos[1] - self.pos[1]) / self.scale + self.grid_min_y,
        ]
    }
}

/// Draws the mini-map showing an overview of the node graph.
///
/// The mini-map displays:
/// - A semi-transparent background
/// - A viewport indicator showing the current visible area
/// - All nodes as small rectangles (selected nodes highlighted)
/// - All links as simple lines
///
/// # Parameters
///
/// - `draw_list`: imgui draw list to render to
/// - `style`: style configuration for colors
/// - `canvas_pos`: canvas origin in screen space
/// - `canvas_size`: canvas dimensions
/// - `panning`: current pan offset
/// - `nodes`: map of all nodes
/// - `links`: list of all links (id, start_pin, end_pin, style, label)
/// - `pins`: map of all pins (for link endpoint positions)
/// - `selected_nodes`: list of currently selected node IDs
/// - `size_fraction`: mini-map size as fraction of canvas
/// - `location`: which corner to place the mini-map
#[allow(clippy::too_many_arguments)]
pub fn draw_mini_map(
    draw_list: &DrawListMut,
    style: &Style,
    canvas_pos: Vec2,
    canvas_size: Vec2,
    panning: Vec2,
    nodes: &HashMap<NodeId, NodeData>,
    links: &[(LinkId, OutputPinId, InputPinId, LinkStyle, Option<String>)],
    pins: &HashMap<PinId, crate::state::PinData>,
    selected_nodes: &[NodeId],
    size_fraction: f32,
    location: MiniMapLocation,
) {
    let Some(layout) = MiniMapLayout::calculate(
        canvas_pos,
        canvas_size,
        size_fraction,
        location,
        nodes,
        style.mini_map_padding,
    ) else {
        return;
    };

    // Draw mini-map background
    let bg_color = style.get_color(ColorStyle::MiniMapBackground);
    draw_list.add_rect(layout.pos, [layout.pos[0] + layout.width, layout.pos[1] + layout.height], bg_color)
        .filled(true)
        .rounding(4.0)
        .build();

    // Draw visible canvas region (viewport indicator)
    let viewport_min = [-panning[0], -panning[1]];
    let viewport_max = [viewport_min[0] + canvas_size[0], viewport_min[1] + canvas_size[1]];
    let vp_mm_min = layout.grid_to_minimap(viewport_min);
    let vp_mm_max = layout.grid_to_minimap(viewport_max);

    // Clamp to mini-map bounds
    let vp_mm_min = [
        vp_mm_min[0].max(layout.pos[0]),
        vp_mm_min[1].max(layout.pos[1]),
    ];
    let vp_mm_max = [
        vp_mm_max[0].min(layout.pos[0] + layout.width),
        vp_mm_max[1].min(layout.pos[1] + layout.height),
    ];

    let canvas_color = style.get_color(ColorStyle::MiniMapCanvas);
    draw_list.add_rect(vp_mm_min, vp_mm_max, canvas_color)
        .filled(true)
        .build();

    // Draw links first (behind nodes)
    // Links connect node centers for cleaner visual appearance
    let link_color = style.get_color(ColorStyle::MiniMapLink);
    for (_link_id, start_pin, end_pin, _style, _label) in links {
        // Find the nodes that own these pins
        let start_node = pins.get(&(*start_pin).into()).and_then(|p| nodes.get(&p.node_id));
        let end_node = pins.get(&(*end_pin).into()).and_then(|p| nodes.get(&p.node_id));

        if let (Some(start_node), Some(end_node)) = (start_node, end_node) {
            // Calculate node centers in grid space
            let start_size = start_node.computed_size.unwrap_or([120.0, 60.0]);
            let end_size = end_node.computed_size.unwrap_or([120.0, 60.0]);

            let start_center = [
                start_node.origin[0] + start_size[0] / 2.0,
                start_node.origin[1] + start_size[1] / 2.0,
            ];
            let end_center = [
                end_node.origin[0] + end_size[0] / 2.0,
                end_node.origin[1] + end_size[1] / 2.0,
            ];

            let start_mm = layout.grid_to_minimap(start_center);
            let end_mm = layout.grid_to_minimap(end_center);

            draw_list.add_line(start_mm, end_mm, link_color)
                .thickness(1.0)
                .build();
        }
    }

    // Draw nodes (on top of links)
    for (&node_id, node) in nodes {
        let node_mm_pos = layout.grid_to_minimap(node.origin);
        let size = node.computed_size.unwrap_or([120.0, 60.0]);
        let node_mm_size = [size[0] * layout.scale, size[1] * layout.scale];
        let node_mm_end = [node_mm_pos[0] + node_mm_size[0], node_mm_pos[1] + node_mm_size[1]];

        let is_selected = selected_nodes.contains(&node_id);
        let color = if is_selected {
            style.get_color(ColorStyle::MiniMapNodeBackgroundSelected)
        } else {
            style.get_color(ColorStyle::MiniMapNodeBackground)
        };

        draw_list.add_rect(node_mm_pos, node_mm_end, color)
            .filled(true)
            .rounding(2.0)
            .build();

        // Node outline
        let outline_color = style.get_color(ColorStyle::MiniMapNodeOutline);
        draw_list.add_rect(node_mm_pos, node_mm_end, outline_color)
            .thickness(1.0)
            .rounding(2.0)
            .build();
    }

    // Draw mini-map outline
    let outline_color = style.get_color(ColorStyle::MiniMapOutline);
    draw_list.add_rect(layout.pos, [layout.pos[0] + layout.width, layout.pos[1] + layout.height], outline_color)
        .thickness(1.0)
        .rounding(4.0)
        .build();
}
