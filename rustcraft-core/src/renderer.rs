use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;
use crate::mesh::{MeshData, MeshVertex};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform { view_proj: [[f32;4];4] }

pub struct GpuRenderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    camera_layout: wgpu::BindGroupLayout,
    depth_format: wgpu::TextureFormat,
}

impl GpuRenderer {
    /// Creates a renderer compatible with an optional platform surface.
    /// Pass Some(surface) when connecting Android/window surface integration.
    pub async fn new(instance: &wgpu::Instance, compatible_surface: Option<&wgpu::Surface<'_>>) -> Result<Self,String> {
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface,
            force_fallback_adapter: false,
        }).await.ok_or("Nenhum adaptador GPU compatível encontrado")?;
        let (device,queue)=adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("RustCraft device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
        },None).await.map_err(|e|format!("Falha ao criar device: {e}"))?;

        let camera_layout=device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label:Some("camera layout"),
            entries:&[wgpu::BindGroupLayoutEntry {
                binding:0, visibility:wgpu::ShaderStages::VERTEX,
                ty:wgpu::BindingType::Buffer { ty:wgpu::BufferBindingType::Uniform, has_dynamic_offset:false, min_binding_size:None },
                count:None,
            }],
        });
        let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:Some("voxel shader"), source:wgpu::ShaderSource::Wgsl(include_str!("voxel.wgsl").into())
        });
        let layout=device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label:Some("voxel pipeline layout"), bind_group_layouts:&[&camera_layout], push_constant_ranges:&[]
        });
        let pipeline=device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label:Some("voxel pipeline"), layout:Some(&layout),
            vertex:wgpu::VertexState {
                module:&shader, entry_point:"vs_main",
                buffers:&[wgpu::VertexBufferLayout {
                    array_stride:std::mem::size_of::<MeshVertex>() as wgpu::BufferAddress,
                    step_mode:wgpu::VertexStepMode::Vertex,
                    attributes:&[
                        wgpu::VertexAttribute { format:wgpu::VertexFormat::Float32x3, offset:0, shader_location:0 },
                        wgpu::VertexAttribute { format:wgpu::VertexFormat::Float32x3, offset:12, shader_location:1 },
                    ],
                }],
            },
            fragment:Some(wgpu::FragmentState {
                module:&shader, entry_point:"fs_main",
                targets:&[Some(wgpu::ColorTargetState {
                    format:wgpu::TextureFormat::Bgra8UnormSrgb,
                    blend:Some(wgpu::BlendState::REPLACE), write_mask:wgpu::ColorWrites::ALL,
                })],
            }),
            primitive:wgpu::PrimitiveState { topology:wgpu::PrimitiveTopology::TriangleList, cull_mode:Some(wgpu::Face::Back), ..Default::default() },
            depth_stencil:Some(wgpu::DepthStencilState {
                format:wgpu::TextureFormat::Depth24Plus, depth_write_enabled:true,
                depth_compare:wgpu::CompareFunction::Less, stencil:Default::default(), bias:Default::default(),
            }),
            multisample:wgpu::MultisampleState::default(), multiview:None,
        });
        Ok(Self { device,queue,pipeline,camera_layout,depth_format:wgpu::TextureFormat::Depth24Plus })
    }

    /// Renderiza a geometria em uma TextureView fornecida pela camada de plataforma.
    pub fn render_to_view(&self, target:&wgpu::TextureView, mesh:&MeshData, view_proj:[[f32;4];4], size:(u32,u32)) {
        let camera=CameraUniform { view_proj };
        let camera_buffer=self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:Some("camera uniform"), contents:bytemuck::bytes_of(&camera), usage:wgpu::BufferUsages::UNIFORM
        });
        let camera_bind=self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:Some("camera bind group"), layout:&self.camera_layout,
            entries:&[wgpu::BindGroupEntry { binding:0, resource:camera_buffer.as_entire_binding() }]
        });
        let vertex_buffer=self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:Some("voxel vertices"), contents:bytemuck::cast_slice(&mesh.vertices), usage:wgpu::BufferUsages::VERTEX
        });
        let index_buffer=self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:Some("voxel indices"), contents:bytemuck::cast_slice(&mesh.indices), usage:wgpu::BufferUsages::INDEX
        });
        let depth=self.device.create_texture(&wgpu::TextureDescriptor {
            label:Some("depth texture"), size:wgpu::Extent3d { width:size.0.max(1),height:size.1.max(1),depth_or_array_layers:1 },
            mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,format:self.depth_format,
            usage:wgpu::TextureUsages::RENDER_ATTACHMENT,view_formats:&[]
        });
        let depth_view=depth.create_view(&Default::default());
        let mut encoder=self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label:Some("voxel encoder") });
        {
            let mut pass=encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label:Some("voxel pass"),
                color_attachments:&[Some(wgpu::RenderPassColorAttachment {
                    view:target,resolve_target:None,ops:wgpu::Operations {
                        load:wgpu::LoadOp::Clear(wgpu::Color { r:0.53,g:0.75,b:0.92,a:1.0 }),
                        store:wgpu::StoreOp::Store,
                    }
                })],
                depth_stencil_attachment:Some(wgpu::RenderPassDepthStencilAttachment {
                    view:&depth_view,depth_ops:Some(wgpu::Operations { load:wgpu::LoadOp::Clear(1.0),store:wgpu::StoreOp::Store }),
                    stencil_ops:None,
                }), occlusion_query_set:None,timestamp_writes:None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0,&camera_bind,&[]);
            if !mesh.indices.is_empty() {
                pass.set_vertex_buffer(0,vertex_buffer.slice(..));
                pass.set_index_buffer(index_buffer.slice(..),wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..mesh.indices.len() as u32,0,0..1);
            }
        }
        self.queue.submit(Some(encoder.finish()));
    }
}
