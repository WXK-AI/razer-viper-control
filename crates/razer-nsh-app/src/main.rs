//! Runs the app directly on the host OS's native toolkit:
//! AppKit/CoreAnimation on macOS, GTK4/Pango on Linux, Win32 on Windows.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<razer_nsh_app::App>()),
        platform::AppOptions {
            title: "Razer Viper Control (NSH Native)".to_owned(),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "com.wxk.razer-viper-control.nsh".to_owned(),
            size: (1020, 680),
            ..Default::default()
        },
    )
}
