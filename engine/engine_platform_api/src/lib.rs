//! Engine-owned platform contracts and a deterministic headless host.
//!
//! Window and presentation resources stay with their provider. A renderer may
//! own the native event loop, or use a separate host that owns the window.

use engine_core::{
    CONTRACT_VERSION, ContractVersionRange, ProviderCapabilities, ProviderCapability,
    ProviderCategory, ProviderDescriptor, ProviderError, ProviderErrorKind, Vec2, Version,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

/// Which provider controls the native window and event loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowOwnership {
    Headless,
    HostOwned,
    RendererOwned,
}

/// Who owns the presentation surface when rendering is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceOwnership {
    None,
    HostOwned,
    RendererOwned,
}

/// Platform-specific metadata alongside the common registry descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformDescriptor {
    pub provider: ProviderDescriptor,
    pub window_ownership: WindowOwnership,
    pub surface_ownership: SurfaceOwnership,
}

/// Physical window dimensions in pixels. Zero dimensions indicate a suspended
/// or minimized surface after a resize.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Extent2D {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowConfig {
    pub title: String,
    pub size: Extent2D,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Engine".into(),
            size: Extent2D {
                width: 1280,
                height: 720,
            },
        }
    }
}

impl WindowConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.size.width == 0 || self.size.height == 0 {
            return Err("initial window dimensions must be nonzero");
        }
        Ok(())
    }
}

/// Physical key positions, independent of the active keyboard layout.
/// Text entry is delivered separately as Unicode text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Key {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Escape,
    Enter,
    Space,
    Tab,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    AltLeft,
    AltRight,
    SuperLeft,
    SuperRight,
    CapsLock,
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Backslash,
    Semicolon,
    Quote,
    Backquote,
    Comma,
    Period,
    Slash,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonState {
    Pressed,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
    Back,
    Forward,
    Other(u16),
}

/// Runtime-local identifier. Providers may reuse an ID after disconnection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GamepadId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamepadButton {
    South,
    East,
    West,
    North,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    Select,
    Start,
    LeftStick,
    RightStick,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamepadAxis {
    LeftX,
    LeftY,
    RightX,
    RightY,
    LeftTrigger,
    RightTrigger,
}

/// Pointer positions use physical pixels. Wheel deltas retain their reported
/// units, with positive values moving content right/down. Gamepad sticks use
/// [-1, 1] with positive Y down; triggers use [0, 1].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlatformEvent {
    Key {
        key: Key,
        state: ButtonState,
        repeat: bool,
    },
    Text(String),
    PointerMoved(Vec2),
    PointerButton {
        button: PointerButton,
        state: ButtonState,
    },
    WheelLines(Vec2),
    WheelPixels(Vec2),
    GamepadConnected(GamepadId),
    GamepadDisconnected(GamepadId),
    GamepadButton {
        id: GamepadId,
        button: GamepadButton,
        state: ButtonState,
    },
    GamepadAxis {
        id: GamepadId,
        axis: GamepadAxis,
        value: f32,
    },
    Resized(Extent2D),
    Focused(bool),
    CloseRequested,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GamepadState {
    pub buttons: BTreeSet<GamepadButton>,
    pub axes: BTreeMap<GamepadAxis, f32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InputState {
    pub keys_down: BTreeSet<Key>,
    pub pointer_buttons_down: BTreeSet<PointerButton>,
    pub pointer_position: Option<Vec2>,
    pub gamepads: BTreeMap<GamepadId, GamepadState>,
}

/// One event-pump interval. Events are ordered and drained once. A close
/// request remains latched until the host is shut down.
#[derive(Debug, Clone, PartialEq)]
pub struct PlatformFrame {
    pub elapsed: Duration,
    pub uptime: Duration,
    pub events: Vec<PlatformEvent>,
    pub input: InputState,
    pub size: Option<Extent2D>,
    pub focused: bool,
    pub close_requested: bool,
}

/// The host owns event pumping. Rendering and presentation remain with the
/// selected renderer. Native resources never appear in this interface.
pub trait PlatformBackend {
    fn descriptor(&self) -> ProviderDescriptor;
    fn window_ownership(&self) -> WindowOwnership;
    fn surface_ownership(&self) -> SurfaceOwnership;
    fn platform_descriptor(&self) -> PlatformDescriptor {
        PlatformDescriptor {
            provider: self.descriptor(),
            window_ownership: self.window_ownership(),
            surface_ownership: self.surface_ownership(),
        }
    }
    fn initialize(&mut self, config: &WindowConfig) -> Result<(), ProviderError>;
    fn poll_events(&mut self) -> Result<PlatformFrame, ProviderError>;
    fn request_close(&mut self) -> Result<(), ProviderError>;
    fn shutdown(&mut self);
}

/// Shared event normalization and state tracking for platform adapters.
#[derive(Debug, Default)]
pub struct EventBuffer {
    events: Vec<PlatformEvent>,
    input: InputState,
    size: Option<Extent2D>,
    focused: bool,
    close_requested: bool,
    uptime: Duration,
}

impl EventBuffer {
    pub fn new(size: Option<Extent2D>) -> Self {
        Self {
            size,
            ..Self::default()
        }
    }

    /// Reject invalid input before changing the state or event queue.
    pub fn push(&mut self, event: PlatformEvent) -> Result<(), &'static str> {
        let finite = |value: Vec2| value.x.is_finite() && value.y.is_finite();
        match &event {
            PlatformEvent::PointerMoved(value)
            | PlatformEvent::WheelLines(value)
            | PlatformEvent::WheelPixels(value)
                if !finite(*value) =>
            {
                return Err("pointer values must be finite");
            }
            PlatformEvent::GamepadAxis { id, axis, value } => {
                if !self.input.gamepads.contains_key(id) {
                    return Err("gamepad is not connected");
                }
                let min = if matches!(axis, GamepadAxis::LeftTrigger | GamepadAxis::RightTrigger) {
                    0.0
                } else {
                    -1.0
                };
                if !value.is_finite() || !(min..=1.0).contains(value) {
                    return Err("gamepad axis is outside its normalized range");
                }
            }
            PlatformEvent::GamepadButton { id, .. } | PlatformEvent::GamepadDisconnected(id)
                if !self.input.gamepads.contains_key(id) =>
            {
                return Err("gamepad is not connected");
            }
            PlatformEvent::GamepadConnected(id) if self.input.gamepads.contains_key(id) => {
                return Err("gamepad is already connected");
            }
            _ => {}
        }
        match &event {
            PlatformEvent::Key { key, state, .. } => match state {
                ButtonState::Pressed => {
                    self.input.keys_down.insert(*key);
                }
                ButtonState::Released => {
                    self.input.keys_down.remove(key);
                }
            },
            PlatformEvent::PointerMoved(position) => self.input.pointer_position = Some(*position),
            PlatformEvent::PointerButton { button, state } => match state {
                ButtonState::Pressed => {
                    self.input.pointer_buttons_down.insert(*button);
                }
                ButtonState::Released => {
                    self.input.pointer_buttons_down.remove(button);
                }
            },
            PlatformEvent::GamepadConnected(id) => {
                self.input.gamepads.insert(*id, GamepadState::default());
            }
            PlatformEvent::GamepadDisconnected(id) => {
                self.input.gamepads.remove(id);
            }
            PlatformEvent::GamepadButton { id, button, state } => {
                let gamepad = self.input.gamepads.get_mut(id).expect("validated gamepad");
                match state {
                    ButtonState::Pressed => {
                        gamepad.buttons.insert(*button);
                    }
                    ButtonState::Released => {
                        gamepad.buttons.remove(button);
                    }
                }
            }
            PlatformEvent::GamepadAxis { id, axis, value } => {
                self.input
                    .gamepads
                    .get_mut(id)
                    .expect("validated gamepad")
                    .axes
                    .insert(*axis, *value);
            }
            PlatformEvent::Resized(size) => self.size = Some(*size),
            PlatformEvent::Focused(focused) => {
                self.focused = *focused;
                if !focused {
                    // Release window-bound input in stable order on focus loss.
                    for key in std::mem::take(&mut self.input.keys_down) {
                        self.events.push(PlatformEvent::Key {
                            key,
                            state: ButtonState::Released,
                            repeat: false,
                        });
                    }
                    for button in std::mem::take(&mut self.input.pointer_buttons_down) {
                        self.events.push(PlatformEvent::PointerButton {
                            button,
                            state: ButtonState::Released,
                        });
                    }
                }
            }
            PlatformEvent::CloseRequested => self.close_requested = true,
            _ => {}
        }
        self.events.push(event);
        Ok(())
    }

    /// Drain events and advance the clock by the supplied interval.
    pub fn frame(&mut self, elapsed: Duration) -> Result<PlatformFrame, &'static str> {
        let uptime = self
            .uptime
            .checked_add(elapsed)
            .ok_or("platform clock overflow")?;
        self.uptime = uptime;
        Ok(PlatformFrame {
            elapsed,
            uptime,
            events: std::mem::take(&mut self.events),
            input: self.input.clone(),
            size: self.size,
            focused: self.focused,
            close_requested: self.close_requested,
        })
    }
}

/// Build a descriptor for a platform provider using the current contract.
pub fn platform_provider_descriptor(
    id: &str,
    capabilities: &[ProviderCapability],
    notes: &[&str],
) -> ProviderDescriptor {
    ProviderDescriptor {
        id: id.parse().expect("valid platform provider ID"),
        version: Version::new(0, 1, 0),
        contract_versions: ContractVersionRange::new(CONTRACT_VERSION, Version::new(0, 2, 0))
            .expect("valid platform contract range"),
        category: ProviderCategory::Platform,
        required_host_services: BTreeSet::new(),
        capabilities: ProviderCapabilities {
            portable: capabilities.iter().copied().collect(),
            ..Default::default()
        },
        portability_notes: notes.iter().map(|note| (*note).into()).collect(),
        unsupported_features: BTreeSet::new(),
        diagnostic_counters: BTreeSet::new(),
    }
}

pub fn platform_error(
    id: &str,
    kind: ProviderErrorKind,
    message: impl Into<String>,
) -> ProviderError {
    ProviderError {
        provider: Some(id.parse().expect("valid platform provider ID")),
        kind,
        message: message.into(),
    }
}

/// A windowless host with a manually advanced clock and injectable events.
#[derive(Debug, Default)]
pub struct HeadlessPlatform {
    buffer: Option<EventBuffer>,
    pending_elapsed: Duration,
}

impl HeadlessPlatform {
    pub fn queue_event(&mut self, event: PlatformEvent) -> Result<(), ProviderError> {
        let buffer = self.buffer.as_mut().ok_or_else(|| {
            platform_error(
                "headless",
                ProviderErrorKind::Runtime,
                "platform is not initialized",
            )
        })?;
        buffer
            .push(event)
            .map_err(|message| platform_error("headless", ProviderErrorKind::InvalidInput, message))
    }

    pub fn advance_clock(&mut self, elapsed: Duration) -> Result<(), ProviderError> {
        if self.buffer.is_none() {
            return Err(self.inactive());
        }
        self.pending_elapsed = self.pending_elapsed.checked_add(elapsed).ok_or_else(|| {
            platform_error(
                "headless",
                ProviderErrorKind::InvalidInput,
                "platform clock overflow",
            )
        })?;
        Ok(())
    }

    fn inactive(&self) -> ProviderError {
        platform_error(
            "headless",
            ProviderErrorKind::Runtime,
            "platform is not initialized",
        )
    }
}

impl PlatformBackend for HeadlessPlatform {
    fn descriptor(&self) -> ProviderDescriptor {
        platform_provider_descriptor(
            "headless",
            &[ProviderCapability::Headless, ProviderCapability::Gamepads],
            &["Windowless host with an injected clock and input."],
        )
    }

    fn window_ownership(&self) -> WindowOwnership {
        WindowOwnership::Headless
    }

    fn surface_ownership(&self) -> SurfaceOwnership {
        SurfaceOwnership::None
    }

    fn initialize(&mut self, config: &WindowConfig) -> Result<(), ProviderError> {
        if self.buffer.is_some() {
            return Err(platform_error(
                "headless",
                ProviderErrorKind::Runtime,
                "platform is already initialized",
            ));
        }
        config.validate().map_err(|message| {
            platform_error("headless", ProviderErrorKind::InvalidInput, message)
        })?;
        self.buffer = Some(EventBuffer::new(None));
        self.pending_elapsed = Duration::ZERO;
        Ok(())
    }

    fn poll_events(&mut self) -> Result<PlatformFrame, ProviderError> {
        let buffer = self.buffer.as_mut().ok_or_else(|| {
            platform_error(
                "headless",
                ProviderErrorKind::Runtime,
                "platform is not initialized",
            )
        })?;
        let frame = buffer
            .frame(self.pending_elapsed)
            .map_err(|message| platform_error("headless", ProviderErrorKind::Runtime, message))?;
        self.pending_elapsed = Duration::ZERO;
        Ok(frame)
    }

    fn request_close(&mut self) -> Result<(), ProviderError> {
        if self
            .buffer
            .as_ref()
            .is_some_and(|buffer| buffer.close_requested)
        {
            return Ok(());
        }
        self.queue_event(PlatformEvent::CloseRequested)
    }

    fn shutdown(&mut self) {
        self.buffer = None;
        self.pending_elapsed = Duration::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn initialized() -> HeadlessPlatform {
        let mut host = HeadlessPlatform::default();
        host.initialize(&WindowConfig::default()).unwrap();
        host
    }

    #[test]
    fn headless_lifecycle_and_clock_are_deterministic() {
        let mut host = HeadlessPlatform::default();
        assert_eq!(host.window_ownership(), WindowOwnership::Headless);
        assert!(host.poll_events().is_err());
        assert!(host.request_close().is_err());
        assert!(
            host.initialize(&WindowConfig {
                size: Extent2D {
                    width: 0,
                    height: 1
                },
                ..Default::default()
            })
            .is_err()
        );
        host.initialize(&WindowConfig::default()).unwrap();
        assert!(host.initialize(&WindowConfig::default()).is_err());
        host.advance_clock(Duration::from_millis(10)).unwrap();
        host.advance_clock(Duration::from_millis(15)).unwrap();
        let frame = host.poll_events().unwrap();
        assert_eq!(frame.elapsed, Duration::from_millis(25));
        assert_eq!(frame.uptime, Duration::from_millis(25));
        assert_eq!(frame.size, None);
        let next = host.poll_events().unwrap();
        assert_eq!(next.elapsed, Duration::ZERO);
        assert_eq!(next.uptime, frame.uptime);
        host.request_close().unwrap();
        assert!(host.poll_events().unwrap().close_requested);
        assert!(host.poll_events().unwrap().close_requested);
        host.shutdown();
        assert!(host.poll_events().is_err());
        host.initialize(&WindowConfig::default()).unwrap();
        assert!(!host.poll_events().unwrap().close_requested);
    }

    #[test]
    fn ordered_events_update_input_and_focus_releases_held_buttons() {
        let mut host = initialized();
        let events = vec![
            PlatformEvent::Focused(true),
            PlatformEvent::Key {
                key: Key::W,
                state: ButtonState::Pressed,
                repeat: false,
            },
            PlatformEvent::Key {
                key: Key::W,
                state: ButtonState::Pressed,
                repeat: true,
            },
            PlatformEvent::Text("w".into()),
            PlatformEvent::PointerMoved(Vec2::new(12.0, 34.0)),
            PlatformEvent::PointerButton {
                button: PointerButton::Primary,
                state: ButtonState::Pressed,
            },
        ];
        for event in &events {
            host.queue_event(event.clone()).unwrap();
        }
        let frame = host.poll_events().unwrap();
        assert_eq!(frame.events, events);
        assert!(frame.input.keys_down.contains(&Key::W));
        assert!(
            frame
                .input
                .pointer_buttons_down
                .contains(&PointerButton::Primary)
        );
        assert_eq!(frame.input.pointer_position, Some(Vec2::new(12.0, 34.0)));
        host.queue_event(PlatformEvent::Focused(false)).unwrap();
        let frame = host.poll_events().unwrap();
        assert_eq!(
            frame.events,
            vec![
                PlatformEvent::Key {
                    key: Key::W,
                    state: ButtonState::Released,
                    repeat: false
                },
                PlatformEvent::PointerButton {
                    button: PointerButton::Primary,
                    state: ButtonState::Released
                },
                PlatformEvent::Focused(false),
            ]
        );
        assert!(frame.input.keys_down.is_empty());
        assert!(frame.input.pointer_buttons_down.is_empty());
        assert!(!frame.focused);
        assert!(host.poll_events().unwrap().events.is_empty());
    }

    #[test]
    fn gamepad_ranges_and_connections_are_validated_atomically() {
        let mut host = initialized();
        let id = GamepadId(3);
        let axis = |value| PlatformEvent::GamepadAxis {
            id,
            axis: GamepadAxis::LeftX,
            value,
        };
        assert!(host.queue_event(axis(0.5)).is_err());
        host.queue_event(PlatformEvent::GamepadConnected(id))
            .unwrap();
        assert!(
            host.queue_event(PlatformEvent::GamepadConnected(id))
                .is_err()
        );
        assert!(host.queue_event(axis(f32::NAN)).is_err());
        assert!(host.queue_event(axis(1.1)).is_err());
        assert!(
            host.queue_event(PlatformEvent::GamepadAxis {
                id,
                axis: GamepadAxis::LeftTrigger,
                value: -0.1,
            })
            .is_err()
        );
        assert!(
            host.queue_event(PlatformEvent::PointerMoved(Vec2::new(f32::INFINITY, 0.0)))
                .is_err()
        );
        host.queue_event(axis(-0.5)).unwrap();
        host.queue_event(PlatformEvent::GamepadButton {
            id,
            button: GamepadButton::South,
            state: ButtonState::Pressed,
        })
        .unwrap();
        let frame = host.poll_events().unwrap();
        assert_eq!(frame.events.len(), 3);
        assert_eq!(frame.input.gamepads[&id].axes[&GamepadAxis::LeftX], -0.5);
        assert!(
            frame.input.gamepads[&id]
                .buttons
                .contains(&GamepadButton::South)
        );
        host.queue_event(PlatformEvent::GamepadDisconnected(id))
            .unwrap();
        assert!(host.poll_events().unwrap().input.gamepads.is_empty());
        assert!(
            host.queue_event(PlatformEvent::GamepadDisconnected(id))
                .is_err()
        );
    }

    #[test]
    fn resize_allows_a_suspended_surface() {
        let mut host = initialized();
        let size = Extent2D {
            width: 0,
            height: 0,
        };
        host.queue_event(PlatformEvent::Resized(size)).unwrap();
        assert_eq!(host.poll_events().unwrap().size, Some(size));
    }
}
