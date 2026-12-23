use engine_conformance::{
    AudioProbe, ConformanceReport, Extent2D, MeshFixture, ProbeResult, ProviderProbe,
    RenderMeshHandle, RenderObservation, RenderScene, RendererProbe, SoundFixture, Tolerance,
    VoiceHandle, VoiceSettings, VoiceState, run_audio_suite, run_physics_suite, run_platform_suite,
    run_renderer_suite,
};
use engine_core::{AssetId, ProviderCapability, ProviderDescriptor};
use mock_providers::{MockAudio, MockPhysics, MockPlatform, MockRenderer};
use std::{cell::Cell, fs, path::Path, rc::Rc};

fn record_report(name: &str, report: &ConformanceReport) {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/conformance-reports");
    fs::create_dir_all(&directory).unwrap();
    let file = fs::File::create(directory.join(format!("{name}.json"))).unwrap();
    serde_json::to_writer_pretty(file, report).unwrap();
}

#[test]
fn mock_renderer_passes() {
    let report = run_renderer_suite(MockRenderer::default);
    record_report("mock_renderer", &report);
    report.assert_passed();
    assert!(report.fully_exercised(), "{report}");
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["cases"][0]["descriptor"]["id"], "mock_renderer");
    assert!(
        json["cases"][0]["descriptor"]["capabilities"]["portable"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "mesh_rendering")
    );
}

#[test]
fn mock_physics_passes() {
    let report = run_physics_suite(MockPhysics::default);
    record_report("mock_physics", &report);
    report.assert_passed();
    assert!(report.fully_exercised(), "{report}");
}

#[test]
fn mock_audio_passes() {
    let report = run_audio_suite(MockAudio::default);
    record_report("mock_audio", &report);
    report.assert_passed();
    assert!(report.fully_exercised(), "{report}");
}

#[test]
fn mock_platform_passes() {
    let report = run_platform_suite(MockPlatform::default);
    record_report("mock_platform", &report);
    report.assert_passed();
    assert!(report.fully_exercised(), "{report}");
}

struct BrokenRenderer(MockRenderer, Rc<Cell<usize>>);

impl ProviderProbe for BrokenRenderer {
    fn descriptor(&self) -> ProviderDescriptor {
        self.0.descriptor()
    }
    fn shutdown(&mut self) {
        self.1.set(self.1.get() + 1);
        self.0.shutdown();
    }
}

impl RendererProbe for BrokenRenderer {
    fn initialize(&mut self, size: Extent2D) -> ProbeResult<()> {
        self.0.initialize(size)
    }
    fn resize(&mut self, size: Extent2D) -> ProbeResult<()> {
        self.0.resize(size)
    }
    fn upload_mesh(&mut self, mesh: &MeshFixture) -> ProbeResult<RenderMeshHandle> {
        self.0.upload_mesh(mesh)
    }
    fn destroy_mesh(&mut self, mesh: RenderMeshHandle) -> ProbeResult<()> {
        self.0.destroy_mesh(mesh)
    }
    fn render(&mut self, scene: &RenderScene) -> ProbeResult<RenderObservation> {
        let mut observation = self.0.render(scene)?;
        observation.triangles = 0;
        Ok(observation)
    }
}

#[test]
fn broken_provider_reports_the_failed_step_and_values() {
    let shutdowns = Rc::new(Cell::new(0));
    let report =
        run_renderer_suite(|| BrokenRenderer(MockRenderer::default(), Rc::clone(&shutdowns)));
    record_report("broken_renderer", &report);
    assert!(!report.passed());
    let failure = report.cases[0].failure.as_ref().unwrap();
    assert_eq!(failure.step, "render.triangles");
    assert_eq!(failure.expected, "4");
    assert_eq!(failure.actual, "0");
    assert!(
        report
            .to_string()
            .contains("render.triangles. Expected 4, got 0")
    );
    assert_eq!(shutdowns.get(), 3);
}

struct NonSpatialAudio(MockAudio);

impl ProviderProbe for NonSpatialAudio {
    fn descriptor(&self) -> ProviderDescriptor {
        let mut descriptor = self.0.descriptor();
        descriptor
            .capabilities
            .portable
            .remove(&ProviderCapability::SpatialPlayback);
        descriptor
    }
    fn shutdown(&mut self) {
        self.0.shutdown();
    }
}

impl AudioProbe for NonSpatialAudio {
    fn initialize(&mut self) -> ProbeResult<()> {
        self.0.initialize()
    }
    fn load_sound(&mut self, sound: &SoundFixture) -> ProbeResult<()> {
        self.0.load_sound(sound)
    }
    fn unload_sound(&mut self, asset: AssetId) -> ProbeResult<()> {
        self.0.unload_sound(asset)
    }
    fn play(&mut self, asset: AssetId, settings: VoiceSettings) -> ProbeResult<VoiceHandle> {
        self.0.play(asset, settings)
    }
    fn set_voice(&mut self, voice: VoiceHandle, settings: VoiceSettings) -> ProbeResult<()> {
        self.0.set_voice(voice, settings)
    }
    fn set_paused(&mut self, voice: VoiceHandle, paused: bool) -> ProbeResult<()> {
        self.0.set_paused(voice, paused)
    }
    fn voice_state(&self, voice: VoiceHandle) -> ProbeResult<VoiceState> {
        self.0.voice_state(voice)
    }
    fn stop(&mut self, voice: VoiceHandle) -> ProbeResult<()> {
        self.0.stop(voice)
    }
}

#[test]
fn optional_capabilities_are_reported_as_skipped() {
    let report = run_audio_suite(|| NonSpatialAudio(MockAudio::default()));
    report.assert_passed();
    assert!(!report.fully_exercised());
    let spatial = report
        .cases
        .iter()
        .find(|case| case.name == "audio.spatial")
        .unwrap();
    assert!(
        spatial
            .skipped
            .as_ref()
            .unwrap()
            .contains("spatial_playback")
    );
}

#[test]
fn tolerance_rejects_nonfinite_values_and_handles_small_differences() {
    let tolerance = Tolerance {
        absolute: 1e-5,
        relative: 1e-5,
    };
    assert!(tolerance.matches(0.0, 0.000_001));
    assert!(tolerance.matches(1000.0, 1000.001));
    assert!(!tolerance.matches(0.0, 0.1));
    assert!(!tolerance.matches(f32::NAN, 0.0));
    assert!(!tolerance.matches(f32::INFINITY, f32::INFINITY));
}
