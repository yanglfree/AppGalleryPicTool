#!/bin/bash
# AppGallery 图片处理工具 - 启动脚本
# 通过本地 HTTP 服务器运行，确保下载功能正常

PORT=8090
DIR="$(cd "$(dirname "$0")" && pwd)"

echo "🚀 AppGallery 图片处理工具启动中..."
echo "📂 工具目录: $DIR"
echo "🌐 访问地址: http://localhost:$PORT"
echo "   按 Ctrl+C 停止服务器"
echo ""

# 自动打开浏览器
open "http://localhost:$PORT" 2>/dev/null || true

# 启动 Python HTTP 服务器
cd "$DIR"
python3 -m http.server $PORT
