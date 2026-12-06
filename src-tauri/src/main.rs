#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;
use tauri::Manager;

const WSL_DISTRO: &str = "Ubuntu-24.04"; // 你的 WSL 发行版名
const WSL_SCRIPT: &str = "/usr/local/bin/dsh-web-url.sh"; // WSL 侧 token 提取脚本
const WSL_PORT: u16 = 3080;

/// 确保 WSL 中 DSH Web 正在运行，并返回带 ?token= 的完整 URL。
///
/// 步骤：
/// 1. 保活 WSL 实例（与 .bat 一致，防止 WSL 回收）。
/// 2. 若 DSH 未运行则后台启动之（`dsh --profile web --port 3080 --no-open`）。
/// 3. 调用你的 `/usr/local/bin/dsh-web-url.sh` 提取带 token 的 URL。
fn fetch_wsl_dsh_url(distro: &str, port: u16) -> Result<String, String> {
    // 保活 WSL 实例
    let _ = Command::new("wsl.exe")
        .args(["-d", distro, "-e", "sleep", "inf"])
        .spawn();

    // 若 DSH 未运行则后台启动（幂等）
    let start = format!(
        "if ! pgrep -f 'dsh --profile web' >/dev/null 2>&1; then \
         nohup dsh --profile web --port {port} --no-open >/tmp/dsh-gui-start.log 2>&1 & fi",
        port = port
    );
    let _ = Command::new("wsl.exe")
        .args(["-d", distro, "-e", "bash", "-lc", &start])
        .output();

    // 调用你已有的脚本提取 URL（最长等 30 秒）
    let output = Command::new("wsl.exe")
        .args(["-d", distro, "-e", WSL_SCRIPT])
        .output()
        .map_err(|e| format!("wsl.exe 启动失败: {}", e))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("WSL 脚本 {} 执行失败（30 秒内未就绪）", WSL_SCRIPT)
        } else {
            format!("WSL 执行失败: {}", err)
        });
    }

    let url = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if url.is_empty() {
        return Err(format!("WSL 脚本 {} 未返回 DSH URL", WSL_SCRIPT));
    }
    Ok(url)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // 稍等窗口就绪
                std::thread::sleep(std::time::Duration::from_millis(800));

                // 先确保 DSH 运行并拿到带 token 的 URL
                let url = match fetch_wsl_dsh_url(WSL_DISTRO, WSL_PORT) {
                    Ok(u) => u,
                    Err(e) => {
                        eprintln!("[dsh-gui] 自动获取 DSH URL 失败: {}", e);
                        return;
                    }
                };

                if let Some(win) = handle.get_window("main") {
                    // 第一步：用 JS 导航到带 token 的完整 URL。
                    // WebView2 跟随 DSH 的 303 重定向并保存 Set-Cookie（与浏览器一致）。
                    let nav = format!(
                        "window.location.href = {};",
                        serde_json::json!(url)
                    );
                    let _ = win.eval(&nav);

                    // 第二步：等 cookie 建立后，导航到干净根路径，DSH 应放行。
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    if let Ok(parsed) = url::Url::parse(&url) {
                        let clean = format!(
                            "{}://{}:{}",
                            parsed.scheme(),
                            parsed.host_str().unwrap_or("localhost"),
                            parsed.port_or_known_default().unwrap_or(80)
                        );
                        let nav2 = format!(
                            "window.location.href = {};",
                            serde_json::json!(clean)
                        );
                        let _ = win.eval(&nav2);
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
