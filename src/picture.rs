//! Draws moments of the journey without a window and saves it, to look at a change:
//! `cargo test --release -- --ignored`. The pictures are target/picture-*.png.

use crate::gpu::Gpu;
use crate::options::Options;
use crate::scene::Scene;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
fn picture(gpu: &Gpu, options: &Options, seconds: f32) -> Vec<u8> {
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut scene = Scene::new(gpu, options, format, 7);
    let size = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    // Run the computer up to the moment wanted, a frame at a time.
    let frames = (seconds * 60.0) as u32;
    for frame in 1..=frames.max(1) {
        scene.draw(gpu, &view, (WIDTH, HEIGHT), frame as f32 / 60.0, 1.0);
    }

    let row = (WIDTH * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * HEIGHT),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        size,
    );
    gpu.queue.submit([encoder.finish()]);
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let data = buffer.slice(..).get_mapped_range().expect("readback");
    data.chunks(row as usize)
        .flat_map(|line| &line[..(WIDTH * 4) as usize])
        .copied()
        .collect()
}

#[test]
#[ignore = "needs a graphics card, and is for looking at"]
fn the_panel_draws() {
    let gpu = Gpu::new().unwrap();
    // The default, and two other looks, at different moments.
    let looks = [
        ("mainframe", "Neon Orange", "Dim", 31.0),
        ("night-watch", "Red", "Night Watch", 9.5),
        ("bright-room", "Amber", "Bright", 2.0),
    ];
    for (name, lamps, room, seconds) in looks {
        let options = Options {
            lamps: lamps.to_string(),
            room: room.to_string(),
            ..Options::default()
        };
        let started = std::time::Instant::now();
        let pixels = picture(&gpu, &options, seconds);
        let took = started.elapsed();
        gpu.check().unwrap();
        let lit = pixels
            .chunks(4)
            .filter(|p| p[..3].iter().any(|&c| c > 30))
            .count();
        assert!(lit > (WIDTH * HEIGHT / 50) as usize, "{name} lit {lit}");
        println!("{name}: {took:?}");

        let path = format!("{}/target/picture-{name}.png", env!("CARGO_MANIFEST_DIR"));
        let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let mut png = png::Encoder::new(file, WIDTH, HEIGHT);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
    }
}
