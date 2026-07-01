#!/usr/bin/env bash
# ===========================================
# 装修进度管家 - 生产构建脚本
# 用法: ./scripts/build.sh
# 输出: target/release/zhuangxiu-backend（单二进制）
# ===========================================
set -euo pipefail

cd "$(dirname "$0")/../backend"

echo "🔨 构建 Rust 后端 (release mode)..."
cargo build --release

echo ""
echo "✅ 构建完成！"
echo "   二进制文件: $(pwd)/target/release/zhuangxiu-backend"
echo "   文件大小: $(du -h target/release/zhuangxiu-backend | cut -f1)"
echo ""

# 复制到项目根目录方便部署
cp target/release/zhuangxiu-backend ../zhuangxiu-server
echo "📦 已复制到: $(pwd)/../zhuangxiu-server"
echo ""
echo "部署时只需上传以下文件到服务器："
echo "  - zhuangxiu-server       (主程序)"
echo "  - backend/.env           (配置文件)"
echo "  - backend/data/          (数据库目录)"
echo ""
echo "💡 建议在目标服务器上编译以获得最佳兼容性"
echo "   或在 CI 中为 Linux x86_64 交叉编译"
