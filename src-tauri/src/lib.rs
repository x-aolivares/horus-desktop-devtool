use serde::Serialize;
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};
use tauri::Manager;
use tauri_plugin_updater::UpdaterExt;

struct HorusBackend(Mutex<Option<Child>>);

#[derive(Serialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub active: Option<String>,
    pub status: String,
}

#[derive(Serialize)]
pub struct AwsStatus {
    pub state: String,
    pub profile: String,
    pub account: String,
    pub expires: String,
}

#[tauri::command]
fn list_tools() -> Vec<Tool> {
    vec![
        Tool { id: "java".into(), name: "Java".into(), active: Some("25.0.1".into()), status: "ok".into() },
        Tool { id: "python".into(), name: "Python".into(), active: Some("3.14.3".into()), status: "ok".into() },
        Tool { id: "node".into(), name: "Node".into(), active: Some("24.15.0".into()), status: "ok".into() },
    ]
}

#[tauri::command]
fn switch_tool(id: String, version: String) -> String {
    format!("switched {id} -> {version} (mock)")
}

#[tauri::command]
fn aws_status() -> AwsStatus {
    AwsStatus {
        state: "expired".into(),
        profile: "horus-dev".into(),
        account: "111111111111".into(),
        expires: "2026-12-19 08:10:00".into(),
    }
}

#[tauri::command]
fn aws_login() -> String {
    "sso login started (mock)".into()
}

#[tauri::command]
async fn install_app_update(app: tauri::AppHandle) -> Result<String, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        return Ok("no-update".into());
    };
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    let _ = app.restart();
    #[allow(unreachable_code)]
    Ok("installed".into())
}

fn port_open(port: u16) -> bool {
    TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().unwrap(),
        Duration::from_millis(300),
    )
    .is_ok()
}

fn spawn_horus(port: u16) -> Option<Child> {
    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("cmd");
        c.args(["/C", "horus", "web", "--no-browser", "--port", &port.to_string()]);
        c
    } else {
        let mut c = Command::new("horus");
        c.args(["web", "--no-browser", "--port", &port.to_string()]);
        c
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    match cmd.spawn() {
        Ok(child) => Some(child),
        Err(_) => None,
    }
}

fn wait_for_port(port: u16, timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if port_open(port) {
            return true;
        }
        thread::sleep(Duration::from_millis(400));
    }
    false
}

fn inject_update_banner(app: &tauri::AppHandle, version: &str) {
    let js = format!(
        r#"(function(){{ 
          if(document.getElementById('horus-update-banner')) return;
          var b=document.createElement('div');
          b.id='horus-update-banner';
          b.style.cssText='position:fixed;right:16px;bottom:16px;z-index:99999;background:#1f2328;color:#fff;padding:12px 14px;border-radius:8px;box-shadow:0 8px 24px rgba(0,0,0,.2);font:13px/1.4 -apple-system,BlinkMacSystemFont,Segoe UI,Arial,sans-serif;max-width:320px';
          b.innerHTML='<div style="font-weight:600;margin-bottom:6px">Actualización disponible</div><div style="margin-bottom:10px;color:#c9d1d9">Horus Desktop v{version} está lista.</div><div style="display:flex;gap:8px"><button id="horus-upd-now" style="background:#1f883d;color:#fff;border:0;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit">Actualizar</button><button id="horus-upd-later" style="background:transparent;color:#c9d1d9;border:1px solid #6e7681;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit">Después</button></div>';
          document.body.appendChild(b);
          document.getElementById('horus-upd-later').onclick=function(){{b.remove();}};
          document.getElementById('horus-upd-now').onclick=function(){{
            this.disabled=true; this.textContent='Actualizando...';
            window.__TAURI__.core.invoke('install_app_update').catch(function(e){{ alert('No se pudo actualizar: '+e); b.remove(); }});
          }};
        }})();"#
    );
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.eval(&js);
    }
}

fn check_for_updates(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let updater = match app.updater() {
            Ok(u) => u,
            Err(_) => return,
        };
        let update = match updater.check().await {
            Ok(Some(u)) => u,
            _ => return,
        };
        inject_update_banner(&app, &update.version);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(HorusBackend(Mutex::new(None)))
        .setup(|app| {
            let port: u16 = 8765;
            let url = format!("http://127.0.0.1:{port}");
            let window = app.get_webview_window("main").expect("main window");

            if port_open(port) {
                let _ = window.eval(&format!("window.location.replace('{url}')"));
            } else {
                if let Some(child) = spawn_horus(port) {
                    if let Ok(mut guard) = app.state::<HorusBackend>().0.lock() {
                        *guard = Some(child);
                    }
                }
                let app_handle = app.handle().clone();
                thread::spawn(move || {
                    if wait_for_port(port, Duration::from_secs(30)) {
                        if let Some(w) = app_handle.get_webview_window("main") {
                            let _ = w.eval(&format!("window.location.replace('{url}')"));
                        }
                        thread::sleep(Duration::from_secs(3));
                        check_for_updates(app_handle.clone());
                    } else {
                        if let Some(w) = app_handle.get_webview_window("main") {
                            let _ = w.eval(r#"document.body.innerHTML='<div style="font-family:Segoe UI,Arial,sans-serif;padding:32px;max-width:720px"><h2>No se pudo iniciar Horus</h2><p>La app desktop necesita Horus CLI/web instalado (backend local).</p><p>Instálalo con:</p><pre style="background:#f6f8fa;padding:12px;border:1px solid #d0d7de;border-radius:6px">bash &lt;(curl -fsSL --ssl-no-revoke https://raw.githubusercontent.com/x-aolivares/horus-desktop-devtool/master/install.sh) --cli</pre><p>Luego abre la app nuevamente.</p></div>';"#);
                        }
                    }
                });
            }

            let app_handle2 = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                std::thread::sleep(Duration::from_secs(4));
                check_for_updates(app_handle2);
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                if let Ok(mut guard) = window.app_handle().state::<HorusBackend>().0.lock() {
                    if let Some(mut child) = guard.take() {
                        let _ = child.kill();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![list_tools, switch_tool, aws_status, aws_login, install_app_update])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
