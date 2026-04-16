use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, Style, Vec2, Visuals};

pub fn apply(style: &mut Style) {
    let bg = Color32::from_rgb(26, 26, 29);
    let panel = Color32::from_rgb(38, 38, 44);
    let accent_cyan = Color32::from_rgb(0, 212, 255);
    let accent_magenta = Color32::from_rgb(255, 0, 160);
    let text = Color32::from_rgb(230, 230, 230);
    let _text_dim = Color32::from_rgb(160, 160, 170);

    style.visuals = Visuals::dark();
    let visuals = &mut style.visuals;

    visuals.override_text_color = Some(text);
    visuals.panel_fill = panel;
    visuals.window_fill = panel;
    visuals.window_stroke = Stroke::new(1.0, accent_cyan);
    visuals.widgets.noninteractive.weak_bg_fill = panel;
    visuals.widgets.noninteractive.bg_fill = panel;
    visuals.widgets.inactive.weak_bg_fill = bg;
    visuals.widgets.inactive.bg_fill = bg;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, text);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(50, 50, 58);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(50, 50, 58);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, accent_cyan);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(60, 60, 70);
    visuals.widgets.active.bg_fill = Color32::from_rgb(60, 60, 70);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, accent_magenta);
    visuals.selection.bg_fill = accent_cyan.linear_multiply(0.2);
    visuals.selection.stroke = Stroke::new(1.0, accent_cyan);
    visuals.window_corner_radius = CornerRadius::same(0);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;
    visuals.faint_bg_color = bg;
    visuals.extreme_bg_color = Color32::from_rgb(18, 18, 20);
    visuals.hyperlink_color = accent_cyan;
    visuals.warn_fg_color = Color32::from_rgb(255, 176, 0);
    visuals.error_fg_color = Color32::from_rgb(255, 60, 60);

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.window_margin = Margin::same(12);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);

    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(20.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        FontId::new(13.0, FontFamily::Monospace),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::new(12.0, FontFamily::Proportional),
    );
}
