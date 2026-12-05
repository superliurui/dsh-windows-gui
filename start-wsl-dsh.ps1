# start-wsl-dsh.ps1 —— Windows PowerShell：开机/手动启动 Tauri GUI（GUI 内部自动连 WSL DSH）
param(
    [string]$Distro = "Ubuntu-24.04",
    [string]$GuiExe = "$env:USERPROFILE\AppData\Local\Programs\dsh-windows-gui\dsh-windows-gui.exe"
)

Write-Host "保活 WSL 实例 ($Distro) ..." -ForegroundColor Cyan
start "" /min wsl.exe -d $Distro -e sleep inf

Write-Host "启动 DSH Windows GUI ..." -ForegroundColor Cyan
if (Test-Path $GuiExe) {
    start "" $GuiExe
} else {
    Write-Warning "未找到 Tauri GUI: $GuiExe"
    Write-Host "请先按 BUILD-WINDOWS.md 编译出 .exe，或手动运行 `cargo tauri dev`"
    pause
}
