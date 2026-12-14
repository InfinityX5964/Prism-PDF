use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Emitter, Manager};

struct PendingOpen(Mutex<Option<String>>);

fn extract_pdf_arg<I, S>(args: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().find_map(|arg| {
        let s = arg.as_ref().trim().trim_matches('"').to_string();
        if s.to_lowercase().ends_with(".pdf") {
            Some(s)
        } else {
            None
        }
    })
}

#[tauri::command]
fn read_pdf_file(path: String) -> Result<Vec<u8>, String> {
    fs::read(&path).map_err(|e| format!("Failed to read {}: {}", path, e))
}

/// Read PDF bytes through Tauri's raw response body instead of JSON-serializing
/// every byte as a JavaScript number. This is used for on-demand editing of PDFs
/// up to the app's 128 MB page-modification limit.
#[tauri::command]
fn read_pdf_raw(path: String) -> Result<tauri::ipc::Response, String> {
    let bytes = fs::read(&path).map_err(|e| format!("Failed to read {}: {}", path, e))?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// Return file size without transferring the PDF contents through WebView IPC.
#[tauri::command]
fn pdf_file_size(path: String) -> Result<u64, String> {
    fs::metadata(&path).map(|m| m.len()).map_err(|e| format!("Failed to inspect {}: {}", path, e))
}

/// Copy the original PDF for large-file Save As; bytes stay on the Rust side.
#[tauri::command]
fn copy_pdf_file(source: String, destination: String) -> Result<bool, String> {
    fs::copy(&source, &destination)
        .map(|_| true)
        .map_err(|e| format!("Failed to copy {} to {}: {}", source, destination, e))
}

/// Write to a temp file next to the target, then atomically replace it.
/// (std::fs::rename already replaces an existing file on Windows, so the target
/// is never deleted first - a failed write can no longer lose the original.)
fn write_atomic(path: &str, bytes: &[u8]) -> Result<(), String> {
    let target = PathBuf::from(path);
    let tmp = PathBuf::from(format!("{}.prism-tmp", path));
    fs::write(&tmp, bytes).map_err(|e| format!("Failed to write temp file: {}", e))?;
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Failed to replace {}: {}", path, e)
    })
}

/// Decode the %XX escapes produced by JavaScript's encodeURIComponent.
fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return None;
            }
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Legacy save: bytes arrive as a JSON number array (slow for big files).
#[tauri::command]
fn save_pdf_file(path: String, bytes: Vec<u8>) -> Result<bool, String> {
    write_atomic(&path, &bytes)?;
    Ok(true)
}

/// Fast save: raw bytes as the request body, path in the percent-encoded `path` header.
#[tauri::command]
fn save_pdf_raw(request: tauri::ipc::Request<'_>) -> Result<bool, String> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("expected raw bytes".into());
    };
    let encoded = request
        .headers()
        .get("path")
        .and_then(|v| v.to_str().ok())
        .ok_or("missing path header")?;
    let path = percent_decode(encoded).ok_or("bad path encoding")?;
    write_atomic(&path, bytes)?;
    Ok(true)
}


/// Open trusted project links in the user's default browser. The About dialog
/// uses this command because Tauri's WebView does not automatically handle
/// target="_blank" links as a desktop browser would.
#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    let allowed = trimmed.starts_with("https://github.com/") || trimmed.starts_with("https://api.github.com/");
    if !allowed || trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("Only trusted HTTPS GitHub links can be opened from About.".into());
    }
    #[cfg(target_os = "windows")]
    let status = std::process::Command::new("cmd")
        .args(["/C", "start", "", trimmed])
        .status();
    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("open").arg(trimmed).status();
    #[cfg(all(unix, not(target_os = "macos")))]
    let status = std::process::Command::new("xdg-open").arg(trimmed).status();
    status.map_err(|e| format!("Could not launch browser: {}", e))?;
    Ok(())
}

#[tauri::command]
fn take_pending_open(state: tauri::State<'_, PendingOpen>) -> Option<String> {
    state.0.lock().ok().and_then(|mut guard| guard.take())
}

#[tauri::command]
fn win_minimize(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn win_toggle_maximize(window: tauri::Window) -> Result<(), String> {
    if window.is_maximized().map_err(|e| e.to_string())? {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn win_toggle_fullscreen(window: tauri::Window) -> Result<(), String> {
    let is_fs = window.is_fullscreen().map_err(|e| e.to_string())?;
    window.set_fullscreen(!is_fs).map_err(|e| e.to_string())
}

#[tauri::command]
fn win_close(window: tauri::Window) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
fn win_is_maximized(window: tauri::Window) -> Result<bool, String> {
    window.is_maximized().map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_pdf = extract_pdf_arg(std::env::args().skip(1));

    let mut builder = tauri::Builder::default()
        .manage(PendingOpen(Mutex::new(initial_pdf)))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            read_pdf_file,
            read_pdf_raw,
            pdf_file_size,
            copy_pdf_file,
            save_pdf_file,
            save_pdf_raw,
            open_external_url,
            take_pending_open,
            win_minimize,
            win_toggle_maximize,
            win_toggle_fullscreen,
            win_close,
            win_is_maximized,
        ]);

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
            if let Some(pdf_path) = extract_pdf_arg(args.into_iter().skip(1)) {
                if let Some(state) = app.try_state::<PendingOpen>() {
                    if let Ok(mut guard) = state.0.lock() {
                        *guard = Some(pdf_path.clone());
                    }
                }
                let _ = app.emit("open-path", pdf_path);
            }
        }));
    }

    builder
        .run(tauri::generate_context!())
        .expect("error while running Prism PDF");
}