//! Opens a real desktop window, requests a resize and closes it.
//! Run on the main thread with `cargo run -p provider-window-winit --example window_smoke --locked`.

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use engine_platform_api::{Extent2D, PlatformBackend, PlatformEvent, WindowConfig};
    use provider_window_winit::WinitPlatform;
    use std::time::{Duration, Instant};

    let mut host = WinitPlatform::default();
    let config = WindowConfig {
        title: "Engine platform smoke test".into(),
        size: Extent2D {
            width: 640,
            height: 360,
        },
    };
    host.initialize(&config)?;
    let initial = host.poll_events()?;
    if initial.size.is_none() || initial.close_requested {
        return Err("window did not open".into());
    }
    let resized = Extent2D {
        width: 720,
        height: 400,
    };
    host.request_resize(resized)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut observed = false;
    while Instant::now() < deadline {
        let frame = host.poll_events()?;
        if frame.events.contains(&PlatformEvent::Resized(resized)) {
            observed = true;
            break;
        }
        if frame.close_requested {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if !observed {
        return Err("native resize was not forwarded".into());
    }
    host.request_close()?;
    let closed = host.poll_events()?;
    if !closed.close_requested || !closed.events.contains(&PlatformEvent::CloseRequested) {
        return Err("close request was not forwarded".into());
    }
    host.shutdown();
    println!("Window opened, resize forwarded, and window closed.");
    Ok(())
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn main() {
    eprintln!("The desktop window smoke test requires Windows, Linux or macOS.");
    std::process::exit(1);
}
