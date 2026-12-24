use engine_world::{
    CellCoord, CellDimensions, CellRegistry, CellSourceMetadata, CellStreamState, CellStreamer,
    WorldId,
};

fn fixture() -> (CellRegistry, [CellCoord; 3]) {
    let mut registry = CellRegistry::new(
        WorldId::new("world.streaming_test").unwrap(),
        CellDimensions::new(16.0, 16.0).unwrap(),
    );
    let coords = [
        CellCoord { x: 0, z: 0 },
        CellCoord { x: 1, z: 0 },
        CellCoord { x: 4, z: 0 },
    ];
    for coord in coords {
        registry
            .register(
                coord,
                CellSourceMetadata {
                    references: vec![format!("cells/{}/{}.toml", coord.x, coord.z)],
                },
            )
            .unwrap();
    }
    (registry, coords)
}

#[test]
fn focus_requests_near_cells_once_and_releases_distant_loaded_cells() {
    let (registry, [near, adjacent, distant]) = fixture();
    let mut streamer = CellStreamer::default();

    assert_eq!(
        streamer
            .update_focus(
                &registry,
                engine_world::WorldPosition::new(1.0, 0.0, 1.0),
                1
            )
            .unwrap(),
        vec![near, adjacent]
    );
    assert!(
        streamer
            .update_focus(
                &registry,
                engine_world::WorldPosition::new(1.0, 0.0, 1.0),
                1
            )
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        streamer.status(near).unwrap().state,
        CellStreamState::Requested
    );

    streamer.begin_prepare(near).unwrap();
    streamer.mark_prepared(near).unwrap();
    streamer.mark_loaded(near).unwrap();
    streamer.begin_prepare(adjacent).unwrap();
    streamer.mark_prepared(adjacent).unwrap();
    streamer.mark_loaded(adjacent).unwrap();

    assert_eq!(
        streamer
            .update_focus(
                &registry,
                engine_world::WorldPosition::new(65.0, 0.0, 1.0),
                0
            )
            .unwrap(),
        vec![distant]
    );
    assert_eq!(
        streamer.pending_unloads().collect::<Vec<_>>(),
        vec![near, adjacent]
    );
    streamer.mark_unloaded(near).unwrap();
    streamer.mark_unloaded(adjacent).unwrap();
    assert_eq!(
        streamer.status(near).unwrap().state,
        CellStreamState::Unloaded
    );
    assert_eq!(
        registry.get(near).unwrap().id.coord,
        near,
        "streaming unload must preserve the registered cell identity"
    );
}

#[test]
fn failed_cells_keep_diagnostics_and_can_be_retried_without_duplicate_requests() {
    let (registry, [near, _, _]) = fixture();
    let mut streamer = CellStreamer::default();
    let focus = engine_world::WorldPosition::new(1.0, 0.0, 1.0);
    streamer.update_focus(&registry, focus, 0).unwrap();
    streamer.begin_prepare(near).unwrap();
    streamer
        .mark_failed(near, "missing source file: cells/0/0.toml")
        .unwrap();

    let failed = streamer.status(near).unwrap();
    assert_eq!(failed.state, CellStreamState::Failed);
    assert_eq!(
        failed.failure.as_deref(),
        Some("missing source file: cells/0/0.toml")
    );
    assert!(
        streamer
            .update_focus(&registry, focus, 0)
            .unwrap()
            .is_empty()
    );

    streamer.retry(near).unwrap();
    assert_eq!(
        streamer.update_focus(&registry, focus, 0).unwrap(),
        vec![near]
    );
    assert_eq!(streamer.status(near).unwrap().failure, None);
}

#[test]
fn lifecycle_rejects_invalid_transitions_with_cell_coordinates() {
    let (registry, [near, _, _]) = fixture();
    let mut streamer = CellStreamer::default();
    let error = streamer.begin_prepare(near).unwrap_err();
    assert!(error.to_string().contains("no streaming state"));

    streamer
        .update_focus(
            &registry,
            engine_world::WorldPosition::new(1.0, 0.0, 1.0),
            0,
        )
        .unwrap();
    let error = streamer.mark_loaded(near).unwrap_err();
    assert!(error.to_string().contains("(0, 0)"));
    assert!(error.to_string().contains("Requested"));
}
