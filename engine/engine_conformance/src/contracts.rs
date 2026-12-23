use engine_core::{
    AssetId, EntityId, Meters, ProviderDescriptor, ProviderError, Radians, RuntimeHandle, Seconds,
    Transform, Vec3,
};
use std::collections::BTreeSet;

pub type ProbeResult<T> = Result<T, ProviderError>;

/// Common operations required by every conformance probe.
pub trait ProviderProbe {
    fn descriptor(&self) -> ProviderDescriptor;
    fn shutdown(&mut self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent2D {
    pub width: u32,
    pub height: u32,
}

pub enum RenderMeshTag {}
pub type RenderMeshHandle = RuntimeHandle<RenderMeshTag>;

#[derive(Debug, Clone, PartialEq)]
pub struct MeshFixture {
    pub asset: AssetId,
    pub vertices: Vec<Vec3>,
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderItem {
    pub entity: EntityId,
    pub mesh: AssetId,
    pub transform: Transform,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderScene {
    pub camera: Transform,
    pub vertical_fov: Radians,
    pub items: Vec<RenderItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderObservation {
    pub visible_instances: u64,
    pub triangles: u64,
}

pub trait RendererProbe: ProviderProbe {
    fn initialize(&mut self, size: Extent2D) -> ProbeResult<()>;
    fn resize(&mut self, size: Extent2D) -> ProbeResult<()>;
    fn upload_mesh(&mut self, mesh: &MeshFixture) -> ProbeResult<RenderMeshHandle>;
    fn destroy_mesh(&mut self, mesh: RenderMeshHandle) -> ProbeResult<()>;
    fn render(&mut self, scene: &RenderScene) -> ProbeResult<RenderObservation>;
}

pub enum BodyTag {}
pub type BodyHandle = RuntimeHandle<BodyTag>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    Static,
    Dynamic,
    Kinematic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyState {
    pub transform: Transform,
    pub linear_velocity: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyFixture {
    pub entity: EntityId,
    pub kind: BodyKind,
    pub sphere_radius: Meters,
    pub state: BodyState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayQuery {
    pub origin: Vec3,
    /// Unit direction.
    pub direction: Vec3,
    pub max_distance: Meters,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    pub entity: EntityId,
    pub distance: Meters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyBinding {
    pub entity: EntityId,
    pub handle: BodyHandle,
}

pub trait PhysicsProbe: ProviderProbe {
    fn initialize(&mut self, gravity: Vec3) -> ProbeResult<()>;
    fn create_body(&mut self, body: BodyFixture) -> ProbeResult<BodyHandle>;
    fn update_body(&mut self, handle: BodyHandle, state: BodyState) -> ProbeResult<()>;
    fn body_state(&self, handle: BodyHandle) -> ProbeResult<BodyState>;
    fn destroy_body(&mut self, handle: BodyHandle) -> ProbeResult<()>;
    fn step(&mut self, dt: Seconds, substeps: u32) -> ProbeResult<()>;
    fn raycast(&self, query: RayQuery) -> ProbeResult<Option<RayHit>>;
    fn snapshot(&self) -> ProbeResult<Vec<BodyFixture>>;
    fn restore(&mut self, bodies: &[BodyFixture]) -> ProbeResult<Vec<BodyBinding>>;
}

pub enum VoiceTag {}
pub type VoiceHandle = RuntimeHandle<VoiceTag>;

#[derive(Debug, Clone, PartialEq)]
pub struct SoundFixture {
    pub asset: AssetId,
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceSettings {
    pub gain: f32,
    pub pitch: f32,
    pub position: Option<Vec3>,
    pub looping: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceState {
    pub asset: AssetId,
    pub settings: VoiceSettings,
    pub paused: bool,
}

pub trait AudioProbe: ProviderProbe {
    fn initialize(&mut self) -> ProbeResult<()>;
    fn load_sound(&mut self, sound: &SoundFixture) -> ProbeResult<()>;
    fn unload_sound(&mut self, asset: AssetId) -> ProbeResult<()>;
    fn play(&mut self, asset: AssetId, settings: VoiceSettings) -> ProbeResult<VoiceHandle>;
    fn set_voice(&mut self, voice: VoiceHandle, settings: VoiceSettings) -> ProbeResult<()>;
    fn set_paused(&mut self, voice: VoiceHandle, paused: bool) -> ProbeResult<()>;
    fn voice_state(&self, voice: VoiceHandle) -> ProbeResult<VoiceState>;
    fn stop(&mut self, voice: VoiceHandle) -> ProbeResult<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    W,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformEvent {
    KeyDown(Key),
    KeyUp(Key),
    Resized(Extent2D),
    CloseRequested,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlatformFrame {
    pub size: Extent2D,
    pub elapsed: Seconds,
    pub keys_down: BTreeSet<Key>,
    pub keys_pressed: BTreeSet<Key>,
    pub keys_released: BTreeSet<Key>,
    pub close_requested: bool,
}

pub trait PlatformProbe: ProviderProbe {
    fn open(&mut self, size: Extent2D) -> ProbeResult<()>;
    fn poll(&mut self) -> ProbeResult<PlatformFrame>;
    fn present(&mut self) -> ProbeResult<u64>;
    /// Test hook for injecting normalized input at the host boundary.
    fn queue_event(&mut self, event: PlatformEvent) -> ProbeResult<()>;
    /// Test hook for a deterministic clock.
    fn advance_clock(&mut self, elapsed: Seconds) -> ProbeResult<()>;
}
