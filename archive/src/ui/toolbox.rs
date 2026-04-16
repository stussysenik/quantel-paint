use crate::engine::Brush;
use egui::{Color32, Ui, Vec2};

pub struct ToolboxState {
    pub selected_tool: Tool,
    pub zoom: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Brush,
    Eraser,
    Fill,
    Picker,
}

impl Default for ToolboxState {
    fn default() -> Self {
        Self {
            selected_tool: Tool::Brush,
            zoom: 1.0,
        }
    }
}

pub fn left_toolbar(ui: &mut Ui, toolbox: &mut ToolboxState, _brush: &mut Brush) {
    let bg = ui.visuals().widgets.inactive.bg_fill;
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new("TOOLS").monospace().size(10.0).color(Color32::from_rgb(160, 160, 170)));
        ui.separator();

        for (icon, tool) in [
            ("🖌", Tool::Brush),
            ("⛶", Tool::Eraser),
            ("▧", Tool::Fill),
            ("◉", Tool::Picker),
        ] {
            let selected = toolbox.selected_tool == tool;
            let btn = egui::Button::new(
                egui::RichText::new(icon).size(18.0)
            )
            .min_size(Vec2::new(36.0, 36.0))
            .fill(if selected { Color32::from_rgb(0, 212, 255).linear_multiply(0.2) } else { bg })
            .stroke(if selected { egui::Stroke::new(1.0, Color32::from_rgb(0, 212, 255)) } else { ui.visuals().widgets.inactive.fg_stroke });

            if ui.add(btn).clicked() {
                toolbox.selected_tool = tool;
            }
        }
    });
}

pub fn right_panel(ui: &mut Ui, brush: &mut Brush, palette: &[Color32]) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new("BRUSH").monospace().size(10.0).color(Color32::from_rgb(160, 160, 170)));
        ui.separator();

        ui.add(egui::Slider::new(&mut brush.size, 1.0..=200.0).text("Size"));
        ui.add(egui::Slider::new(&mut brush.hardness, 0.0..=1.0).text("Hardness"));
        ui.add(egui::Slider::new(&mut brush.opacity, 0.0..=1.0).text("Opacity"));
        ui.add(egui::Slider::new(&mut brush.spacing, 0.01..=1.0).text("Spacing"));

        ui.separator();
        ui.label(egui::RichText::new("COLOR").monospace().size(10.0).color(Color32::from_rgb(160, 160, 170)));

        // Show current color swatch
        let (rect, _response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 0.0, brush.color);

        ui.separator();

        // Palette grid
        let colors_per_row = 2;
        egui::Grid::new("palette_grid")
            .spacing(Vec2::new(4.0, 4.0))
            .show(ui, |ui| {
                for (i, color) in palette.iter().enumerate() {
                    if i > 0 && i % colors_per_row == 0 {
                        ui.end_row();
                    }
                    let size = Vec2::new(20.0, 20.0);
                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                    ui.painter().rect_filled(rect, 0.0, *color);
                    if response.clicked() {
                        brush.color = *color;
                    }
                    // Highlight selected
                    if brush.color == *color {
                        ui.painter().rect_stroke(rect, 0.0, egui::Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
                    }
                }
            });
    });
}

pub fn bottom_bar(ui: &mut Ui, canvas_size: (u32, u32), mouse_pos: Option<(f32, f32)>, zoom: f32) {
    ui.horizontal(|ui| {
        ui.monospace(format!("CANVAS {}×{}", canvas_size.0, canvas_size.1));
        ui.separator();
        if let Some((x, y)) = mouse_pos {
            ui.monospace(format!("XY {:4.0} {:4.0}", x, y));
        } else {
            ui.monospace("XY ---- ----");
        }
        ui.separator();
        ui.monospace(format!("ZOOM {:.0}%", zoom * 100.0));
    });
}
