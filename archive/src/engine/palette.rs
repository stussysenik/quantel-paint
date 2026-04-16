use egui::Color32;

pub struct Palette {
    pub colors: Vec<Color32>,
}

impl Default for Palette {
    fn default() -> Self {
        Self::quantel_classic()
    }
}

impl Palette {
    /// Generate a 256-color palette reminiscent of classic broadcast paint systems.
    pub fn quantel_classic() -> Self {
        let mut colors = Vec::with_capacity(256);

        // First 16: grayscale
        for i in 0..16 {
            let v = (i * 17) as u8;
            colors.push(Color32::from_rgb(v, v, v));
        }

        // Next 32: skin tones / warm spectrum
        for i in 0..32 {
            let t = i as f32 / 31.0;
            let r = 180 + (75.0 * t) as u8;
            let g = (100.0 + 80.0 * t) as u8;
            let b = (60.0 + 60.0 * t) as u8;
            colors.push(Color32::from_rgb(r, g, b));
        }

        // Next 48: reds -> oranges -> yellows
        for i in 0..48 {
            let t = i as f32 / 47.0;
            let r = 255;
            let g = (t * 255.0) as u8;
            let b = 0;
            colors.push(Color32::from_rgb(r, g, b));
        }

        // Next 48: greens -> cyans
        for i in 0..48 {
            let t = i as f32 / 47.0;
            let r = ((1.0 - t) * 255.0) as u8;
            let g = 255;
            let b = (t * 128.0) as u8;
            colors.push(Color32::from_rgb(r, g, b));
        }

        // Next 48: blues -> magentas
        for i in 0..48 {
            let t = i as f32 / 47.0;
            let r = (t * 255.0) as u8;
            let g = ((1.0 - t) * 128.0) as u8;
            let b = 255;
            colors.push(Color32::from_rgb(r, g, b));
        }

        // Last 64: saturated primaries / secondaries at varying brightness
        for i in 0..64 {
            let t = i as f32 / 63.0;
            let brightness = 0.4 + t * 0.6;
            let idx = i % 6;
            let (r, g, b) = match idx {
                0 => (255, 0, 0),    // red
                1 => (255, 128, 0),  // orange
                2 => (255, 255, 0),  // yellow
                3 => (0, 255, 0),    // green
                4 => (0, 212, 255),  // cyan
                5 => (255, 0, 160), // magenta
                _ => (255, 255, 255),
            };
            colors.push(Color32::from_rgb(
                (r as f32 * brightness) as u8,
                (g as f32 * brightness) as u8,
                (b as f32 * brightness) as u8,
            ));
        }

        colors.truncate(256);
        Self { colors }
    }
}
