pub mod blit;
pub mod canvas;

use canvas::Canvas;
use blit::BlitPipeline;

pub struct GpuContext {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl GpuContext {
    pub async fn new() -> Self {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await
            .expect("Failed to find an appropriate adapter");

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .expect("Failed to create device");

        Self { device, queue }
    }
}

pub struct Renderer {
    pub gpu: GpuContext,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub surface_format: wgpu::TextureFormat,
    pub canvas: Canvas,
    pub blit: BlitPipeline,
    pub blit_bind_group: wgpu::BindGroup,
    #[allow(dead_code)]
    pub canvas_sampler: wgpu::Sampler,
}

impl Renderer {
    pub async fn new(window: std::sync::Arc<winit::window::Window>) -> Self {
        let gpu = GpuContext::new().await;
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(window).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("Failed to find an appropriate adapter");

        let size = surface
            .get_default_config(&adapter, 1280, 720)
            .expect("Surface not supported by adapter");

        let surface_format = size.format;
        let mut surface_config = size;
        surface_config.present_mode = wgpu::PresentMode::AutoVsync;
        surface_config.alpha_mode = wgpu::CompositeAlphaMode::Auto;
        surface.configure(&gpu.device, &surface_config);

        let canvas = Canvas::new(&gpu.device, 2048, 2048);
        canvas.clear(&gpu.queue, [26, 26, 29, 255]); // deep charcoal

        let blit = BlitPipeline::new(&gpu.device);

        let canvas_sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("canvas_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });

        let blit_bind_group = blit.create_bind_group(&gpu.device, &canvas.view, &canvas_sampler);

        Self {
            gpu,
            surface,
            surface_config,
            surface_format,
            canvas,
            blit,
            blit_bind_group,
            canvas_sampler,
        }
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.gpu.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.gpu.queue
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface.configure(&self.gpu.device, &self.surface_config);
    }

    #[allow(dead_code)]
    pub fn recreate_blit_bind_group(&mut self) {
        self.blit_bind_group = self
            .blit
            .create_bind_group(&self.gpu.device, &self.canvas.view, &self.canvas_sampler);
    }
}
