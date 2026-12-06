#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;
use tauri::{
    AppHandle, CustomMenuItem, Manager, RunEvent, SystemTray, SystemTrayEvent, SystemTrayMenu,
    SystemTrayMenuItem,
};

const WSL_DISTRO: &str = "Ubuntu-24.04";
const WSL_SCRIPT: &str = "/usr/local/bin/dsh-web-url.sh";
const WSL_PORT: u16 = 3080;

/// 在 WSL 中停止 DSH Web 进程。
fn stop_dsh(distro: &str) {
    let _ = Command::new("wsl.exe")
        .args(["-d", distro, "-e", "bash", "-lc", "pkill -f 'dsh --profile web' || true"])
        .output();
}

/// 确保 WSL 中 DSH Web 正在运行，并返回带 ?token= 的完整 URL。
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

    // 调用脚本提取 URL（最长等 30 秒）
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

/// 导航主窗口到 DSH Web UI（两步：先带 token URL 建 Cookie，再导航干净根路径）。
fn navigate_to_dsh(app: &AppHandle, url: &str) {
    if let Some(win) = app.get_window("main") {
        // 第一步：带 token URL
        let nav = format!("window.location.href = {};", serde_json::json!(url));
        let _ = win.eval(&nav);

        // 第二步：等 cookie 建立后，导航到干净根路径
        std::thread::sleep(std::time::Duration::from_secs(3));
        if let Ok(parsed) = url::Url::parse(url) {
            let clean = format!(
                "{}://{}:{}",
                parsed.scheme(),
                parsed.host_str().unwrap_or("localhost"),
                parsed.port_or_known_default().unwrap_or(80)
            );
            let nav2 = format!("window.location.href = {};", serde_json::json!(clean));
            let _ = win.eval(&nav2);
        }
    }
}

/// 完全重启 WSL 中的 DSH（停止 -> 重新启动 -> 重新导航窗口）。
fn restart_dsh(app: &AppHandle) {
    stop_dsh(WSL_DISTRO);
    std::thread::sleep(std::time::Duration::from_millis(500));
    match fetch_wsl_dsh_url(WSL_DISTRO, WSL_PORT) {
        Ok(url) => navigate_to_dsh(app, &url),
        Err(e) => eprintln!("[dsh-gui] 重启后获取 DSH URL 失败: {}", e),
    }
}

/// 完全退出：停止 DSH 并退出应用
fn quit_app(app: &AppHandle) {
    stop_dsh(WSL_DISTRO);
    app.exit(0);
}

fn main() {
    // 系统托盘菜单：重启 DSH / 退出
    let restart_item = CustomMenuItem::new("restart", "重启 DSH");
    let quit_item = CustomMenuItem::new("quit", "退出");
    let tray_menu = SystemTrayMenu::new()
        .add_item(restart_item)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit_item);

    let tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .system_tray(tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
                "restart" => {
                    let handle = app.handle().clone();
                    tauri::async_runtime::spawn(move || restart_dsh(&handle));
                }
                "quit" => {
                    quit_app(&app);
                }
                _ => {}
            },
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![restart_dsh])
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                std::thread::sleep(std::time::Duration::from_millis(800));
                match fetch_wsl_dsh_url(WSL_DISTRO, WSL_PORT) {
                    Ok(url) => navigate_to_dsh(&handle, &url),
                    Err(e) => eprintln!("[dsh-gui] 自动获取 DSH URL 失败: {}", e),
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_app_handle, event| {
            // 退出时关闭 WSL DSH
            if let RunEvent::Exit = event {
                stop_dsh(WSL_DISTRO);
            }
        });
}

/// 导航主窗口到 DSH Web UI（两步：先带 token URL 建 Cookie，再导航干净根路径）。
fn navigate_to_dsh(app: &AppHandle, url: &str) {
    if let Some(win) = app.get_window("main") {
        // 第一步：带 token URL
        let nav = format!("window.location.href = {};", serde_json::json!(url));
        let _ = win.eval(&nav);

        // 第二步：等 cookie 建立后，导航到干净根路径
        std::thread::sleep(std::time::Duration::from_secs(3));
        if let Ok(parsed) = url::Url::parse(url) {
            let clean = format!(
                "{}://{}:{}",
                parsed.scheme(),
                parsed.host_str().unwrap_or("localhost"),
                parsed.port_or_known_default().unwrap_or(80)
            );
            let nav2 = format!("window.location.href = {};", serde_json::json!(clean));
            let _ = win.eval(&nav2);
        }
    }
}

/// 前端命令：完全重启 WSL 中的 DSH（停止 -> 重新启动 -> 重新导航窗口）。
#[tauri::command]
fn restart_dsh(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn(move || restart_dsh(&app));
    Ok(())
}

/// 在 WSL 中停止 DSH Web 进程。
fn stop_dsh(distro: &str) {
    let _ = Command::new("wsl.exe")
        .args(["-d", distro, "-e", "bash", "-lc", "pkill -f 'dsh --profile web' || true"])
        .output();
}

/// 确保 WSL 中 DSH Web 正在运行，并返回带 ?token= 的完整 URL。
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

    // 调用脚本提取 URL（最长等 30 秒）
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

/// 导航主窗口到 DSH Web UI（两步：先带 token URL 建 Cookie，再导航干净根路径）。
fn navigate_to_dsh(app: &AppHandle, url: &str) {
    if let Some(win) = app.get_window("main") {
        // 第一步：带 token URL
        let nav = format!("window.location.href = {};", serde_json::json!(url));
        let _ = win.eval(&nav);

        // 第二步：等 cookie 建立后，导航到干净根路径
        std::thread::sleep(std::time::Duration::from_secs(3));
        if let Ok(parsed) = url::Url::parse(url) {
            let clean = format!(
                "{}://{}:{}",
                parsed.scheme(),
                parsed.host_str().unwrap_or("localhost"),
                parsed.port_or_known_default().unwrap_or(80)
            );
            let nav2 = format!("window.location.href = {};", serde_json::json!(clean));
            let _ = win.eval(&nav2);
        }
    }
}

/// 前端命令：完全重启 WSL 中的 DSH（停止 -> 重新启动 -> 重新导航窗口）。
#[tauri::command]
fn restart_dsh(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn(move || restart_dsh(&app));
    Ok(())
}

fn main() {
    // 系统托盘菜单：重启 DSH / 退出
    let restart_item = CustomMenuItem::new("restart", "重启 DSH");
    let quit_item = CustomMenuItem::new("quit", "退出");
    let tray_menu = SystemTrayMenu::new()
        .add_item(restart_item)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit_item);

    let tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .system_tray(tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
                "restart" => {
                    let handle = app.handle().clone();
                    tauri::async_runtime::spawn(move || restart_dsh(&handle));
                }
                "quit" => {
                    quit_app(&app);
                }
                _ => {}
            },
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![restart_dsh])
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                std::thread::sleep(std::time::Duration::from_millis(800));
                match fetch_wsl_dsh_url(WSL_DISTRO, WSL_PORT) {
                    Ok(url) => navigate_to_dsh(&handle, &url),
                    Err(e) => eprintln!("[dsh-gui] 自动获取 DSH URL 失败: {}", e),
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_app_handle, event| {
            // 退出时关闭 WSL DSH
            if let RunEvent::Exit = event {
                stop_dsh(WSL_DISTRO);
            }
        });
}
