use engine_core::{ProviderCapability, ProviderDescriptor, ProviderError, ProviderErrorKind, Vec2};
use engine_platform_api::{
    ButtonState, EventBuffer, Extent2D, Key, PlatformBackend, PlatformEvent, PlatformFrame,
    PointerButton, SurfaceOwnership, WindowConfig, WindowOwnership, platform_error,
    platform_provider_descriptor,
};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    platform::pump_events::{EventLoopExtPumpEvents, PumpStatus},
    window::{Window, WindowId},
};

const ID: &str = "winit";

/// Desktop host. Winit requires its event loop on the main thread and allows
/// only one event loop per process. After shutdown, create a new process to
/// start another host.
#[derive(Default)]
pub struct WinitPlatform {
    app: App,
    event_loop: Option<EventLoop<()>>,
    last_poll: Option<Instant>,
    used: bool,
}

#[derive(Default)]
struct App {
    config: WindowConfig,
    window: Option<Rc<Window>>,
    buffer: EventBuffer,
    failure: Option<String>,
    closing: bool,
}

impl App {
    fn push(&mut self, event: PlatformEvent) {
        // Ignore invalid values supplied by the OS, such as non-finite pointer
        // coordinates. The buffer validates before changing state.
        let _ = self.buffer.push(event);
    }

    fn close(&mut self) {
        if !self.closing {
            self.closing = true;
            self.push(PlatformEvent::CloseRequested);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() || self.failure.is_some() {
            return;
        }
        let size = self.config.size;
        let attributes = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(PhysicalSize::new(size.width, size.height));
        match event_loop.create_window(attributes) {
            Ok(window) => {
                window.set_ime_allowed(true);
                let size = window.inner_size();
                self.push(PlatformEvent::Resized(Extent2D {
                    width: size.width,
                    height: size.height,
                }));
                self.window = Some(Rc::new(window));
            }
            Err(error) => self.failure = Some(error.to_string()),
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().is_none_or(|window| window.id() != id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => self.close(),
            WindowEvent::Resized(size) => self.push(PlatformEvent::Resized(Extent2D {
                width: size.width,
                height: size.height,
            })),
            WindowEvent::Focused(focused) => self.push(PlatformEvent::Focused(focused)),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    if let Some(key) = map_key(code) {
                        self.push(PlatformEvent::Key {
                            key,
                            state: map_state(event.state),
                            repeat: event.repeat,
                        });
                    }
                }
                if event.state == ElementState::Pressed {
                    if let Some(text) = event.text {
                        if !text.is_empty() {
                            self.push(PlatformEvent::Text(text.to_string()));
                        }
                    }
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) if !text.is_empty() => {
                self.push(PlatformEvent::Text(text))
            }
            WindowEvent::CursorMoved { position, .. } => self.push(PlatformEvent::PointerMoved(
                Vec2::new(position.x as f32, position.y as f32),
            )),
            WindowEvent::MouseInput { state, button, .. } => {
                self.push(PlatformEvent::PointerButton {
                    button: map_button(button),
                    state: map_state(state),
                })
            }
            WindowEvent::MouseWheel { delta, .. } => self.push(map_wheel(delta)),
            _ => {}
        }
    }
}

impl WinitPlatform {
    #[cfg(feature = "visual-demo")]
    pub(crate) fn demo_window(&self) -> Option<Rc<Window>> {
        self.app.window.clone()
    }

    /// Request a physical window size. The OS may choose a different size.
    pub fn request_resize(&mut self, size: Extent2D) -> Result<(), ProviderError> {
        if size.width == 0 || size.height == 0 {
            return Err(platform_error(
                ID,
                ProviderErrorKind::InvalidInput,
                "requested size must be nonzero",
            ));
        }
        let window = self.app.window.as_ref().ok_or_else(inactive)?;
        if let Some(actual) = window.request_inner_size(PhysicalSize::new(size.width, size.height))
        {
            self.app.push(PlatformEvent::Resized(Extent2D {
                width: actual.width,
                height: actual.height,
            }));
        }
        Ok(())
    }
}

impl PlatformBackend for WinitPlatform {
    fn descriptor(&self) -> ProviderDescriptor {
        let mut descriptor = platform_provider_descriptor(
            ID,
            &[],
            &[
                "Optional desktop host for Windows, Linux and macOS.",
                "Requires a main-thread event loop; gamepads are not provided by winit.",
                "Window creation is implemented. Rendering and surface integration are separate.",
            ],
        );
        descriptor.unsupported_features.extend([
            ProviderCapability::Gamepads,
            ProviderCapability::RawWindowHandle,
        ]);
        descriptor
    }

    fn window_ownership(&self) -> WindowOwnership {
        WindowOwnership::HostOwned
    }

    fn surface_ownership(&self) -> SurfaceOwnership {
        SurfaceOwnership::RendererOwned
    }

    fn initialize(&mut self, config: &WindowConfig) -> Result<(), ProviderError> {
        if self.used {
            return Err(platform_error(
                ID,
                ProviderErrorKind::Runtime,
                "the event loop can only be created once",
            ));
        }
        config
            .validate()
            .map_err(|message| platform_error(ID, ProviderErrorKind::InvalidInput, message))?;
        let event_loop = EventLoop::new().map_err(|error| {
            platform_error(ID, ProviderErrorKind::Initialization, error.to_string())
        })?;
        self.used = true;
        self.app = App {
            config: config.clone(),
            ..Default::default()
        };
        self.event_loop = Some(event_loop);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let status = self
                .event_loop
                .as_mut()
                .expect("event loop exists")
                .pump_app_events(Some(Duration::from_millis(50)), &mut self.app);
            if let Some(message) = self.app.failure.take() {
                self.shutdown();
                return Err(platform_error(
                    ID,
                    ProviderErrorKind::Initialization,
                    message,
                ));
            }
            if self.app.window.is_some() {
                break;
            }
            if matches!(status, PumpStatus::Exit(_)) || Instant::now() >= deadline {
                self.shutdown();
                return Err(platform_error(
                    ID,
                    ProviderErrorKind::Initialization,
                    "window creation did not complete",
                ));
            }
        }
        self.last_poll = Some(Instant::now());
        Ok(())
    }

    fn poll_events(&mut self) -> Result<PlatformFrame, ProviderError> {
        let last = self.last_poll.ok_or_else(inactive)?;
        let event_loop = self.event_loop.as_mut().ok_or_else(inactive)?;
        if matches!(
            event_loop.pump_app_events(Some(Duration::ZERO), &mut self.app),
            PumpStatus::Exit(_)
        ) {
            self.app.close();
        }
        let now = Instant::now();
        self.last_poll = Some(now);
        self.app
            .buffer
            .frame(now.duration_since(last))
            .map_err(|message| platform_error(ID, ProviderErrorKind::Runtime, message))
    }

    fn request_close(&mut self) -> Result<(), ProviderError> {
        self.last_poll.ok_or_else(inactive)?;
        self.app.close();
        Ok(())
    }

    fn shutdown(&mut self) {
        self.app.window.take();
        self.event_loop.take();
        self.last_poll = None;
    }
}

fn inactive() -> ProviderError {
    platform_error(
        ID,
        ProviderErrorKind::Runtime,
        "platform is not initialized",
    )
}

fn map_state(state: ElementState) -> ButtonState {
    match state {
        ElementState::Pressed => ButtonState::Pressed,
        ElementState::Released => ButtonState::Released,
    }
}

fn map_button(button: MouseButton) -> PointerButton {
    match button {
        MouseButton::Left => PointerButton::Primary,
        MouseButton::Right => PointerButton::Secondary,
        MouseButton::Middle => PointerButton::Middle,
        MouseButton::Back => PointerButton::Back,
        MouseButton::Forward => PointerButton::Forward,
        MouseButton::Other(value) => PointerButton::Other(value),
    }
}

fn map_wheel(delta: MouseScrollDelta) -> PlatformEvent {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => PlatformEvent::WheelLines(Vec2::new(x, y)),
        MouseScrollDelta::PixelDelta(position) => {
            PlatformEvent::WheelPixels(Vec2::new(position.x as f32, position.y as f32))
        }
    }
}

fn map_key(code: KeyCode) -> Option<Key> {
    macro_rules! keys {
        ($($native:ident => $key:ident),+ $(,)?) => {
            match code {
                $(KeyCode::$native => Some(Key::$key),)+
                KeyCode::NumpadEnter => Some(Key::Enter),
                _ => None,
            }
        };
    }
    keys! {
        KeyA => A, KeyB => B, KeyC => C, KeyD => D, KeyE => E, KeyF => F,
        KeyG => G, KeyH => H, KeyI => I, KeyJ => J, KeyK => K, KeyL => L,
        KeyM => M, KeyN => N, KeyO => O, KeyP => P, KeyQ => Q, KeyR => R,
        KeyS => S, KeyT => T, KeyU => U, KeyV => V, KeyW => W, KeyX => X,
        KeyY => Y, KeyZ => Z,
        Digit0 => Digit0, Digit1 => Digit1, Digit2 => Digit2, Digit3 => Digit3,
        Digit4 => Digit4, Digit5 => Digit5, Digit6 => Digit6, Digit7 => Digit7,
        Digit8 => Digit8, Digit9 => Digit9,
        Escape => Escape, Enter => Enter, Space => Space, Tab => Tab,
        Backspace => Backspace, Delete => Delete, Insert => Insert, Home => Home,
        End => End, PageUp => PageUp, PageDown => PageDown,
        ArrowUp => ArrowUp, ArrowDown => ArrowDown, ArrowLeft => ArrowLeft, ArrowRight => ArrowRight,
        ShiftLeft => ShiftLeft, ShiftRight => ShiftRight, ControlLeft => ControlLeft,
        ControlRight => ControlRight, AltLeft => AltLeft, AltRight => AltRight,
        SuperLeft => SuperLeft, SuperRight => SuperRight, CapsLock => CapsLock,
        Minus => Minus, Equal => Equal, BracketLeft => BracketLeft, BracketRight => BracketRight,
        Backslash => Backslash, Semicolon => Semicolon, Quote => Quote, Backquote => Backquote,
        Comma => Comma, Period => Period, Slash => Slash,
        F1 => F1, F2 => F2, F3 => F3, F4 => F4, F5 => F5, F6 => F6,
        F7 => F7, F8 => F8, F9 => F9, F10 => F10, F11 => F11, F12 => F12,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_desktop_input() {
        assert_eq!(map_key(KeyCode::KeyW), Some(Key::W));
        assert_eq!(map_key(KeyCode::NumpadEnter), Some(Key::Enter));
        assert_eq!(map_key(KeyCode::AudioVolumeMute), None);
        assert_eq!(map_state(ElementState::Released), ButtonState::Released);
        assert_eq!(map_button(MouseButton::Back), PointerButton::Back);
        assert_eq!(
            map_wheel(MouseScrollDelta::LineDelta(1.0, -2.0)),
            PlatformEvent::WheelLines(Vec2::new(1.0, -2.0))
        );
        assert_eq!(
            map_wheel(MouseScrollDelta::PixelDelta(
                winit::dpi::PhysicalPosition::new(3.0, 4.0)
            )),
            PlatformEvent::WheelPixels(Vec2::new(3.0, 4.0))
        );
    }

    #[test]
    fn rejects_use_before_initialization() {
        let mut host = WinitPlatform::default();
        assert_eq!(host.window_ownership(), WindowOwnership::HostOwned);
        assert!(host.poll_events().is_err());
        assert!(host.request_close().is_err());
        assert!(
            host.request_resize(Extent2D {
                width: 1,
                height: 1
            })
            .is_err()
        );
    }
}
