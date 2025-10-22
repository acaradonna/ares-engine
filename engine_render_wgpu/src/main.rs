// Minimal wgpu triangle spike compatible with wgpu 0.20
fn main() {
    pollster::block_on(run());
}

async fn run() {
    // Window
    let event_loop = winit::event_loop::EventLoop::new().unwrap();
    let window = winit::window::WindowBuilder::new()
        .with_title("wgpu triangle")
        .build(&event_loop)
        .unwrap();

    // Instance + surface
    let instance = wgpu::Instance::default();
    let surface = unsafe { instance.create_surface(&window) }.unwrap();

    // Adapter + device
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        })
        .await
        .unwrap();
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default(), None)
        .await
        .unwrap();

    // Swapchain config
    let size = window.inner_size();
    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .unwrap_or(caps.formats[0]);
    let mut config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.width,
        height: size.height,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    surface.configure(&device, &config);

    // Pipeline (clear only for spike)
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("tri.wgsl"),
        source: wgpu::ShaderSource::Wgsl(
            "@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {\n    var p = array<vec2<f32>,3>(vec2<f32>(0.0,0.5), vec2<f32>(-0.5,-0.5), vec2<f32>(0.5,-0.5));\n    return vec4<f32>(p[vi], 0.0, 1.0);\n}\n\n@fragment fn fs_main() -> @location(0) vec4<f32> {\n    return vec4<f32>(1.0,0.2,0.3,1.0);\n}\n"
                .into(),
        ),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[],
        push_constant_ranges: &[],
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("tri"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
    });

    // Event loop
    event_loop
        .run(|event, elwt| {
            use winit::event::*;
            match event {
                Event::WindowEvent {
                    event: WindowEvent::Resized(s),
                    ..
                } => {
                    if s.width > 0 && s.height > 0 {
                        config.width = s.width;
                        config.height = s.height;
                        surface.configure(&device, &config);
                    }
                }
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => elwt.exit(),
                Event::AboutToWait => {
                    let frame = surface.get_current_texture().unwrap();
                    let view = frame.texture.create_view(&Default::default());
                    let mut encoder = device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                    {
                        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: None,
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color {
                                        r: 0.08,
                                        g: 0.1,
                                        b: 0.12,
                                        a: 1.0,
                                    }),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            occlusion_query_set: None,
                            timestamp_writes: None,
                        });
                        rpass.set_pipeline(&pipeline);
                        rpass.draw(0..3, 0..1);
                    }
                    queue.submit(Some(encoder.finish()));
                    frame.present();
                    window.request_redraw();
                }
                _ => {}
            }
        })
        .unwrap();
}
