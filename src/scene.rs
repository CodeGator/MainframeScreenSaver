//! The panel as one window draws it.

use crate::gpu::Gpu;
use crate::machine::Machine;
use crate::options::Options;
use crate::panel::{Panel, Shape, VIEW};
use bytemuck::{Pod, Zeroable};

/// The time between frames, in seconds.
pub const STEP: f32 = 1.0 / 60.0;
/// How long the picture takes to fade once its time is up.
const FADE_OUT: f32 = 20.0;
/// How far the panel wanders, in the photograph's pixels, so that nothing burns into the display.
const DRIFT: f32 = 4.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    res: [f32; 2],
    origin: [f32; 2],
    view: [f32; 2],
    scale: f32,
    room: f32,
    fade: f32,
    neon: u32,
    pad: [f32; 2],
}

/// 1 while the picture shows, falling to 0 once it has had `dark_after` seconds, so that nothing
/// burns into the display. None means that it never goes dark.
pub fn brightness(seconds: f32, dark_after: Option<f32>) -> f32 {
    dark_after.map_or(1.0, |end| ((end - seconds) / FADE_OUT).clamp(0.0, 1.0))
}

pub struct Scene {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    shapes: wgpu::Buffer,
    group: wgpu::BindGroup,
    panel: Panel,
    machine: Machine,
    /// The time the machine has been run up to.
    reached: f32,
    pace: f32,
    room: f32,
    neon: u32,
}

impl Scene {
    pub fn new(gpu: &Gpu, options: &Options, format: wgpu::TextureFormat, seed: u64) -> Self {
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::include_wgsl!("panel.wgsl"));
        const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Uint32, 5 => Uint32
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("panel"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Shape>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &ATTRIBUTES,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let panel = Panel::new();
        let machine = Machine::new(seed, &panel.lamps);
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("uniforms"),
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shapes = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shapes"),
            size: (panel.shapes.len() * size_of::<Shape>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        Self {
            pipeline,
            uniforms,
            shapes,
            group,
            panel,
            machine,
            reached: 0.0,
            pace: options.pace(),
            room: options.room_light(),
            neon: options.neon(),
        }
    }

    /// Runs the machine up to `time` and sets the panel to show it.
    fn run_to(&mut self, time: f32) {
        let seconds = ((time - self.reached) * self.pace).clamp(0.0, 1.0);
        self.reached = time;
        if seconds <= 0.0 {
            return;
        }
        let levels = self.machine.advance(&self.panel.lamps, seconds);
        for (lamp, &level) in levels.iter().enumerate() {
            self.panel.light(lamp, level);
        }
        for (i, &at) in self.panel.toggles.iter().enumerate() {
            self.panel.shapes[at].level = f32::from(self.machine.switches >> i & 1);
        }
        for (&at, knob) in self.panel.pointers.iter().zip(self.machine.knobs) {
            self.panel.shapes[at].level = (f32::from(knob) - 1.5) * 0.65;
        }
        for (&at, down) in self.panel.keys.iter().zip(self.machine.pressed()) {
            self.panel.shapes[at].level = f32::from(down);
        }
        // The meter carries on from a well used machine, in tenths of an hour.
        let tenths = 49_920 + (time / 360.0) as u32;
        for (i, at) in self.panel.meter.into_iter().enumerate() {
            let digit = tenths / 10u32.pow(4 - i as u32) % 10;
            self.panel
                .set_glyph(at, char::from_digit(digit, 10).unwrap_or('0'), 0);
        }
    }

    /// Draws the moment `time` seconds in, at a brightness from 0 to 1.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        (width, height): (u32, u32),
        time: f32,
        brightness: f32,
    ) {
        self.run_to(time);
        let [left, top, wide, tall] = VIEW;
        let (w, h) = (width as f32, height as f32);
        let scale = (w / (wide + 2.0 * DRIFT)).min(h / (tall + 2.0 * DRIFT));
        let drift = [(time / 71.0).sin() * DRIFT, (time / 53.0).sin() * DRIFT];
        let uniforms = Uniforms {
            res: [w, h],
            origin: [
                (w - wide * scale) / 2.0 + drift[0] * scale,
                (h - tall * scale) / 2.0 + drift[1] * scale,
            ],
            view: [left, top],
            scale,
            room: self.room,
            fade: brightness,
            neon: self.neon,
            pad: [0.0; 2],
        };
        gpu.queue
            .write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
        gpu.queue
            .write_buffer(&self.shapes, 0, bytemuck::cast_slice(&self.panel.shapes));
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.shapes.slice(..));
            // Once dark, the cleared black frame is all that is needed.
            if brightness > 0.0 {
                pass.draw(0..4, 0..self.panel.shapes.len() as u32);
            }
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_dark_only_when_asked() {
        assert_eq!(brightness(0.0, Some(900.0)), 1.0);
        assert_eq!(brightness(890.0, Some(900.0)), 0.5);
        assert_eq!(brightness(1000.0, Some(900.0)), 0.0);
        assert_eq!(brightness(1e6, None), 1.0);
    }
}
