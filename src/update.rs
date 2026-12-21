//! Auto-actualización desde las releases de GitHub (jimelyo/CapBrujula).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

static CHECKING: AtomicBool = AtomicBool::new(false);

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_PAGE: &str = "https://github.com/jimelyo/CapBrujula/releases/latest";
const API_URL: &str = "https://api.github.com/repos/jimelyo/CapBrujula/releases/latest";

#[derive(Clone, Debug)]
pub enum UpdateState {
    /// Sin novedades o sin comprobación hecha.
    None,
    /// Comprobación manual en curso.
    Checking,
    /// Comprobación manual: ya se tiene la última versión.
    UpToDate {
        version: String,
    },
    /// Comprobación manual sin conexión o con error.
    Error,
    Downloading {
        version: String,
    },
    /// Paquete descargado y listo para instalar (Windows).
    Ready {
        version: String,
        file: PathBuf,
        html_url: String,
    },
    /// Hay versión nueva: se descarga desde el navegador (Android u otros).
    Available {
        version: String,
        url: String,
        html_url: String,
    },
    /// Hay versión nueva pero no se pudo preparar la descarga automática.
    Failed {
        version: String,
        html_url: String,
    },
}

pub type UpdateHandle = Arc<Mutex<UpdateState>>;

fn set_state(handle: &UpdateHandle, ctx: &eframe::egui::Context, state: UpdateState) {
    if let Ok(mut guard) = handle.lock() {
        *guard = state;
    }
    ctx.request_repaint();
}

/// Lanza la comprobación de versión en segundo plano (al inicio y cada 30 minutos).
pub fn start_check(ctx: eframe::egui::Context) -> UpdateHandle {
    let handle: UpdateHandle = Arc::new(Mutex::new(UpdateState::None));
    let h = handle.clone();
    std::thread::spawn(move || loop {
        if run_check(&h, &ctx, false) {
            return;
        }
        // Sin versión nueva (o sin conexión): se vuelve a mirar dentro de 30 minutos.
        std::thread::sleep(Duration::from_secs(30 * 60));
    });
    handle
}

/// Comprobación manual (botón «Buscar actualización»).
pub fn check_now(ctx: eframe::egui::Context, handle: UpdateHandle) {
    if CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    set_state(&handle, &ctx, UpdateState::Checking);
    std::thread::spawn(move || {
        run_check(&handle, &ctx, true);
        CHECKING.store(false, Ordering::SeqCst);
    });
}

/// Mira la última release en GitHub. Devuelve true si hay versión nueva (ya descargada o abierta).
fn run_check(handle: &UpdateHandle, ctx: &eframe::egui::Context, manual: bool) -> bool {
    let Some(info) = fetch_latest() else {
        if manual {
            set_state(handle, ctx, UpdateState::Error);
        }
        return false;
    };
    if !is_newer(&info.version, CURRENT_VERSION) {
        if manual {
            set_state(
                handle,
                ctx,
                UpdateState::UpToDate {
                    version: CURRENT_VERSION.to_string(),
                },
            );
        }
        return false;
    }
    #[cfg(windows)]
    {
        set_state(
            handle,
            ctx,
            UpdateState::Downloading {
                version: info.version.clone(),
            },
        );
        match download_windows(&info.version, &info.asset_url) {
            Some(file) => set_state(
                handle,
                ctx,
                UpdateState::Ready {
                    version: info.version,
                    file,
                    html_url: info.html_url,
                },
            ),
            None => set_state(
                handle,
                ctx,
                UpdateState::Failed {
                    version: info.version,
                    html_url: info.html_url,
                },
            ),
        }
    }
    #[cfg(not(windows))]
    {
        set_state(
            handle,
            ctx,
            UpdateState::Available {
                version: info.version,
                url: info.asset_url,
                html_url: info.html_url,
            },
        );
    }
    true
}

struct ReleaseInfo {
    version: String,
    asset_url: String,
    html_url: String,
}

#[cfg(not(target_os = "android"))]
fn agent() -> ureq::Agent {
    let builder = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent(&format!("CapBrujula/{}", CURRENT_VERSION));
    // En Windows ureq no usa native-tls si no se le pasa el conector a mano.
    #[cfg(windows)]
    let builder = match native_tls::TlsConnector::new() {
        Ok(c) => builder.tls_connector(std::sync::Arc::new(c)),
        Err(_) => builder,
    };
    builder.build()
}

/// Descarga una URL (Android usa HttpURLConnection por JNI; el resto, ureq).
fn http_get(url: &str) -> Option<Vec<u8>> {
    #[cfg(target_os = "android")]
    {
        android_http_get(url)
    }
    #[cfg(not(target_os = "android"))]
    {
        use std::io::Read;
        let resp = agent()
            .get(url)
            .set("Accept", "application/vnd.github+json")
            .call()
            .ok()?;
        let mut buf = Vec::new();
        resp.into_reader().read_to_end(&mut buf).ok()?;
        Some(buf)
    }
}

fn fetch_latest() -> Option<ReleaseInfo> {
    let bytes = http_get(API_URL)?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let tag = json.get("tag_name")?.as_str()?.trim().to_string();
    let version = tag.trim_start_matches('v').to_string();
    if version.is_empty() {
        return None;
    }
    let html_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let mut asset_url = html_url.clone();
    if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let lower = name.to_lowercase();
            #[cfg(windows)]
            let wanted = lower.contains("windows") && lower.ends_with(".exe");
            #[cfg(target_os = "android")]
            let wanted = lower.contains("android") && lower.ends_with(".apk");
            #[cfg(all(not(windows), not(target_os = "android")))]
            let wanted = false;
            if wanted {
                if let Some(u) = a.get("browser_download_url").and_then(|v| v.as_str()) {
                    asset_url = u.to_string();
                    break;
                }
            }
        }
    }
    Some(ReleaseInfo {
        version,
        asset_url,
        html_url,
    })
}

/// Compara versiones numéricas separadas por puntos (p. ej. 1.0.10 > 1.0.9).
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.trim()
            .trim_start_matches('v')
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let a = parse(candidate);
    let b = parse(current);
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = *a.get(i).unwrap_or(&0);
        let y = *b.get(i).unwrap_or(&0);
        if x != y {
            return x > y;
        }
    }
    false
}

#[cfg(windows)]
fn download_windows(version: &str, url: &str) -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("CapBrujula-update");
    std::fs::create_dir_all(&dir).ok()?;
    let file = dir.join(format!("CapBrujula-{}.exe", version));
    let tmp = dir.join(format!("CapBrujula-{}.exe.part", version));
    let resp = agent().get(url).call().ok()?;
    let mut reader = resp.into_reader();
    let mut out = std::fs::File::create(&tmp).ok()?;
    std::io::copy(&mut reader, &mut out).ok()?;
    drop(out);
    let size = std::fs::metadata(&tmp).ok()?.len();
    if size < 1_000_000 {
        let _ = std::fs::remove_file(&tmp);
        return None;
    }
    if std::fs::rename(&tmp, &file).is_err() {
        let _ = std::fs::remove_file(&file);
        std::fs::rename(&tmp, &file).ok()?;
    }
    Some(file)
}

/// Sustituye el ejecutable actual por el descargado y reinicia la app (Windows).
#[cfg(windows)]
pub fn apply_update(file: &std::path::Path, html_url: &str) -> bool {
    use std::os::windows::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let script = std::env::temp_dir().join("CapBrujula-update.cmd");
    let content = format!(
        "@echo off\r\n\
         ping -n 3 127.0.0.1 >nul\r\n\
         move /Y \"{}\" \"{}\" >nul 2>&1\r\n\
         if errorlevel 1 (\r\n\
           start \"\" \"{}\"\r\n\
         ) else (\r\n\
           start \"\" \"{}\"\r\n\
         )\r\n\
         del \"%~f0\" >nul 2>&1\r\n",
        file.display(),
        exe.display(),
        html_url,
        exe.display()
    );
    if std::fs::write(&script, content).is_err() {
        return false;
    }
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("cmd")
        .arg("/C")
        .arg(&script)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

#[cfg(not(windows))]
pub fn apply_update(_file: &std::path::Path, _html_url: &str) -> bool {
    false
}

/// Abre una URL en el navegador del sistema.
pub fn open_url(url: &str) {
    #[cfg(target_os = "android")]
    {
        let _ = android_open_url(url);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(all(unix, not(target_os = "android")))]
    {
        let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        let _ = std::process::Command::new(opener).arg(url).spawn();
    }
}

#[cfg(target_os = "android")]
fn with_android_env<T>(f: impl FnOnce(&mut jni::JNIEnv<'_>) -> jni::errors::Result<T>) -> Option<T> {
    use jni::JavaVM;
    let ctx = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let result = f(&mut env);
    if result.is_err() && env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    result.ok()
}

#[cfg(target_os = "android")]
fn android_open_url(url: &str) -> Option<()> {
    use jni::objects::{JObject, JValue};
    let ctx = ndk_context::android_context();
    let context = unsafe { JObject::from_raw(ctx.context().cast()) };
    with_android_env(|env| {
        let action = JObject::from(env.new_string("android.intent.action.VIEW")?);
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action)],
        )?;
        let url_java = JObject::from(env.new_string(url)?);
        let uri = env
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&url_java)],
            )?
            .l()?;
        env.call_method(
            &intent,
            "setData",
            "(Landroid/net/Uri;)Landroid/content/Intent;",
            &[JValue::Object(&uri)],
        )?;
        // FLAG_ACTIVITY_NEW_TASK
        env.call_method(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(0x1000_0000)],
        )?;
        env.call_method(
            &context,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&intent)],
        )?;
        Ok(())
    })
}

/// GET HTTP en Android usando java.net.HttpURLConnection.
#[cfg(target_os = "android")]
fn android_http_get(url: &str) -> Option<Vec<u8>> {
    use jni::objects::{JByteArray, JObject, JValue};
    with_android_env(|env| {
        let url_s = JObject::from(env.new_string(url)?);
        let url_obj = env.new_object(
            "java/net/URL",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&url_s)],
        )?;
        let conn = env
            .call_method(&url_obj, "openConnection", "()Ljava/net/URLConnection;", &[])?
            .l()?;
        let key_ua = JObject::from(env.new_string("User-Agent")?);
        let ua = JObject::from(env.new_string(format!("CapBrujula/{}", CURRENT_VERSION))?);
        env.call_method(
            &conn,
            "setRequestProperty",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(&key_ua), JValue::Object(&ua)],
        )?;
        let key_acc = JObject::from(env.new_string("Accept")?);
        let acc = JObject::from(env.new_string("application/vnd.github+json")?);
        env.call_method(
            &conn,
            "setRequestProperty",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(&key_acc), JValue::Object(&acc)],
        )?;
        env.call_method(&conn, "setConnectTimeout", "(I)V", &[JValue::Int(15000)])?;
        env.call_method(&conn, "setReadTimeout", "(I)V", &[JValue::Int(15000)])?;
        let code = env.call_method(&conn, "getResponseCode", "()I", &[])?.i()?;
        if code != 200 {
            return Ok(None);
        }
        let input = env
            .call_method(&conn, "getInputStream", "()Ljava/io/InputStream;", &[])?
            .l()?;
        let bos = env.new_object("java/io/ByteArrayOutputStream", "()V", &[])?;
        let buf = JObject::from(env.new_byte_array(8192)?);
        loop {
            let n = env.call_method(
                &input,
                "read",
                "([B)I",
                &[JValue::Object(&buf)],
            )?.i()?;
            if n <= 0 {
                break;
            }
            env.call_method(
                &bos,
                "write",
                "([BII)V",
                &[JValue::Object(&buf), JValue::Int(0), JValue::Int(n)],
            )?;
        }
        let _ = env.call_method(&input, "close", "()V", &[]);
        let arr = env.call_method(&bos, "toByteArray", "()[B", &[])?.l()?;
        let arr: JByteArray = unsafe { JByteArray::from_raw(arr.into_raw()) };
        let bytes = env.convert_byte_array(&arr)?;
        Ok(Some(bytes))
    })
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(is_newer("v1.1.0", "1.0.9"));
        assert!(!is_newer("1.0.9", "1.0.9"));
        assert!(!is_newer("1.0.8", "1.0.9"));
    }
}
