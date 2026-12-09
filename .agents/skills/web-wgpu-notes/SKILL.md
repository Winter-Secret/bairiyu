---
name: web-wgpu-notes
description: wgpu 30 API facts for a Web Only game that differ from older tutorials and from memory. Use before you write or change rendering code (instance, surface, device, pipelines, render passes, textures), or when wgpu code does not compile.
---

# wgpu 30 notes

These are checked against the compiler. Trust the compiler and the crate source over memory and over older tutorials. Summer keeps this game's crates in `.web/cargo`, so wgpu's source is in `.web/cargo/registry/src/*/wgpu-30.*`, not in `~/.cargo`.

## Setup

- `wgpu::InstanceDescriptor::new_without_display_handle()`. There is no `Default`.
- `wgpu::util::new_instance_with_webgpu_detection(descriptor).await` picks WebGPU, or WebGL 2 when the browser has no WebGPU. Keep it.
- `instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas))`.
- `instance.request_adapter(&options).await` and `adapter.request_device(&descriptor).await` return `Result`. `request_device` takes one argument.
- Keep `required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())`. Without it the WebGL 2 fallback fails.
- `surface.get_default_config(&adapter, width, height)` then `surface.configure(&device, &config)`.

## Each frame

- `surface.get_current_texture()` returns the enum `wgpu::CurrentSurfaceTexture`, not a `Result`. Use the frame from `Success(frame)` or `Suboptimal(frame)`. For every other value call `surface.configure` again and skip the frame.
- Present with `queue.present(frame)`. `frame.present()` does not exist.
- `RenderPassDescriptor` has `multiview_mask: None`. `RenderPassColorAttachment` has `depth_slice: None`.

## Pipelines and textures

- `RenderPipelineDescriptor` has `multiview_mask: None` and `cache: None`. Shader stages take `entry_point: Some("name")` and `compilation_options: Default::default()`.
- `layout: None` makes the layout from the shader; get a bind group layout with `pipeline.get_bind_group_layout(0)`.
- Vertex buffers are `buffers: &[Some(wgpu::VertexBufferLayout { .. })]` (each entry is an `Option`).
- `#[derive(bytemuck::Pod, bytemuck::Zeroable)]` needs `#[repr(C)]`; the starter's `bytemuck` has the `derive` feature.
- Write a texture with `queue.write_texture(wgpu::TexelCopyTextureInfo { .. }, &bytes, wgpu::TexelCopyBufferLayout { .. }, size)`.
- Uniform buffers need a size that is a multiple of 16 bytes. Send data with `bytemuck::cast_slice`.

## WebGL 2 fallback limits

No compute shaders, no storage buffers, and smaller texture limits. A game that must run without WebGPU stays inside `downlevel_webgl2_defaults`.
