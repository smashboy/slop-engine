use std::{thread, time::Duration};

use engine_runtime::CellPreparationWorker;
use engine_world::{CellCoord, CellSourceMetadata, WorldCellId, WorldId};

#[test]
fn preparation_runs_off_thread_and_duplicate_ids_are_deduplicated() {
    let worker_thread = thread::current().id();
    let mut worker = CellPreparationWorker::spawn(move |id, source| {
        assert_ne!(thread::current().id(), worker_thread);
        Ok::<_, String>((id.coord.x, source.references.len()))
    })
    .unwrap();
    let id = WorldCellId::new(
        WorldId::new("world.worker_test").unwrap(),
        CellCoord { x: -2, z: 3 },
    );
    let source = CellSourceMetadata {
        references: vec!["cells/-2/3.toml".to_owned()],
    };

    assert!(worker.request(id.clone(), source.clone()).unwrap());
    assert!(!worker.request(id.clone(), source).unwrap());
    assert_eq!(worker.pending_count(), 1);

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let prepared = loop {
        if let Some(prepared) = worker.try_take_ready().unwrap() {
            break prepared;
        }
        assert!(std::time::Instant::now() < deadline, "worker timed out");
        thread::yield_now();
    };
    assert_eq!(prepared.id, id);
    assert_eq!(prepared.result.unwrap(), (-2, 1));
    assert_eq!(worker.pending_count(), 0);
}

#[test]
fn preparation_errors_return_with_the_stable_cell_id() {
    let mut worker =
        CellPreparationWorker::<()>::spawn(|_, _| Err("missing cell source".to_owned())).unwrap();
    let id = WorldCellId::new(
        WorldId::new("world.worker_test").unwrap(),
        CellCoord { x: 7, z: -4 },
    );
    worker
        .request(id.clone(), CellSourceMetadata::default())
        .unwrap();

    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let prepared = loop {
        if let Some(prepared) = worker.try_take_ready().unwrap() {
            break prepared;
        }
        assert!(std::time::Instant::now() < deadline, "worker timed out");
        thread::yield_now();
    };
    assert_eq!(prepared.id, id);
    assert_eq!(prepared.result.unwrap_err(), "missing cell source");
}
