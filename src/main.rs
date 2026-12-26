#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

fn main() -> impl std::process::Termination {
    let size = if cfg!(debug_assertions) {
        std::env::var("NEKODASH_WINDOW_SIZE").ok().and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
    } else {
        None
    };
    let id = "io.github.nekodash.panel";
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<nekodash::Dashboard>().app_id(id)),
        platform::AppOptions {
            title: "NekoDash".into(),
            app_id: id.into(),
            size: size.unwrap_or((1280, 820)),
            ..Default::default()
        },
    )
}
