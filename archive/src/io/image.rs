use image::{ImageBuffer, Rgba};
use std::path::Path;

pub fn save_canvas_png(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
    path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let bytes_per_row = width * 4;
    let padded_bytes_per_row = ((bytes_per_row + 255) / 256) * 256;
    let buffer_size = padded_bytes_per_row * height;

    let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("png_export_staging"),
        size: buffer_size as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("png_export_encoder"),
    });

    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &staging_buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );

    queue.submit(std::iter::once(encoder.finish()));

    let buffer_slice = staging_buffer.slice(..);
    buffer_slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::Maintain::Wait);

    let data = buffer_slice.get_mapped_range();
    let mut raw: Vec<u8> = Vec::with_capacity((bytes_per_row * height) as usize);
    for row in 0..height {
        let start = (row * padded_bytes_per_row) as usize;
        let end = start + bytes_per_row as usize;
        raw.extend_from_slice(&data[start..end]);
    }
    drop(data);
    staging_buffer.unmap();

    // wgpu reads BGRA on some platforms, but we created the texture as Rgba8Unorm
    // Image crate expects RGBA. Let's just write it directly; on most modern
    // systems (Metal/Vulkan) the copy is in the texture's declared format.
    // If colors look swapped, we'd need platform-specific handling.
    let img = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(width, height, raw)
        .ok_or("Failed to create image buffer")?;
    img.save(path)?;
    Ok(())
}
