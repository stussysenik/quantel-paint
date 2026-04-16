use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brush {
    pub size: f32,        // radius in pixels
    pub hardness: f32,    // 0.0..=1.0
    pub opacity: f32,     // 0.0..=1.0
    pub spacing: f32,     // distance between stamps as fraction of diameter
    pub color: Color32,
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            size: 12.0,
            hardness: 0.5,
            opacity: 1.0,
            spacing: 0.25,
            color: Color32::from_rgb(0, 212, 255), // cyan
        }
    }
}

impl Brush {
    #[allow(dead_code)]
    pub fn diameter(&self) -> f32 {
        self.size * 2.0
    }

    #[allow(dead_code)]
    pub fn spacing_px(&self) -> f32 {
        self.diameter() * self.spacing
    }

    pub fn to_wgsl_color(&self) -> [f32; 4] {
        let r = self.color.r() as f32 / 255.0;
        let g = self.color.g() as f32 / 255.0;
        let b = self.color.b() as f32 / 255.0;
        let a = self.color.a() as f32 / 255.0;
        [r, g, b, a]
    }
}
