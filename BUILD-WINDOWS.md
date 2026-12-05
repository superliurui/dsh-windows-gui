# DSH Windows GUI (Tauri) — 构建 .exe 说明

本项目是一个 **Tauri** 桌面客户端，运行在 Windows 上，通过 HTTP/WebSocket 连接 WSL2 里的 DSH Web 后端。空载内存约 60–150 MB（远低于 Electron）。

## 文件清单

```
dsh-windows-gui/
├── src-tauri/
│   ├── Cargo.toml           # Rust 依赖
│   ├── tauri.conf.json      # Tauri 配置
│   └── src/
│       ├── main.rs          # 后端命令（连接 / RPC / 自动提取 WSL URL）
│       └── dsh_client.rs    # DSH HTTP 客户端（Cookie 认证 + Typert RPC）
├── src/
│   └── index.html           # 前端界面（原生 HTML/JS，无需构建工具）
├── dsh-web-url.sh           # WSL 脚本：提取带 token 的 DSH URL（拷到 WSL 里）
├── start-wsl-dsh.ps1        # PowerShell：开机启动 Tauri GUI
└── BUILD-WINDOWS.md         # 本文档
```

## 前提条件（在 Windows 上）

1. **WSL2 已安装**，且有一个发行版（如 `Ubuntu-24.04`），里面已安装 DSH 并能运行 `dsh --profile web --port 3080 --no-open`。
2. **安装 Rust 工具链**：
   - 下载 https://rustup.rs/ 运行 `rustup-init.exe`，选择默认选项。
   - 安装后重新打开 PowerShell/CMD，验证：`cargo --version` `rustc --version`。
3. **安装 Tauri CLI**：
   ```powershell
   cargo install tauri-cli --version 1.6
   ```
4. **系统依赖**（Tauri 编译需要）：
   - Windows 10/11 自带 **WebView2 Runtime**（通常已预装，没有可去微软官网下载安装）。
   - 需要 **C++ 构建工具**：安装 Visual Studio 2022 生成工具，勾选 "使用 C++ 的桌面开发"；或者安装最新 Windows SDK。

## 步骤 1：把 WSL 脚本拷进 WSL 并赋权

在 WSL 终端里执行：

```bash
sudo cp /mnt/<盘符>/path/to/dsh-windows-gui/dsh-web-url.sh /usr/local/bin/dsh-web-url.sh
sudo chmod +x /usr/local/bin/dsh-web-url.sh
```

> 如果你的 Windows 盘符在 WSL 里挂载路径不同，也可以直接在 WSL 里用编辑器把上面脚本内容新建为 `/usr/local/bin/dsh-web-url.sh`。

验证脚本可用：

```bash
/usr/local/bin/dsh-web-url.sh
# 应输出类似：http://localhost:3080/?token=abc123...
```

## 步骤 2：把项目拷到 Windows

把 `dsh-windows-gui/` 整个文件夹拷贝到 Windows 本地路径，例如：

```
C:\Users\你的用户名\dsh-windows-gui\
```

## 步骤 3：在 Windows 上开发运行（调试）

打开 PowerShell，进入项目目录：

```powershell
cd C:\Users\你的用户名\dsh-windows-gui
cargo tauri dev
```

首次会下载 Rust 编译依赖，可能需要几分钟。成功后会弹出一个窗口，程序会自动尝试连接 WSL DSH；若失败，点击“自动连接 WSL”或手动粘贴带 `?token=` 的 URL。

## 步骤 4：构建发布 .exe / .msi

```powershell
cargo tauri build
```

构建产物在：

```
src-tauri/target/release/
├── dsh-windows-gui.exe          # 可执行程序
└── msi/                         # （如配置）Windows 安装包
```

分发时只需把 `dsh-windows-gui.exe` 拷到目标 Windows 机器，双击即可运行（需系统已装 WebView2）。

## 步骤 5：开机自启（可选）

把 `start-wsl-dsh.ps1` 放入 Windows 启动文件夹：

1. `Win + R`，输入 `shell:startup`，回车。
2. 将 `start-wsl-dsh.ps1` 的快捷方式拖入该文件夹。
3. 或直接把编译好的 `.exe` 快捷方式拖入启动文件夹（GUI 内部会自动连 WSL）。

## 使用流程

1. 在 WSL 里确保 DSH Web 在运行（或由 `dsh-web-url.sh` 自动启动）。
2. 打开 Tauri GUI `.exe`。
3. 程序自动从 WSL 提取带 `?token=` 的 URL 并建立会话（Cookie 自动管理）。
4. 在界面里填 Namespace（如 `goals`）、Method（如 `create`）、Args（JSON），点击“调用 RPC”即可与 WSL DSH 交互。

## 常见问题

- **`wsl.exe` 找不到**：确保 WSL 已安装，且 `wsl.exe` 在 Windows PATH 里。
- **WSL 脚本返回空**：先在 WSL 里手动运行 `/usr/local/bin/dsh-web-url.sh` 排查；确认 DSH 日志里有 `?token=` URL。
- **RPC 返回 401**：说明 Cookie 未携带。点击“手动连接”重新粘贴完整的 `?token=` URL，程序会重新获取 Cookie。
- **构建缺少 C++ 依赖**：安装 Visual Studio 生成工具并重启终端后重试 `cargo tauri build`。

## 内存对比（空载）

| 方案 | 约占内存 |
|------|----------|
| Tauri (本程序) | 60–150 MB |
| Electron | 200–500 MB+ |
| 浏览器标签页 | 100–300 MB/标签 |
