use engine_conformance::run_world_suite;
use provider_world_hecs::HecsWorld;

fn main() {
    let report = run_world_suite(HecsWorld::default);
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    report.assert_passed();
}
