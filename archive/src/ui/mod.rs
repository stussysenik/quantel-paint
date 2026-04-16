pub mod chrome;
pub mod theme;
pub mod toolbox;

use crate::engine::{Brush, Palette};
use egui::{Context, FullOutput, ViewportId};
use toolbox::{ToolboxState, bottom_bar, left_toolbar, right_panel};

#[derive(Default)]
pub struct UiActions {
    pub save_png: bool,
    pub clear_canvas: bool,
}

pub struct UiState {
    pub egui_ctx: Context,
    pub egui_winit: egui_winit::State,
    pub renderer: egui_wgpu::Renderer,
    pub toolbox: ToolboxState,
    pub palette: Palette,
    pub screen_descriptor: egui_wgpu::ScreenDescriptor,
    pub mouse_pos: Option<(f32, f32)>,
}

impl UiState {
    pub fn new(
        window: &winit::window::Window,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        scale_factor: f32,
    ) -> Self {
        let viewport_id = ViewportId::default();
        let egui_ctx = Context::default();
        egui_ctx.set_pixels_per_point(scale_factor);

        let egui_winit = egui_winit::State::new(
            egui_ctx.clone(),
            viewport_id,
            window,
            Some(scale_factor),
            None,
            None,
        );

        let renderer = egui_wgpu::Renderer::new(device, surface_format, None, 1, false);

        let size = window.inner_size();
        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: scale_factor,
        };

        Self {
            egui_ctx,
            egui_winit,
            renderer,
            toolbox: ToolboxState::default(),
            palette: Palette::default(),
            screen_descriptor,
            mouse_pos: None,
        }
    }

    pub fn on_window_event(
        &mut self,
        window: &winit::window::Window,
        event: &winit::event::WindowEvent,
    ) -> egui_winit::EventResponse {
        self.egui_winit.on_window_event(window, event)
    }

    pub fn update(&mut self, brush: &mut Brush, window: &winit::window::Window) -> (FullOutput, UiActions) {
        let raw_input = self.egui_winit.take_egui_input(window);
        let mut actions = UiActions::default();

        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            let mut style = (*ctx.style()).clone();
            theme::apply(&mut style);
            ctx.set_style(style);

            // Top strip
            egui::TopBottomPanel::top("top_bar")
                .frame(chrome::panel_frame())
                .exact_height(32.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("QX STUDIO").strong().monospace().size(14.0));
                        ui.separator();
                        if ui.button("File").clicked() {}
                        if ui.button("Edit").clicked() {}
                        if ui.button("View").clicked() {}
                        if ui.button("Help").clicked() {}
                        ui.separator();
                        if ui.button("💾 Save PNG").clicked() {
                            actions.save_png = true;
                        }
                        if ui.button("🗑 Clear").clicked() {
                            actions.clear_canvas = true;
                        }
                    });
                });

            // Left toolbar
            egui::SidePanel::left("left_tools")
                .frame(chrome::panel_frame())
                .exact_width(56.0)
                .show(ctx, |ui| {
                    left_toolbar(ui, &mut self.toolbox, brush);
                });

            // Right panel
            egui::SidePanel::right("right_props")
                .frame(chrome::panel_frame())
                .exact_width(180.0)
                .show(ctx, |ui| {
                    right_panel(ui, brush, &self.palette.colors);
                });

            // Bottom status
            egui::TopBottomPanel::bottom("bottom_status")
                .frame(chrome::panel_frame())
                .exact_height(28.0)
                .show(ctx, |ui| {
                    bottom_bar(ui, (2048, 2048), self.mouse_pos, self.toolbox.zoom);
                });

            // Central canvas area is left empty; we draw the canvas underneath egui
        });

        (full_output, actions)
    }

    pub fn render(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_view: &wgpu::TextureView,
        full_output: FullOutput,
    ) {
        let clipped_primitives = self.egui_ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, image_delta) in &full_output.textures_delta.set {
            self.renderer
                .update_texture(device, queue, *id, image_delta);
        }
        self.renderer
            .update_buffers(device, queue, encoder, &clipped_primitives, &self.screen_descriptor);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("egui_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        // Work around lifetime issue in egui-wgpu render signature
        let pass_static: &mut wgpu::RenderPass<'static> = unsafe {
            std::mem::transmute(&mut pass)
        };
        self.renderer.render(pass_static, &clipped_primitives, &self.screen_descriptor);
    }

    pub fn handle_platform_output(&mut self, window: &winit::window::Window, platform_output: egui::PlatformOutput) {
        self.egui_winit.handle_platform_output(window, platform_output);
    }

    pub fn resize(&mut self, width: u32, height: u32, scale_factor: f32) {
        self.screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [width, height],
            pixels_per_point: scale_factor,
        };
        self.egui_ctx.set_pixels_per_point(scale_factor);
    }
}
