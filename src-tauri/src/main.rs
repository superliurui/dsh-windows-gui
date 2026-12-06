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

/// 在 WSL 中启动 DSH Web 并提取带 ?token= 的 URL。
///
/// 自带逻辑，无需 WSL 内预装任何脚本：通过 `wsl.exe bash -c` 执行内联命令——
/// 若 DSH 未运行则后台启动之，然后轮询 DSH 日志，输出第一条含 token 的完整 URL。
fn fetch_wsl_dsh_url(distro: &str, port: u16) -> Result<String, String> {
    // 保活 WSL 实例，防止 dsh web 随 WSL 回收而消失（与 .bat 一致）
    let _ = Command::new("wsl.exe")
        .args(["-d", distro, "-e", "sleep", "inf"])
        .spawn();

    // 内联 bash 脚本：启动 DSH（若未运行）+ 轮询日志提取 URL
    let inline = format!(
        "LOG=/tmp/dsh-web-gui.log; PORT={port}; \
         if ! pgrep -f 'dsh --profile web' >/dev/null 2>&1; then \
           nohup dsh --profile web --port $PORT --no-open > $LOG 2>&1 & \
         fi; \
         for i in $(seq 1 30); do \
           URL=$(grep -oE 'https?://[^[:space:]]+\\?token=[^[:space:]]+' $LOG 2>/dev/null | head -1); \
           if [ -n \"$URL\" ]; then echo \"$URL\"; exit 0; fi; sleep 1; \
         done; exit 1",
        port = port
    );

    let output = Command::new("wsl.exe")
        .args(["-d", distro, "-e", "bash", "-lc", &inline])
        .output()
        .map_err(|e| format!("wsl.exe 启动失败: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "WSL 未能返回 DSH URL（30 秒内未就绪，请确认 DSH 已安装且端口可用）".to_string()
        } else {
            format!("WSL 执行失败: {}", err)
        });
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if url.is_empty() {
        return Err("WSL 未返回 DSH URL".to_string());
    }
    Ok(url)
}

/// 自动启动/连接 WSL 中的 DSH（无需手动复制 token）
#[command]
async fn auto_connect_wsl(state: State<'_, AppState>) -> Result<ConnectOutput, String> {
    let url = fetch_wsl_dsh_url(WSL_DISTRO, WSL_PORT)?;

    // 在 Tauri 内部建立连接（自动带 Cookie 认证）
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
