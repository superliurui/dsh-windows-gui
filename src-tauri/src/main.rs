#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::process::Command;
use tauri::{command, Manager, State};
use tokio::sync::Mutex as TokioMutex;

mod dsh_client;
use dsh_client::DshClient;

/// Tauri 状态：持有一个 DSH HTTP 客户端（含 Cookie Store）
struct AppState {
    dsh: TokioMutex<DshClient>,
}

const WSL_DISTRO: &str = "Ubuntu-24.04"; // 改成你的 WSL 发行版名
const WSL_PORT: u16 = 3080;

// ---------- 命令请求/响应类型 ----------

#[derive(Deserialize)]
struct ConnectInput {
    url: String,
}

#[derive(Serialize)]
struct ConnectOutput {
    ok: bool,
    message: String,
}

#[derive(Deserialize)]
struct RpcInput {
    namespace: String,
    method: String,
    args: String, // 前端传 JSON 字符串
}

#[derive(Serialize)]
struct RpcOutput {
    ok: bool,
    result: Option<Value>,
    error: Option<String>,
}

// ---------- 命令实现 ----------

/// 手动输入 DSH 认证 URL（带 ?token=）并连接
#[command]
async fn connect_dsh(state: State<'_, AppState>, input: ConnectInput) -> Result<ConnectOutput, String> {
    let mut dsh = state.dsh.lock().await;
    dsh.connect(&input.url).await?;
    Ok(ConnectOutput {
        ok: true,
        message: format!("已连接并认证: {}", dsh.base_url()),
    })
}

/// 调用 DSH Typert RPC（同步）
#[command]
async fn rpc_call(state: State<'_, AppState>, input: RpcInput) -> Result<RpcOutput, String> {
    let dsh = state.dsh.lock().await;
    let args: Value = serde_json::from_str(&input.args).unwrap_or(Value::Null);
    match dsh.rpc(&input.namespace, &input.method, args).await {
        Ok(v) => Ok(RpcOutput { ok: true, result: Some(v), error: None }),
        Err(e) => Ok(RpcOutput { ok: false, result: None, error: Some(e) }),
    }
}

/// 自动从 WSL 提取 DSH URL 并连接（无需手动复制 token）
#[command]
async fn auto_connect_wsl(state: State<'_, AppState>) -> Result<ConnectOutput, String> {
    // 1. 保活 WSL 实例（防止 WSL 回收导致 dsh web 消失）
    let _ = Command::new("wsl.exe")
        .args(["-d", WSL_DISTRO, "-e", "sleep", "inf"])
        .spawn();

    // 2. 调用 WSL 脚本提取带 token 的完整 URL
    let output = Command::new("wsl.exe")
        .args(["-d", WSL_DISTRO, "-e", "/usr/local/bin/dsh-web-url.sh"])
        .output()
        .map_err(|e| format!("wsl.exe 启动失败: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("WSL 脚本执行失败: {}", err));
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if url.is_empty() {
        return Err(
            "WSL 未返回 DSH URL，请先在 WSL 中运行 /usr/local/bin/dsh-web-url.sh".to_string(),
        );
    }

    // 3. 在 Tauri 内部建立连接（自动带 Cookie 认证）
    let mut dsh = state.dsh.lock().await;
    dsh.connect(&url).await?;

    Ok(ConnectOutput {
        ok: true,
        message: format!("自动连接成功: {}", url),
    })
}

// ---------- Tauri 入口 ----------

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            dsh: TokioMutex::new(DshClient::new()),
        })
        .invoke_handler(tauri::generate_handler![
            connect_dsh,
            rpc_call,
            auto_connect_wsl
        ])
        // 窗口创建后自动尝试连接 WSL DSH（失败不致命，前端仍可手动连接）
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // 稍等窗口就绪
                let _ = tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                let state = handle.state::<AppState>();
                if let Err(e) = auto_connect_wsl(state).await {
                    eprintln!("[dsh-gui] 自动连接 WSL 失败: {}", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
