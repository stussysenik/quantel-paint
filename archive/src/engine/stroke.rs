use super::Brush;

#[derive(Debug, Clone, Copy)]
pub struct Stamp {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub opacity: f32,
}

pub struct StrokeSampler;

impl StrokeSampler {
    /// Given a previous and current pen position (with pressure), generate stamps.
    pub fn sample_stroke(
        prev: Option<(f32, f32, f32)>, // x, y, pressure
        curr: (f32, f32, f32),
        brush: &Brush,
    ) -> Vec<Stamp> {
        let mut stamps = Vec::new();

        let (cx, cy, pressure) = curr;
        let size = brush.size * pressure.max(0.1);
        let opacity = brush.opacity * pressure.max(0.1);

        let Some((px, py, _)) = prev else {
            stamps.push(Stamp {
                x: cx,
                y: cy,
                size,
                opacity,
            });
            return stamps;
        };

        let dx = cx - px;
        let dy = cy - py;
        let dist = (dx * dx + dy * dy).sqrt();
        let spacing = (size * 2.0 * brush.spacing).max(1.0);

        if dist < 0.5 {
            // Too close, skip
            return stamps;
        }

        let steps = (dist / spacing).ceil() as usize;
        for i in 0..=steps {
            let t = i as f32 / steps.max(1) as f32;
            let x = px + dx * t;
            let y = py + dy * t;
            stamps.push(Stamp {
                x,
                y,
                size,
                opacity,
            });
        }

        stamps
    }
}
