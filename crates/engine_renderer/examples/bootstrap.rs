use engine_core::EngineResult;
use engine_renderer::{Camera3D, RenderPrimitive, Renderer, RendererConfig, Rgba8, Vec3};

fn main() -> EngineResult<()> {
    let config = RendererConfig::new("Open World Engine - Renderer Bootstrap", 1280, 720)?;
    let mut renderer = Renderer::new(config)?;
    let camera = Camera3D::perspective(
        Vec3::new(8.0, 7.0, 8.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::UP,
        45.0,
    )?;
    let scene = [
        RenderPrimitive::Grid {
            slices: 20,
            spacing: 1.0,
        },
        RenderPrimitive::Cube {
            center: Vec3::new(0.0, 1.0, 0.0),
            size: Vec3::new(2.0, 2.0, 2.0),
            color: Rgba8::RED,
        },
        RenderPrimitive::Cube {
            center: Vec3::new(2.5, 0.5, 0.0),
            size: Vec3::new(1.0, 1.0, 1.0),
            color: Rgba8::WHITE,
        },
    ];

    while !renderer.should_close() {
        renderer.render_frame(camera, Rgba8::new(190, 215, 235, 255), &scene)?;
    }

    Ok(())
}
