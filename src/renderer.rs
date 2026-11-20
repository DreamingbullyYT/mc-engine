use std::sync::Arc;

use wgpu::{
    Backends, CurrentSurfaceTexture, Instance, InstanceDescriptor, PowerPreference,
    RequestAdapterOptions, Surface, SurfaceConfiguration,
};
use winit::window::Window;

const CUBE_SHADER: &str = r#"
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var positions = array<vec3<f32>, 36>(
        // Front
        vec3<f32>(-0.5,-0.5,0.25), vec3<f32>(0.5,-0.5,0.25), vec3<f32>(0.5,0.5,0.25),
        vec3<f32>(-0.5,-0.5,0.25), vec3<f32>(0.5,0.5,0.25), vec3<f32>(-0.5,0.5,0.25),
        // Back
        vec3<f32>(0.5,-0.5,0.75), vec3<f32>(-0.5,-0.5,0.75), vec3<f32>(-0.5,0.5,0.75),
        vec3<f32>(0.5,-0.5,0.75), vec3<f32>(-0.5,0.5,0.75), vec3<f32>(0.5,0.5,0.75),
        // Left
        vec3<f32>(-0.5,-0.5,0.25), vec3<f32>(-0.5,-0.5,0.75), vec3<f32>(-0.5,0.5,0.75),
        vec3<f32>(-0.5,-0.5,0.25), vec3<f32>(-0.5,0.5,0.75), vec3<f32>(-0.5,0.5,0.25),
        // Right
        vec3<f32>(0.5,-0.5,0.75), vec3<f32>(0.5,-0.5,0.25), vec3<f32>(0.5,0.5,0.25),
        vec3<f32>(0.5,-0.5,0.75), vec3<f32>(0.5,0.5,0.25), vec3<f32>(0.5,0.5,0.75),
        // Top
        vec3<f32>(-0.5,0.5,0.25), vec3<f32>(0.5,0.5,0.25), vec3<f32>(0.5,0.5,0.75),
        vec3<f32>(-0.5,0.5,0.25), vec3<f32>(0.5,0.5,0.75), vec3<f32>(-0.5,0.5,0.75),
        // Bottom
        vec3<f32>(-0.5,-0.5,0.75), vec3<f32>(0.5,-0.5,0.75), vec3<f32>(0.5,-0.5,0.25),
        vec3<f32>(-0.5,-0.5,0.75), vec3<f32>(0.5,-0.5,0.25), vec3<f32>(-0.5,-0.5,0.25)
    );
    var face_colors = array<vec3<f32>, 6>(
        vec3<f32>(0.35,0.75,0.95),
        vec3<f32>(0.25,0.55,0.75),
        vec3<f32>(0.25,0.65,0.45),
        vec3<f32>(0.85,0.35,0.25),
        vec3<f32>(0.9,0.8,0.35),
        vec3<f32>(0.5,0.4,0.3)
    );
    var output: VertexOutput;
    output.position = vec4<f32>(positions[index], 1.0);
    output.color = face_colors[index / 6u];
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
"#;

pub struct Renderer {
    surface: Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: SurfaceConfiguration,
    depth_view: wgpu::TextureView,
    cube_pipeline: wgpu::RenderPipeline,
}

impl Renderer {
    pub fn new(window: Arc<Window>) -> Result<Self, Box<dyn std::error::Error>> {
        pollster::block_on(Self::new_async(window))
    }

    async fn new_async(window: Arc<Window>) -> Result<Self, Box<dyn std::error::Error>> {
        let mut descriptor = InstanceDescriptor::new_without_display_handle();
        descriptor.backends = Backends::VULKAN;
        let instance = Instance::new(descriptor);

        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false,
            })
            .await?;

        let info = adapter.get_info();
        println!("renderer: Vulkan adapter={}", info.name);
        println!("renderer: device={:?}", info.device_type);
        println!("renderer: backend={:?}", info.backend);

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("mc-engine Vulkan device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                ..Default::default()
            })
            .await?;

        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        let config = surface
            .get_default_config(&adapter, width, height)
            .ok_or("Vulkan adapter cannot present to this window surface")?;
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mc-engine cube shader"),
            source: wgpu::ShaderSource::Wgsl(CUBE_SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mc-engine cube pipeline layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let cube_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mc-engine cube pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let depth_view = Self::create_depth_view(&device, width, height);
        println!("renderer: surface configured {width}x{height}");
        println!("renderer: depth buffer + cube pipeline ready");
        Ok(Self {
            surface,
            device,
            queue,
            config,
            depth_view,
            cube_pipeline,
        })
    }

    fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("mc-engine depth buffer"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.depth_view = Self::create_depth_view(&self.device, width, height);
    }

    pub fn render(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => {
                frame
            }
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => return Ok(()),
            CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Validation => {
                return Err("Vulkan surface lost or validation failed".into());
            }
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("mc-engine frame encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cube pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.08,
                            g: 0.12,
                            b: 0.18,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.cube_pipeline);
            pass.draw(0..36, 0..1);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }
}
