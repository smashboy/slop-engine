//! An optional, windowed visualization of the platform event stream.
//! cargo run -p provider-window-winit --features visual-demo --example window_demo --locked

use crate::WinitPlatform;
use engine_platform_api::{
    ButtonState, Extent2D, Key, PlatformBackend, PlatformEvent, PlatformFrame, PointerButton,
    WindowConfig,
};
use std::{
    error::Error,
    num::NonZeroU32,
    time::{Duration, Instant},
};

const WIDTH: i32 = 900;
const HEIGHT: i32 = 560;
const LEFT: i32 = 32;
const TOP: i32 = 104;
const RIGHT: i32 = 868;
const BOTTOM: i32 = 424;
const BG: u32 = 0x101827;
const PANEL: u32 = 0x18263a;
const GRID: u32 = 0x24384d;
const BORDER: u32 = 0x36536b;
const TEXT: u32 = 0xdcecf5;
const MUTED: u32 = 0x83a5b9;
const CYAN: u32 = 0x35d5e8;
const BLUE: u32 = 0x167c9e;
const GLOW: u32 = 0x214c62;
const AMBER: u32 = 0xffbc55;

/// Open an interactive visualization using the actual winit platform host.
/// Run this on the main thread. Escape or the window close button exits.
pub fn run_visual_demo() -> Result<(), Box<dyn Error>> {
    let mut host = WinitPlatform::default();
    host.initialize(&WindowConfig {
        title: "Engine - Winit Input Lab".into(),
        size: Extent2D {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        },
    })?;
    let window = host.demo_window().ok_or("window was not created")?;
    let context = softbuffer::Context::new(window.clone())?;
    let mut surface = softbuffer::Surface::new(&context, window.clone())?;
    let mut scene = Scene::default();

    loop {
        let start = Instant::now();
        let frame = host.poll_events()?;
        if frame.close_requested || frame.input.keys_down.contains(&Key::Escape) {
            break;
        }
        scene.update(&frame);
        if let Some(size) = frame.size {
            if let (Some(width), Some(height)) =
                (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
            {
                surface.resize(width, height)?;
                let mut buffer = surface.buffer_mut()?;
                let mut canvas = Canvas {
                    pixels: &mut buffer,
                    width: width.get() as usize,
                    height: height.get() as usize,
                };
                scene.draw(&mut canvas, &frame);
                window.pre_present_notify();
                buffer.present()?;
            }
        }
        std::thread::sleep(Duration::from_millis(16).saturating_sub(start.elapsed()));
    }
    drop(surface);
    drop(context);
    drop(window);
    host.shutdown();
    Ok(())
}

struct Scene {
    x: f32,
    y: f32,
    pulse: f32,
    last_event: String,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            x: 450.0,
            y: 264.0,
            pulse: 1.0,
            last_event: "WAITING FOR INPUT".into(),
        }
    }
}

impl Scene {
    fn update(&mut self, frame: &PlatformFrame) {
        let dt = frame.elapsed.as_secs_f32().min(0.05);
        self.pulse = (self.pulse + dt).min(1.0);
        let keys = &frame.input.keys_down;
        let held = |a, b| keys.contains(&a) || keys.contains(&b);
        let dx = i32::from(held(Key::D, Key::ArrowRight)) - i32::from(held(Key::A, Key::ArrowLeft));
        let dy = i32::from(held(Key::S, Key::ArrowDown)) - i32::from(held(Key::W, Key::ArrowUp));
        let length = ((dx * dx + dy * dy) as f32).sqrt().max(1.0);
        self.x = (self.x + dx as f32 / length * 230.0 * dt)
            .clamp((LEFT + 36) as f32, (RIGHT - 36) as f32);
        self.y = (self.y + dy as f32 / length * 230.0 * dt)
            .clamp((TOP + 36) as f32, (BOTTOM - 36) as f32);
        for event in &frame.events {
            match event {
                PlatformEvent::Key {
                    key,
                    state,
                    repeat: false,
                } => {
                    self.last_event = format!("KEY {key:?} {state:?}").to_uppercase();
                    if *key == Key::Space && *state == ButtonState::Pressed {
                        self.pulse = 0.0;
                    }
                }
                PlatformEvent::PointerButton { button, state } => {
                    self.last_event = format!("POINTER {button:?} {state:?}").to_uppercase();
                    if *button == PointerButton::Primary && *state == ButtonState::Pressed {
                        if let (Some(pointer), Some(size)) =
                            (frame.input.pointer_position, frame.size)
                        {
                            if size.width > 0 && size.height > 0 {
                                let x = pointer.x * WIDTH as f32 / size.width as f32;
                                let y = pointer.y * HEIGHT as f32 / size.height as f32;
                                if (LEFT as f32..=RIGHT as f32).contains(&x)
                                    && (TOP as f32..=BOTTOM as f32).contains(&y)
                                {
                                    self.x = x.clamp((LEFT + 36) as f32, (RIGHT - 36) as f32);
                                    self.y = y.clamp((TOP + 36) as f32, (BOTTOM - 36) as f32);
                                    self.pulse = 0.0;
                                }
                            }
                        }
                    }
                }
                PlatformEvent::WheelLines(_) | PlatformEvent::WheelPixels(_) => {
                    self.last_event = "POINTER WHEEL".into();
                    self.pulse = 0.0;
                }
                PlatformEvent::Focused(focused) => {
                    self.last_event = if *focused {
                        "WINDOW FOCUSED"
                    } else {
                        "WINDOW UNFOCUSED"
                    }
                    .into();
                }
                _ => {}
            }
        }
    }

    fn draw(&self, canvas: &mut Canvas<'_>, frame: &PlatformFrame) {
        canvas.pixels.fill(BG);
        canvas.rect(0, 0, WIDTH, 4, CYAN);
        canvas.text(32, 19, 4, "WINIT INPUT LAB", TEXT);
        canvas.text(34, 62, 2, "LIVE PLATFORM EVENT MONITOR", MUTED);
        canvas.circle(757, 34, 5, if frame.focused { CYAN } else { AMBER });
        canvas.text(
            771,
            28,
            2,
            if frame.focused {
                "FOCUSED"
            } else {
                "UNFOCUSED"
            },
            MUTED,
        );

        canvas.rect(LEFT, TOP, RIGHT - LEFT, BOTTOM - TOP, PANEL);
        for x in (LEFT + 24..RIGHT).step_by(28) {
            canvas.rect(x, TOP, 1, BOTTOM - TOP, GRID);
        }
        for y in (TOP + 24..BOTTOM).step_by(28) {
            canvas.rect(LEFT, y, RIGHT - LEFT, 1, GRID);
        }
        canvas.outline(LEFT, TOP, RIGHT - LEFT, BOTTOM - TOP, BORDER);
        canvas.text(46, 115, 2, "PLAY AREA", MUTED);

        if let (Some(pointer), Some(size)) = (frame.input.pointer_position, frame.size) {
            if size.width > 0 && size.height > 0 {
                let x = (pointer.x * WIDTH as f32 / size.width as f32) as i32;
                let y = (pointer.y * HEIGHT as f32 / size.height as f32) as i32;
                if x > LEFT + 9 && x < RIGHT - 9 && y > TOP + 9 && y < BOTTOM - 9 {
                    canvas.rect(x - 8, y, 17, 1, AMBER);
                    canvas.rect(x, y - 8, 1, 17, AMBER);
                }
            }
        }
        let x = self.x as i32;
        let y = self.y as i32;
        let breathe = (frame.uptime.as_secs_f32().sin() * 2.0) as i32;
        canvas.circle(x, y, 27 + breathe, GLOW);
        canvas.circle(x, y, 21, BLUE);
        canvas.circle(x, y, 15, CYAN);
        canvas.circle(x - 4, y - 4, 4, TEXT);
        if self.pulse < 1.0 {
            let radius = 29 + (self.pulse * 42.0) as i32;
            canvas.circle(x, y, radius, AMBER);
            canvas.circle(x, y, radius - 2, GLOW);
            canvas.circle(x, y, 27 + breathe, GLOW);
            canvas.circle(x, y, 21, BLUE);
            canvas.circle(x, y, 15, CYAN);
            canvas.circle(x - 4, y - 4, 4, TEXT);
        }

        canvas.text(
            32,
            441,
            2,
            "WASD / ARROWS MOVE   CLICK OR SPACE PULSES   ESC CLOSES",
            TEXT,
        );
        canvas.rect(32, 470, 836, 68, PANEL);
        canvas.outline(32, 470, 836, 68, BORDER);
        canvas.text(46, 480, 2, "LAST EVENT", MUTED);
        let message: String = self.last_event.chars().take(37).collect();
        canvas.text(46, 506, 2, &message, CYAN);
        for (index, (label, key)) in [("W", Key::W), ("A", Key::A), ("S", Key::S), ("D", Key::D)]
            .into_iter()
            .enumerate()
        {
            let x = 646 + index as i32 * 51;
            let active = frame.input.keys_down.contains(&key);
            canvas.rect(x, 485, 42, 38, if active { BLUE } else { BG });
            canvas.outline(x, 485, 42, 38, if active { CYAN } else { BORDER });
            canvas.text(x + 15, 496, 2, label, if active { TEXT } else { MUTED });
        }
    }
}

struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
}

impl Canvas<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.clamp(0, WIDTH) as usize * self.width / WIDTH as usize;
        let x1 = (x + w).clamp(0, WIDTH) as usize * self.width / WIDTH as usize;
        let y0 = y.clamp(0, HEIGHT) as usize * self.height / HEIGHT as usize;
        let y1 = (y + h).clamp(0, HEIGHT) as usize * self.height / HEIGHT as usize;
        for row in y0..y1 {
            self.pixels[row * self.width + x0..row * self.width + x1].fill(color);
        }
    }

    fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.rect(x, y, w, 1, color);
        self.rect(x, y + h - 1, w, 1, color);
        self.rect(x, y, 1, h, color);
        self.rect(x + w - 1, y, 1, h, color);
    }

    fn circle(&mut self, x: i32, y: i32, radius: i32, color: u32) {
        for dy in -radius..=radius {
            let dx = ((radius * radius - dy * dy) as f32).sqrt() as i32;
            self.rect(x - dx, y + dy, dx * 2 + 1, 1, color);
        }
    }

    fn text(&mut self, x: i32, y: i32, scale: i32, text: &str, color: u32) {
        for (index, character) in text.chars().enumerate() {
            let glyph = glyph(character.to_ascii_uppercase());
            for (row, bits) in glyph.into_iter().enumerate() {
                for column in 0..5 {
                    if bits & (1 << (4 - column)) != 0 {
                        self.rect(
                            x + (index as i32 * 6 + column) * scale,
                            y + row as i32 * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
    }
}

// Small 5-by-7 bitmap alphabet for the demo overlay.
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '/' => [1, 2, 2, 4, 8, 8, 16],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        ' ' => [0; 7],
        _ => [31, 1, 2, 4, 4, 0, 4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_clips_and_draws() {
        let mut pixels = vec![0; 450 * 280];
        let mut canvas = Canvas {
            pixels: &mut pixels,
            width: 450,
            height: 280,
        };
        canvas.rect(-20, -20, 40, 40, CYAN);
        canvas.circle(0, 0, 20, AMBER);
        canvas.text(20, 20, 2, "TEST 123", TEXT);
        assert!(pixels.contains(&AMBER));
        assert!(pixels.contains(&TEXT));
    }
}
