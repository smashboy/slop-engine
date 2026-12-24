use engine_core::EngineResult;
use engine_renderer::{
    CameraController, MaterialDescription, MeshDescription, MeshGeometry, RenderPrimitive,
    RenderTransform, Renderer, RendererConfig, Rgba8, StaticMesh, Vec3,
};
use engine_world::{CellCoord, CellDimensions, CellRegistry, CellSourceMetadata, WorldId};

fn main() -> EngineResult<()> {
    let config = RendererConfig::new("Open World Engine - Blockout Scene", 1280, 720)?;
    let mut renderer = Renderer::new(config)?;
    let mut camera = CameraController::new(Vec3::new(0.0, 0.0, 0.0));

    let ground = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::GroundPlane {
                size_x: 40.0,
                size_z: 40.0,
            },
        },
        transform: RenderTransform {
            translation: Vec3::new(0.0, -0.08, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription {
            color: Rgba8::new(105, 120, 98, 255),
        },
    };
    let house = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::Box {
                size: Vec3::new(5.0, 4.0, 6.0),
            },
        },
        transform: RenderTransform {
            translation: Vec3::new(0.0, 2.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription::NEUTRAL,
    };
    let tower = StaticMesh {
        mesh: MeshDescription {
            geometry: MeshGeometry::Box {
                size: Vec3::new(3.0, 7.0, 3.0),
            },
        },
        transform: RenderTransform {
            translation: Vec3::new(7.0, 3.5, -2.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        },
        material: MaterialDescription {
            color: Rgba8::new(180, 175, 160, 255),
        },
    };
    let meshes = [ground, house, tower];
    let mut world_cells = CellRegistry::new(
        WorldId::new("world.blockout")?,
        CellDimensions::new(16.0, 16.0)?,
    );
    world_cells.register(
        CellCoord { x: 0, z: 0 },
        CellSourceMetadata {
            references: vec!["source/blockout-center.toml".to_owned()],
        },
    )?;
    world_cells.register(
        CellCoord { x: 1, z: 0 },
        CellSourceMetadata {
            references: vec!["source/blockout-east.toml".to_owned()],
        },
    )?;

    let mut debug = vec![
        RenderPrimitive::Grid {
            slices: 40,
            spacing: 1.0,
        },
        RenderPrimitive::Axes {
            origin: Vec3::ZERO,
            length: 4.0,
        },
        RenderPrimitive::Bounds {
            center: Vec3::new(0.0, 2.0, 0.0),
            size: Vec3::new(5.0, 4.0, 6.0),
            color: Rgba8::RED,
        },
    ];
    for cell in world_cells.iter() {
        let (center, size) = world_cells.bounds(cell.id.coord)?.debug_box(0.0, 8.0)?;
        debug.push(RenderPrimitive::Bounds {
            center: Vec3::from_world_position(center)?,
            size: Vec3::from_world_position(size)?,
            color: Rgba8::new(70, 190, 110, 255),
        });
    }

    while !renderer.should_close() {
        camera.update(renderer.camera_input())?;
        renderer.render_scene(
            camera.camera()?,
            Rgba8::new(190, 215, 235, 255),
            &meshes,
            &debug,
        )?;
    }

    Ok(())
}
