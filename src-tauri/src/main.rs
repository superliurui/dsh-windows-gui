#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;
use tauri::Manager;

const WSL_DISTRO: &str = "Ubuntu-24.04"; // 你的 WSL 发行版名
const WSL_SCRIPT: &str = "/usr/local/bin/dsh-web-url.sh"; // WSL 侧 token 提取脚本

/// 调用 WSL 里的 dsh-web-url.sh 提取带 ?token= 的 DSH URL。
///
/// 与你开机启动用的 .bat 脚本完全一致：`wsl.exe -d <distro> -e /usr/local/bin/dsh-web-url.sh`。
fn fetch_wsl_dsh_url(distro: &str) -> Result<String, String> {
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
        // 窗口创建后自动尝试获取 DSH URL 并导航
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // 稍等窗口就绪
                std::thread::sleep(std::time::Duration::from_millis(800));
                match fetch_wsl_dsh_url(WSL_DISTRO) {
                    Ok(url) => {
                        if let Some(win) = handle.get_window("main") {
                            let _ = win.eval(&format!(
                                "window.location.href = {}",
                                serde_json::json!(url)
                            ));
                        }
                    }
                    Err(e) => {
                        eprintln!("[dsh-gui] 自动获取 DSH URL 失败: {}", e);
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
