use std::time::Duration;

use engine_core::{
    event::{CommandQueue, EventQueue},
    time::{FrameTime, WorldTime},
};
use engine_runtime::FixedTickDriver;

#[derive(Debug, PartialEq, Eq)]
struct CellLoaded(u32);

#[derive(Debug, PartialEq, Eq)]
struct LoadCell(u32);

#[test]
fn fixed_tick_count_is_independent_of_frame_partitioning() {
    let step = Duration::from_millis(10);
    let mut jittered = FixedTickDriver::new(step).expect("non-zero step");
    let mut even = FixedTickDriver::new(step).expect("non-zero step");

    let jittered_ticks: usize = [4, 11, 5]
        .into_iter()
        .map(|millis| jittered.advance(Duration::from_millis(millis)))
        .sum();
    let even_ticks: usize = [10, 10]
        .into_iter()
        .map(|millis| even.advance(Duration::from_millis(millis)))
        .sum();

    assert_eq!(jittered_ticks, 2);
    assert_eq!(jittered.time().tick(), 2);
    assert_eq!(jittered.time().elapsed(), Duration::from_millis(20));
    assert_eq!(jittered_ticks, even_ticks);
    assert_eq!(jittered.remainder(), Duration::ZERO);
}

#[test]
fn real_and_world_time_advance_deterministically() {
    let mut frame_time = FrameTime::default();
    frame_time.advance(Duration::from_millis(16));
    frame_time.advance(Duration::from_millis(24));
    assert_eq!(frame_time.delta(), Duration::from_millis(24));
    assert_eq!(frame_time.elapsed(), Duration::from_millis(40));

    let mut world_time = WorldTime::default();
    world_time
        .advance(Duration::from_secs(2), 30.0)
        .expect("valid acceleration");
    assert_eq!(world_time.elapsed_seconds(), 60.0);
}

#[test]
fn typed_events_and_commands_keep_fifo_order_and_distinct_meanings() {
    let mut events = EventQueue::<CellLoaded>::new();
    events.publish(CellLoaded(10));
    events.publish(CellLoaded(11));
    assert_eq!(events.receive(), Some(CellLoaded(10)));
    assert_eq!(events.receive(), Some(CellLoaded(11)));
    assert!(events.is_empty());

    let mut commands = CommandQueue::<LoadCell>::new();
    commands.submit(LoadCell(22));
    assert_eq!(commands.take(), Some(LoadCell(22)));
    assert!(commands.is_empty());
}

#[test]
fn fixed_tick_driver_rejects_zero_step() {
    assert!(FixedTickDriver::new(Duration::ZERO).is_err());
}
