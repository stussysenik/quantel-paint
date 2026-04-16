pub mod engine;
pub mod renderer;
pub mod io;
pub mod app;
pub mod ui;

uniffi::setup_scaffolding!();

#[derive(uniffi::Record)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(uniffi::Record)]
pub struct PaintStamp {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub opacity: f32,
}

#[derive(uniffi::Object)]
pub struct PaintEngine {
    brush: engine::Brush,
}

#[uniffi::export]
impl PaintEngine {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            brush: engine::Brush::default(),
        }
    }

    pub fn set_brush_size(&mut self, size: f32) {
        self.brush.size = size;
    }

    pub fn set_brush_color(&mut self, color: Color) {
        self.brush.color = egui::Color32::from_rgba_unmultiplied(
            (color.r * 255.0) as u8,
            (color.g * 255.0) as u8,
            (color.b * 255.0) as u8,
            (color.a * 255.0) as u8,
        );
    }

    pub fn sample_stroke(
        &self,
        prev: Option<Point>,
        curr: Point,
    ) -> Vec<PaintStamp> {
        let p_prev = prev.map(|p| (p.x, p.y, p.pressure));
        let p_curr = (curr.x, curr.y, curr.pressure);
        
        engine::stroke::StrokeSampler::sample_stroke(p_prev, p_curr, &self.brush)
            .into_iter()
            .map(|s| PaintStamp {
                x: s.x,
                y: s.y,
                size: s.size,
                opacity: s.opacity,
            })
            .collect()
    }
}

#[derive(uniffi::Record)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}
