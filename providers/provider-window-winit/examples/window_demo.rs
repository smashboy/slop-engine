//! Interactive visual check for the winit platform host.

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    provider_window_winit::run_visual_demo()
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn main() {
    eprintln!("The visual demo requires Windows, Linux or macOS.");
    std::process::exit(1);
}
