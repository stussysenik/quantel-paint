mod app;
mod engine;
mod io;
mod mcp;
mod renderer;
mod ui;

use app::App;
use clap::Parser;
use std::path::PathBuf;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::Window;

#[derive(Parser, Debug)]
#[command(name = "qpaint")]
#[command(about = "QX Studio - A modern Quantel Paintbox-inspired paint engine")]
struct Cli {
    /// Run in MCP server mode (headless, stdio JSON-RPC)
    #[arg(long)]
    mcp: bool,
}

struct QPaintApp {
    app: Option<App>,
    window: Option<Arc<Window>>,
    cursor_pos: (f32, f32),
}

impl QPaintApp {
    fn new() -> Self {
        Self {
            app: None,
            window: None,
            cursor_pos: (0.0, 0.0),
        }
    }
}

impl ApplicationHandler for QPaintApp {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window_attributes = Window::default_attributes()
            .with_title("QX Studio")
            .with_inner_size(winit::dpi::LogicalSize::new(1440.0, 900.0));

        let window = Arc::new(
            event_loop
                .create_window(window_attributes)
                .expect("Failed to create window"),
        );
        self.window = Some(window.clone());

        let renderer = pollster::block_on(renderer::Renderer::new(window.clone()));
        let scale_factor = window.scale_factor() as f32;
        let ui = ui::UiState::new(
            &window,
            renderer.device(),
            renderer.surface_format,
            scale_factor,
        );

        self.app = Some(App {
            brush: engine::Brush::default(),
            renderer,
            ui,
            window,
            is_painting: false,
            last_pen_pos: None,
        });
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let Some(app) = self.app.as_mut() else {
            return;
        };

        let response = app.ui.on_window_event(&app.window, &event);
        if response.consumed {
            app.window.request_redraw();
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                app.renderer.resize(size.width, size.height);
                app.ui
                    .resize(size.width, size.height, app.window.scale_factor() as f32);
                app.window.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x as f32, position.y as f32);
                app.on_mouse_move(position.x as f32, position.y as f32);
                if app.is_painting {
                    app.window.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                app.on_mouse_down(self.cursor_pos.0, self.cursor_pos.1);
                app.window.request_redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                app.on_mouse_up();
                app.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                render_frame(app);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop) {
        if let Some(app) = self.app.as_ref() {
            if app.is_painting {
                app.window.request_redraw();
            }
        }
    }
}

fn render_frame(app: &mut App) {
    let output = match app.renderer.surface.get_current_texture() {
        Ok(t) => t,
        Err(_) => {
            app.renderer
                .surface
                .configure(app.renderer.device(), &app.renderer.surface_config);
            return;
        }
    };

    let output_view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

    // 1. Blit canvas to screen (clear background first)
    let mut encoder = app
        .renderer
        .gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("main_encoder"),
        });

    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("blit_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &output_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.102,
                        g: 0.102,
                        b: 0.114,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        pass.set_pipeline(&app.renderer.blit.pipeline);
        pass.set_bind_group(0, &app.renderer.blit_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    // 2. Render egui UI on top
    let (full_output, actions) = app.ui.update(&mut app.brush, &app.window);
    app.ui.handle_platform_output(&app.window, full_output.platform_output.clone());
    app.ui.render(
        &mut encoder,
        app.renderer.device(),
        app.renderer.queue(),
        &output_view,
        full_output,
    );

    app.renderer.queue().submit(std::iter::once(encoder.finish()));
    output.present();

    // 3. Handle UI actions after present
    if actions.clear_canvas {
        app.renderer
            .canvas
            .clear(app.renderer.queue(), [26, 26, 29, 255]);
    }

    if actions.save_png {
        let path = PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("Desktop")
            .join("qpaint_export.png");
        match io::save_canvas_png(
            app.renderer.device(),
            app.renderer.queue(),
            &app.renderer.canvas.texture,
            app.renderer.canvas.size.0,
            app.renderer.canvas.size.1,
            &path,
        ) {
            Ok(_) => tracing::info!("Saved canvas to {:?}", path),
            Err(e) => tracing::error!("Failed to save canvas: {}", e),
        }
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    if cli.mcp {
        mcp::run_mcp_server().await;
    } else {
        let event_loop = EventLoop::new().expect("Failed to create event loop");
        event_loop.set_control_flow(ControlFlow::Wait);
        let mut app = QPaintApp::new();
        event_loop.run_app(&mut app).expect("Event loop failed");
    }
}
