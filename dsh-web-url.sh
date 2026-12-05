#!/bin/bash
# /usr/local/bin/dsh-web-url.sh  —— 放到 WSL 里，并 chmod +x
# 作用：等待 DSH Web 就绪，打印第一条带 ?token= 的完整 URL（供 Windows Tauri 调用）

set -e

PORT=3080
LOG=/tmp/dsh-web.log
TIMEOUT=30

# 1. 如果 DSH 尚未运行，先启动它（--no-open 不弹浏览器）
if ! pgrep -f "dsh --profile web" > /dev/null 2>&1; then
    nohup dsh --profile web --port "$PORT" --no-open > "$LOG" 2>&1 &
fi

# 2. 等待日志中出现带 token 的 URL（最多 TIMEOUT 秒）
for i in $(seq 1 "$TIMEOUT"); do
    URL=$(grep -oE 'https?://[^[:space:]]+\?token=[^[:space:]]+' "$LOG" 2>/dev/null | head -1)
    if [ -n "$URL" ]; then
        echo "$URL"
        exit 0
    fi
    sleep 1
done

exit 1
