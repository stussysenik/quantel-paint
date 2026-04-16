use crate::engine::{Brush, Stamp, StrokeSampler};
use crate::renderer::{canvas::BrushUniforms, Renderer};
use crate::ui::UiState;

pub struct App {
    pub brush: Brush,
    pub renderer: Renderer,
    pub ui: UiState,
    pub window: std::sync::Arc<winit::window::Window>,
    pub is_painting: bool,
    pub last_pen_pos: Option<(f32, f32, f32)>, // x, y, pressure
}

// Panel sizes must match ui/toolbox.rs and ui/mod.rs
const TOP_BAR: f32 = 32.0;
const BOTTOM_BAR: f32 = 28.0;
const LEFT_BAR: f32 = 56.0;
const RIGHT_BAR: f32 = 180.0;

impl App {
    pub fn screen_to_canvas(&self, screen_x: f32, screen_y: f32) -> Option<(f32, f32)> {
        let size = self.window.inner_size();
        let w = size.width as f32;
        let h = size.height as f32;

        let avail_w = w - LEFT_BAR - RIGHT_BAR;
        let avail_h = h - TOP_BAR - BOTTOM_BAR;
        if avail_w <= 0.0 || avail_h <= 0.0 {
            return None;
        }

        // Center the canvas in the available area, fit to bounds
        let canvas_w = 2048.0;
        let canvas_h = 2048.0;
        let scale = (avail_w / canvas_w).min(avail_h / canvas_h);
        let disp_w = canvas_w * scale;
        let disp_h = canvas_h * scale;
        let offset_x = LEFT_BAR + (avail_w - disp_w) * 0.5;
        let offset_y = TOP_BAR + (avail_h - disp_h) * 0.5;

        let local_x = screen_x - offset_x;
        let local_y = screen_y - offset_y;

        if local_x < 0.0 || local_y < 0.0 || local_x > disp_w || local_y > disp_h {
            return None;
        }

        let canvas_x = local_x / scale;
        let canvas_y = local_y / scale;
        Some((canvas_x, canvas_y))
    }

    pub fn apply_stamp(&mut self, stamp: &Stamp) {
        let uniforms = BrushUniforms {
            center: [stamp.x, stamp.y],
            radius: stamp.size,
            hardness: self.brush.hardness,
            opacity: stamp.opacity,
            color: self.brush.to_wgsl_color(),
            _pad: [0.0; 4],
        };
        self.renderer
            .canvas
            .dispatch_stamp(self.renderer.device(), self.renderer.queue(), uniforms);
    }

    pub fn on_mouse_move(&mut self, x: f32, y: f32) {
        self.ui.mouse_pos = self.screen_to_canvas(x, y);

        if !self.is_painting {
            return;
        }

        let Some((cx, cy)) = self.ui.mouse_pos else {
            self.last_pen_pos = None;
            return;
        };

        let pressure = 1.0; // TODO: tablet pressure
        let stamps = StrokeSampler::sample_stroke(self.last_pen_pos, (cx, cy, pressure), &self.brush);
        for stamp in stamps {
            self.apply_stamp(&stamp);
        }
        self.last_pen_pos = Some((cx, cy, pressure));
    }

    pub fn on_mouse_down(&mut self, x: f32, y: f32) {
        if let Some((cx, cy)) = self.screen_to_canvas(x, y) {
            self.is_painting = true;
            let pressure = 1.0;
            self.last_pen_pos = Some((cx, cy, pressure));
            let stamp = Stamp {
                x: cx,
                y: cy,
                size: self.brush.size * pressure,
                opacity: self.brush.opacity * pressure,
            };
            self.apply_stamp(&stamp);
        }
    }

    pub fn on_mouse_up(&mut self) {
        self.is_painting = false;
        self.last_pen_pos = None;
    }
}
