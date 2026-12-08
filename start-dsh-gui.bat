@echo off
setlocal
set WSL_DISTRO=Ubuntu-24.04
set GUI_EXE=DSH.Windows.GUI.exe

:: 查找 GUI 程序（桌面 > 同目录 > 用户安装目录 > PATH）
if exist "C:\Users\big\Desktop\%GUI_EXE%" (
    set "GUI_PATH=C:\Users\big\Desktop\%GUI_EXE%"
) else if exist "%~dp0%GUI_EXE%" (
    set "GUI_PATH=%~dp0%GUI_EXE%"
) else if exist "%LOCALAPPDATA%\Programs\dsh-windows-gui\%GUI_EXE%" (
    set "GUI_PATH=%LOCALAPPDATA%\Programs\dsh-windows-gui\%GUI_EXE%"
) else (
    where "%GUI_EXE%" >nul 2>&1 && set "GUI_PATH=%GUI_EXE%"
)

if not defined GUI_PATH (
    echo 未找到 %GUI_EXE%。
    echo 请将此脚本放在同目录下，或安装后放到 "%LOCALAPPDATA%\Programs\dsh-windows-gui\"。
    pause
    exit /b 1
)

:: 1. 保活 WSL 实例，防止 dsh web 随 WSL 回收而消失
start "" /min wsl.exe -d %WSL_DISTRO% -e sleep infinity

:: 2. 等待并提取带 token 的 URL（脚本内部最多等 30 秒）
set "DSH_URL="
for /f "usebackq delims=" %%u in (`wsl.exe -d %WSL_DISTRO% -e /usr/local/bin/dsh-web-url.sh`) do set "DSH_URL=%%u"

:: 3. 启动 GUI 并传入 URL（GUI 会直接使用，无需再次提取）
if defined DSH_URL (
    start "" "%GUI_PATH%" "%DSH_URL%"
) else (
    echo 未能提取 DSH URL，仍尝试启动 GUI（GUI 内部会重试）。
    start "" "%GUI_PATH%"
)

endlocal