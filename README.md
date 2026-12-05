# DSH Windows GUI

Windows 桌面客户端，用于连接运行在 **WSL2** 中的 [DeepSeek Harness (DSH)](https://github.com/deepseek-ai/deepseek-harness) Web 后端。

基于 **[Tauri](https://tauri.app/)** 构建，空载内存仅 **60–150 MB**，远低于 Electron（200–500 MB+）。通过 HTTP + WebSocket 与 WSL 中的 DSH 交互，支持创建目标、调用 Typert RPC、接收流式回复等。

> ⚠️ 本 GUI **不在 Windows 上重新跑 DSH**，而是作为远程前端客户端，WSL 里继续运行 DSH 后端，两者通过 `localhost` 端口转发通信。

---

## 功能特点

| 特性 | 说明 |
|------|------|
| **轻量原生** | Tauri + WebView2，无 Chromium 内嵌，空载 60–150 MB |
| **WSL 集成** | 自动从 WSL 提取带 `?token=` 的 DSH 认证 URL，无需手动复制粘贴 |
| **Typert RPC 调用** | 调用 `/api/<namespace>/<method>`（如 `goals/create`），支持 JSON Args |
| **Cookie 认证** | 自动完成 DSH 首页认证，后续请求自动携带 Session Cookie |
| **开机自启** | 支持通过 PowerShell 脚本加入 Windows 启动文件夹 |
| **GitHub Actions 自动构建** | 推送 Tag `v*` 自动打包 `.exe` 与 `.msi` 并创建 Release |

---

## 快速开始

### 第一步：在 WSL 中启动 DSH

确保 WSL2 已安装并有一个发行版（如 `Ubuntu-24.04`），DSH 已安装并可运行。

在 WSL 终端执行：

```bash
# 启动 DSH Web 后端（不打开浏览器）
dsh --profile web --port 3080 --no-open
```

DSH 启动时会打印一行类似：

```
dsh web: http://127.0.0.1:3080/?token=abc123def456
```

**或** 使用本项目提供的辅助脚本（自动等待并提取 URL）：

```bash
# 先将脚本拷进 WSL 并赋权
sudo cp dsh-web-url.sh /usr/local/bin/dsh-web-url.sh
sudo chmod +x /usr/local/bin/dsh-web-url.sh

# 运行脚本，输出带 token 的完整 URL
/usr/local/bin/dsh-web-url.sh
# 输出示例：http://localhost:3080/?token=abc123...
```

### 第二步：在 Windows 上安装 GUI

#### 方案 A：下载 Release（推荐）

前往 GitHub 仓库的 **[Releases](https://github.com/<你的用户名>/dsh-windows-gui/releases)** 页面，下载最新的 `dsh-windows-gui.exe`（免安装）或 `.msi` 安装包。

#### 方案 B：自行编译

见 [构建说明](#构建说明)。

### 第三步：运行并连接

1. 双击运行 `dsh-windows-gui.exe`。
2. 窗口打开后，程序会**自动尝试从 WSL 提取 DSH URL** 并建立连接。
3. 如自动连接失败，点击 **“自动连接 WSL”**；或手动粘贴 WSL 中 DSH 打印的完整 URL（含 `?token=`）后点击 **“手动连接”**。
4. 在界面内填写：
   - **Namespace**：如 `goals`
   - **Method**：如 `create`
   - **Args (JSON)**：如 `{"request": {"objective": "你好，DSH"}}`
5. 点击 **“调用 RPC”**，查看返回结果。

---

## 项目结构

```
dsh-windows-gui/
├── .github/workflows/build-windows.yml   # GitHub Actions：自动构建 .exe/.msi
├── .gitignore                            # 忽略构建产物
├── README.md                             # 本文件
├── BUILD-WINDOWS.md                      # Windows 本地详细构建步骤
├── dsh-web-url.sh                        # WSL 脚本：提取带 ?token= 的 DSH URL（拷到 WSL）
├── start-wsl-dsh.ps1                     # PowerShell：启动 Tauri GUI（可加入开机自启）
├── src/
│   └── index.html                        # 前端界面（原生 HTML/JS）
└── src-tauri/
    ├── Cargo.toml                        # Rust 依赖
    ├── tauri.conf.json                   # Tauri 配置
    └── src/
        ├── main.rs                       # 后端命令（连接 / RPC / 自动提取 WSL URL）
        └── dsh_client.rs                 # DSH HTTP 客户端（Cookie 认证 + Typert RPC）
```

---

## 截图占位

将截图放入 `assets/screenshots/` 目录，然后取消下面图片的注释：

<!--
```markdown
## 界面预览

### 连接页面
![连接页面](assets/screenshots/connect.png)

### RPC 调用页面
![RPC 调用](assets/screenshots/rpc.png)
```
-->

---

## 构建说明

### 前提条件（Windows）

1. **Rust 工具链**：https://rustup.rs/ 安装后重启终端，验证 `cargo --version` `rustc --version`。
2. **Tauri CLI**：`cargo install tauri-cli --version 1.6`
3. **WebView2 Runtime**：Windows 10/11 通常已预装，没有可去微软官网下载。
4. **C++ 构建工具**：Visual Studio 2022 生成工具，勾选“使用 C++ 的桌面开发”。

### 编译命令

```powershell
# 进入项目目录
cd C:\path\to\dsh-windows-gui

# 调试运行
cargo tauri dev

# 构建发布版本（生成 .exe 和 .msi）
cargo tauri build --release
```

构建产物位于 `src-tauri/target/release/`：
- `dsh-windows-gui.exe` — 免安装可执行程序
- `bundle/msi/*.msi` — Windows 安装包

### GitHub Actions 自动构建

推送 Git Tag 时会自动触发构建并创建 Release：

```bash
git tag v0.1.0
git push origin v0.1.0
```

完成后，GitHub 仓库的 **Releases** 页面会出现自动构建的附件，**Actions** 选项卡可下载 Artifact。

更多细节见 [BUILD-WINDOWS.md](./BUILD-WINDOWS.md)。

---

## 使用示例

### 创建一个 DSH 目标

| 字段 | 值 |
|------|-----|
| Namespace | `goals` |
| Method | `create` |
| Args | `{"request": {"objective": "分析胃癌 PSRG 预后模型数据"}}` |

点击“调用 RPC”后，DSH 后端会返回创建结果（包含目标 ID 等信息）。

### 常用 Namespace 参考

DSH 暴露的常用命名空间包括（随 DSH 版本可能变化）：

- `goals` — 目标管理（`create`、`current` 等）
- `session` — 会话控制
- `agent` — 代理管理
- `tool` — 工具调用

具体可用方法请参考 DSH 官方文档或通过浏览器开发者工具抓取 Web GUI 的 `/api/...` 请求。

---

## 常见问题

### Q1：打开 GUI 提示“认证失败”或“401”

DSH Web 首次访问**必须**使用完整的 `?token=` URL，浏览器才会拿到 Session Cookie。GUI 内部会先访问 `/?token=xxx` 获取 Cookie，后续 RPC 请求自动带 Cookie。

**解决方法**：点击“手动连接”，粘贴 WSL 中 DSH 打印的完整 URL（含 `?token=`），重新连接。

### Q2：自动连接 WSL 失败

- 确认 WSL 发行版名与 `src-tauri/src/main.rs` 中的 `WSL_DISTRO` 一致（默认 `Ubuntu-24.04`）。
- 确认 `/usr/local/bin/dsh-web-url.sh` 已在 WSL 里放置并赋权。
- 确认 DSH 在 WSL 中正在运行（端口 3080）。

### Q3：构建时报错缺少 C++ 依赖

安装 Visual Studio 2022 生成工具（包含 Windows SDK 和 C++ 工具），重启终端后重试 `cargo tauri build`。

### Q4：内存占用多少？

Tauri 在 Windows 上只占用一份系统 WebView2，空载通常 **60–150 MB**，远低于 Electron（200–500 MB+）和单个浏览器标签页。

---

## 许可证

MIT License。详见 [LICENSE](LICENSE)（如未添加可自行补充）。

---

## 致谢

- [Tauri](https://tauri.app/) — 轻量级桌面应用框架
- [DeepSeek Harness (DSH)](https://github.com/deepseek-ai/deepseek-harness) — 后端 Agent 调度平台
- [Cordis](https://github.com/deepseek-ai/cordis) — DSH 底层上下文系统

---

> 如有问题，欢迎在 GitHub 仓库提交 [Issue](https://github.com/<你的用户名>/dsh-windows-gui/issues)。
