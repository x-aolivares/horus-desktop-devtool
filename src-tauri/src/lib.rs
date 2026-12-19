use serde::Serialize;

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

/// MVP mock: en real esto leería ~/.odin/state + ~/.odin/tools.
#[tauri::command]
fn list_tools() -> Vec<Tool> {
    vec![
        Tool { id: "java".into(), name: "Java".into(), active: Some("25.0.1".into()), status: "ok".into() },
        Tool { id: "python".into(), name: "Python".into(), active: Some("3.14.3".into()), status: "ok".into() },
        Tool { id: "node".into(), name: "Node".into(), active: Some("24.15.0".into()), status: "ok".into() },
    ]
}

/// MVP mock: en real ejecutaría `odin switch <tool>:<version>`.
#[tauri::command]
fn switch_tool(id: String, version: String) -> String {
    format!("switched {id} -> {version} (mock)")
}

/// MVP mock: en real usaría AWS SDK Rust o `aws` CLI/SSO.
#[tauri::command]
fn aws_status() -> AwsStatus {
    AwsStatus {
        state: "expired".into(),
        profile: "horus-dev".into(),
        account: "111111111111".into(),
        expires: "2026-12-19 08:10:00".into(),
    }
}

/// MVP mock: en real dispararía login SSO.
#[tauri::command]
fn aws_login() -> String {
    "sso login started (mock)".into()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![list_tools, switch_tool, aws_status, aws_login])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
