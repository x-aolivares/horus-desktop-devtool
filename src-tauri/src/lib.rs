use serde::Serialize;

use std::net::TcpStream;

use std::path::PathBuf;

use std::process::{Child, Command, Stdio};

use std::sync::Mutex;

use std::thread;

use std::time::{Duration, Instant};

use tauri::Manager;

use tauri_plugin_updater::UpdaterExt;


struct HorusBackend(Mutex<Option<Child>>);

#[derive(Clone, Serialize, Default)]
pub struct InstallState {
    pub running: bool,
    pub ok: Option<bool>,
    pub code: i32,
    pub log: String,
}

struct InstallJob(Mutex<InstallState>);

fn update_install_state(app: &tauri::AppHandle, f: impl FnOnce(&mut InstallState)) {
    if let Ok(mut g) = app.state::<InstallJob>().0.lock() {
        f(&mut g);
    }
}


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


#[derive(Serialize)]

pub struct DepStatus {

    pub id: String,

    pub name: String,

    pub required: bool,

    pub installed: bool,

    pub detail: String,

}


#[derive(Serialize)]

pub struct SetupStatus {

    pub ready: bool,

    pub deps: Vec<DepStatus>,

}


#[derive(Serialize)]

pub struct InstallResult {

    pub ok: bool,

    pub code: i32,

    pub output: String,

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

    let mut downloaded: u64 = 0;

    update

        .download_and_install(

            |chunk, total| {

                downloaded += chunk as u64;

                let _ = total;

                let _ = downloaded;

            },

            || {},

        )

        .await

        .map_err(|e| e.to_string())?;

    app.restart();

}


fn home_dir() -> PathBuf {

    std::env::var_os("USERPROFILE")

        .or_else(|| std::env::var_os("HOME"))

        .map(PathBuf::from)

        .unwrap_or_else(|| PathBuf::from("."))

}


fn command_version(program: &str, args: &[&str]) -> Option<String> {

    let mut cmd = Command::new(program);

    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

    #[cfg(target_os = "windows")]

    {

        use std::os::windows::process::CommandExt;

        cmd.creation_flags(0x08000000);

    }

    let out = cmd.output().ok()?;

    if !out.status.success() && out.stdout.is_empty() && out.stderr.is_empty() {

        return None;

    }

    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);

    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim();

    if line.is_empty() { return Some("instalado".into()); }

    Some(line.chars().take(80).collect())

}


fn dep_check(id: &str, name: &str, required: bool, program: &str, args: &[&str]) -> DepStatus {

    match command_version(program, args) {

        Some(v) => DepStatus { id: id.into(), name: name.into(), required, installed: true, detail: v },

        None => DepStatus { id: id.into(), name: name.into(), required, installed: false, detail: "No encontrado".into() },

    }

}


#[tauri::command]

fn get_setup_status() -> SetupStatus {

    let home = home_dir();

    let odin_dir = home.join(".odin");

    let odin_installed = odin_dir.is_dir();

    let odin_detail = if odin_installed { format!("Encontrado en {}", odin_dir.display()) } else { "No encontrado (~/.odin)".into() };


    let mut deps = Vec::new();

    deps.push(DepStatus { id: "odin".into(), name: "Odin".into(), required: true, installed: odin_installed, detail: odin_detail });

    deps.push(dep_check("python", "Python", true, "python", &["--version"]));

    deps.push(dep_check("java", "Java", true, "java", &["-version"]));

    deps.push(dep_check("node", "Node.js", true, "node", &["--version"]));

    deps.push(dep_check("horus", "Horus (motor local)", true, "horus", &["--version"]));


    let ready = deps.iter().filter(|d| d.required).all(|d| d.installed);

    SetupStatus { ready, deps }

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

fn inject_update_check(app: &tauri::AppHandle) {

    let current = env!("CARGO_PKG_VERSION");

    let js = format!(

        r#"(function(){{

          if(window.__horusUpdateChecked) return; window.__horusUpdateChecked=true;

          var current='{current}';

          fetch('https://api.github.com/repos/x-aolivares/horus-desktop-devtool/releases/latest',{{headers:{{'Accept':'application/vnd.github+json'}}}})

            .then(function(r){{return r.ok?r.json():null}})

            .then(function(rel){{

              if(!rel||!rel.tag_name) return;

              var latest=(rel.tag_name||'').replace(/^prod-/,'').replace(/^v/,'');

              if(!latest || latest===current) return;

              if(document.getElementById('horus-update-banner')) return;

              var b=document.createElement('div');

              b.id='horus-update-banner';

              b.style.cssText='position:fixed;right:16px;bottom:16px;z-index:99999;background:#1f2328;color:#fff;padding:12px 14px;border-radius:8px;box-shadow:0 8px 24px rgba(0,0,0,.2);font:13px/1.4 -apple-system,BlinkMacSystemFont,Segoe UI,Arial,sans-serif;max-width:320px';

              var url=(rel.html_url||'https://github.com/x-aolivares/horus-desktop-devtool/releases/latest');

              b.innerHTML='<div style="font-weight:600;margin-bottom:6px">Actualizacion disponible</div><div style="margin-bottom:10px;color:#c9d1d9">Horus Desktop v'+latest+' esta disponible (actual: v'+current+').</div><div style="display:flex;gap:8px"><button id="horus-upd-now" style="background:#1f883d;color:#fff;border:0;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit">Actualizar ahora</button><a id="horus-upd-dl" href="'+url+'" target="_blank" style="background:transparent;color:#c9d1d9;border:1px solid #6e7681;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit;text-decoration:none;display:inline-flex;align-items:center">Descargar</a><button id="horus-upd-later" style="background:transparent;color:#c9d1d9;border:1px solid #6e7681;border-radius:6px;padding:6px 10px;cursor:pointer;font:inherit">Despues</button></div>';

              document.body.appendChild(b);

              document.getElementById('horus-upd-later').onclick=function(){{b.remove();}};

              document.getElementById('horus-upd-now').onclick=function(){{

                var btn=this; btn.disabled=true; btn.textContent='Actualizando...';

                var inv = (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) ? window.__TAURI__.core.invoke : (window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke ? window.__TAURI_INTERNALS__.invoke : null);

                if(inv){{ Promise.resolve(inv('install_app_update')).then(function(){{ btn.textContent='Reiniciando...'; }}).catch(function(e){{ btn.disabled=false; btn.textContent='Actualizar ahora'; alert('No se pudo actualizar automaticamente: '+e); }}); }}

                else {{ window.open(url,'_blank'); btn.disabled=false; btn.textContent='Actualizar ahora'; }}

              }};

            }}).catch(function(){{}});

        }})();"#

    );

    if let Some(w) = app.get_webview_window("main") {

        let _ = w.eval(&js);

    }

}


fn register_desktop_consumer() {

    let home = home_dir();

    let dir = home.join(".odin").join("state").join("deps").join("repos");

    if std::fs::create_dir_all(&dir).is_ok() {

        let _ = std::fs::write(dir.join("horus-desktop.path"), "horus-desktop-devtool\n");

    }

}


#[tauri::command]
fn get_install_log(state: tauri::State<'_, InstallJob>) -> InstallState {
    state.0.lock().map(|g| g.clone()).unwrap_or_default()
}

#[tauri::command]
async fn run_cli_install(app: tauri::AppHandle) -> Result<InstallState, String> {
    {
        let st = app.state::<InstallJob>();
        let mut g = st.0.lock().map_err(|e| e.to_string())?;
        if g.running {
            return Ok(g.clone());
        }
        *g = InstallState { running: true, ok: None, code: 0, log: "Iniciando instalador...\n".into() };
    }

    let script = r#"
set -e
tmp="$(mktemp -d 2>/dev/null || mktemp -d -t horus-install)"
cleanup(){ rm -rf "$tmp" 2>/dev/null || true; }
trap cleanup EXIT
REPO=""
if git clone --depth 1 git@github.com:x-aolivares/horus-backend-devtool.git "$tmp/backend" >/dev/null 2>&1; then
  REPO="$tmp/backend"
elif git clone --depth 1 https://github.com/x-aolivares/horus-backend-devtool.git "$tmp/backend" >/dev/null 2>&1; then
  REPO="$tmp/backend"
else
  echo "[horus-desktop] No se pudo clonar horus-backend-devtool (repo privado o sin acceso)." >&2
  exit 1
fi
bash "$REPO/install.sh"
"#.to_string();

    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut cmd = Command::new("bash");
        cmd.args(["-lc", &script]);
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let st = app2.state::<InstallJob>();
                if let Ok(mut g) = st.0.lock() {
                    g.running = false; g.ok = Some(false); g.code = -1;
                    g.log.push_str(&format!("No se pudo ejecutar instalador: {e}\n"));
                }
                return;
            }
        };

        use std::io::Read;
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        if let Some(out) = child.stdout.take() {
            let tx2 = tx.clone();
            std::thread::spawn(move || {
                let mut r = out; let mut buf = [0u8; 1024];
                loop { match r.read(&mut buf) { Ok(0) | Err(_) => break, Ok(n) => { let _ = tx2.send(String::from_utf8_lossy(&buf[..n]).to_string()); } } }
            });
        }
        if let Some(err) = child.stderr.take() {
            let tx2 = tx.clone();
            std::thread::spawn(move || {
                let mut r = err; let mut buf = [0u8; 1024];
                loop { match r.read(&mut buf) { Ok(0) | Err(_) => break, Ok(n) => { let _ = tx2.send(String::from_utf8_lossy(&buf[..n]).to_string()); } } }
            });
        }
        drop(tx);

        while let Ok(chunk) = rx.recv() {
            update_install_state(&app2, |g| {
                g.log.push_str(&chunk);
                if g.log.len() > 20000 {
                    let cut = g.log.len().saturating_sub(15000);
                    g.log = g.log[cut..].to_string();
                }
            });
        }

        let status = child.wait();
        let (ok, code) = match status {
            Ok(s) => (s.success(), s.code().unwrap_or(-1)),
            Err(_) => (false, -1),
        };
        update_install_state(&app2, |g| {
            g.running = false;
            g.ok = Some(ok);
            g.code = code;
            if ok { g.log.push_str("
[horus-desktop] Instalacion completada.
"); }
            else { g.log.push_str(&format!("
[horus-desktop] Instalacion termino con errores (code {code}).
")); }
        });
    });

    let g = app.state::<InstallJob>().0.lock().map_err(|e| e.to_string())?.clone();
    Ok(g)
}

#[tauri::command]

async fn launch_horus(app: tauri::AppHandle) -> Result<String, String> {

    let port: u16 = 8765;

    let url = format!("http://127.0.0.1:{port}");


    if port_open(port) {

        if let Some(w) = app.get_webview_window("main") {

            let _ = w.eval(&format!("window.location.replace('{url}')"));

        }

        let app2 = app.clone();

        thread::spawn(move || { thread::sleep(Duration::from_secs(4)); inject_update_check(&app2); });

        return Ok(url);

    }


    if let Some(child) = spawn_horus(port) {

        if let Ok(mut guard) = app.state::<HorusBackend>().0.lock() {

            *guard = Some(child);

        }

    }


    let app_handle = app.clone();

    let ok = tauri::async_runtime::spawn_blocking(move || wait_for_port(port, Duration::from_secs(45)))

        .await

        .map_err(|e| e.to_string())?;


    if ok {

        if let Some(w) = app_handle.get_webview_window("main") {

            let _ = w.eval(&format!("window.location.replace('{url}')"));

        }

        let app2 = app_handle.clone();

        thread::spawn(move || { thread::sleep(Duration::from_secs(4)); inject_update_check(&app2); });

        Ok(url)

    } else {

        Err("Horus no respondió en 127.0.0.1:8765. Verifica la instalación (horus web).".into())

    }

}


#[cfg_attr(mobile, tauri::mobile_entry_point)]

pub fn run() {

    tauri::Builder::default()

        .plugin(tauri_plugin_updater::Builder::new().build())

        .plugin(tauri_plugin_process::init())

        .manage(HorusBackend(Mutex::new(None)))
        .manage(InstallJob(Mutex::new(InstallState::default())))

        .setup(|_app| {

            register_desktop_consumer();

            // Wizard (frontend local) decide cuándo lanzar Horus.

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

        .invoke_handler(tauri::generate_handler![list_tools, switch_tool, aws_status, aws_login, get_setup_status, run_cli_install, get_install_log, launch_horus, install_app_update])

        .run(tauri::generate_context!())

        .expect("error while running tauri application");

}

