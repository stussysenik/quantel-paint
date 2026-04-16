use egui::{Color32, Frame, Margin, Stroke};

pub fn panel_frame() -> Frame {
    Frame::new()
        .fill(Color32::from_rgb(38, 38, 44))
        .stroke(Stroke::new(1.0, Color32::from_rgb(55, 55, 65)))
        .inner_margin(Margin::same(8))
}
