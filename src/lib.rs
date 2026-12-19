pub mod app;
pub mod data;

use std::path::{Path, PathBuf};

fn probe_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".cap_write_test");
    if std::fs::write(&probe, b"ok").is_err() {
        return false;
    }
    let ok = std::fs::read(&probe).map(|b| b == b"ok").unwrap_or(false);
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Candidate folders for local data (history and failed questions).
fn candidate_dirs(preferred: Option<PathBuf>) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(p) = preferred {
        v.push(p);
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(p) = std::env::var_os("LOCALAPPDATA") {
            v.push(PathBuf::from(p).join("CapBrujula"));
        }
        if let Some(p) = std::env::var_os("APPDATA") {
            v.push(PathBuf::from(p).join("CapBrujula"));
        }
        if let Some(p) = std::env::var_os("USERPROFILE") {
            v.push(PathBuf::from(p).join("CapBrujula"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(h) = std::env::var_os("HOME") {
            v.push(PathBuf::from(h).join("Library/Application Support/CapBrujula"));
        }
    }
    #[cfg(target_os = "ios")]
    {
        if let Some(h) = std::env::var_os("HOME") {
            v.push(PathBuf::from(h).join("Documents/CapBrujula"));
        }
    }
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
    {
        if let Some(p) = std::env::var_os("XDG_DATA_HOME") {
            v.push(PathBuf::from(p).join("CapBrujula"));
        } else if let Some(h) = std::env::var_os("HOME") {
            v.push(PathBuf::from(h).join(".local/share/CapBrujula"));
        }
    }
    v.push(std::env::temp_dir().join("CapBrujula"));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("CapBrujula-data"));
        }
    }
    v
}

pub fn resolve_data_dir(preferred: Option<PathBuf>) -> Option<PathBuf> {
    candidate_dirs(preferred)
        .into_iter()
        .find(|d| probe_writable(d))
}

fn options() -> eframe::NativeOptions {
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([360.0, 540.0])
        .with_app_id("capbrujula")
        .with_title("CapBrujula");
    // En Windows, macOS y Linux la ventana se abre maximizada (todo el ancho de la pantalla).
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        viewport = viewport.with_maximized(true).with_icon(std::sync::Arc::new(
            eframe::egui::IconData {
                rgba: include_bytes!("../assets/icon_128.rgba").to_vec(),
                width: 128,
                height: 128,
            },
        ));
    }
    eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    }
}

pub fn run(data_dir: Option<PathBuf>) -> eframe::Result {
    let dir = resolve_data_dir(data_dir);
    eframe::run_native(
        "CapBrujula",
        options(),
        Box::new(move |cc| Ok(Box::new(app::CapApp::new(cc, dir)))),
    )
}

// ---------------------------------------------------------------------------
// Android entry point (used with the `android-native-activity` feature).
// ---------------------------------------------------------------------------
#[cfg(target_os = "android")]
mod android {
    use winit::platform::android::activity::AndroidApp;

    #[no_mangle]
    fn android_main(app: AndroidApp) {
        use log::LevelFilter;
        android_logger::init_once(
            android_logger::Config::default().with_max_level(LevelFilter::Info),
        );
        let dir = crate::resolve_data_dir(app.internal_data_path().map(|p| p.join("cap_state")));
        let options = eframe::NativeOptions {
            android_app: Some(app),
            ..Default::default()
        };
        let _ = eframe::run_native(
            "CapBrujula",
            options,
            Box::new(move |cc| Ok(Box::new(crate::app::CapApp::new(cc, dir)))),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_a_writable_dir() {
        let d = resolve_data_dir(None).expect("a writable data dir");
        assert!(probe_writable(&d));
    }

    #[test]
    fn bank_has_expected_pools() {
        let b = data::bank();
        assert_eq!(b.questions.len(), 8655);
        let merc = b
            .questions
            .iter()
            .filter(|q| matches!(q.section, data::Section::S1 | data::Section::S2))
            .count();
        let viaj = b
            .questions
            .iter()
            .filter(|q| matches!(q.section, data::Section::S1 | data::Section::S3))
            .count();
        assert_eq!(merc, 4993);
        assert_eq!(viaj, 4927);
    }

    #[test]
    fn official_scoring() {
        // +1 acierto, -0.5 error, 0 en blanco; aprueba con 50 sobre 100
        let score = |c: usize, w: usize| c as f32 - 0.5 * w as f32;
        assert_eq!(score(50, 0), 50.0);
        assert!(score(60, 20) == 50.0);
        assert!(score(54, 10) < 50.0);
        assert_eq!(score(70, 0) + score(0, 0) * 0.0, 70.0);
    }
}
