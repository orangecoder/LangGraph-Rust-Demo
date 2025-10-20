#!/bin/bash

# 生成所有图的可视化图片
# 需要先安装 Graphviz: brew install graphviz

echo "========================================"
echo "🎨 生成 LangGraph 可视化图片"
echo "========================================"
echo ""

# 检查 dot 命令是否存在
if ! command -v dot &> /dev/null
then
    echo "❌ 错误: 未找到 dot 命令"
    echo ""
    echo "请先安装 Graphviz:"
    echo "  macOS:   brew install graphviz"
    echo "  Ubuntu:  sudo apt-get install graphviz"
    echo "  Windows: choco install graphviz"
    echo ""
    exit 1
fi

echo "✅ 检测到 Graphviz"
echo ""

# 首先运行可视化示例生成 DOT 文件
echo "1️⃣  生成 DOT 文件..."
cargo run --example visualize_graphs --quiet

echo ""
echo "2️⃣  转换为图片..."
echo ""

# 检查 graphs 目录是否存在
if [ ! -d "graphs" ]; then
    echo "❌ 错误: graphs/ 目录不存在"
    echo "请先运行: cargo run --example visualize_graphs"
    exit 1
fi

# 转换所有 .dot 文件为 PNG
for dotfile in graphs/*.dot; do
    if [ -f "$dotfile" ]; then
        basename=$(basename "$dotfile" .dot)
        
        # 生成 PNG
        echo "   🖼️  生成 ${basename}.png"
        dot -Tpng "$dotfile" -o "graphs/${basename}.png"
        
        # 生成 SVG
        echo "   🖼️  生成 ${basename}.svg"
        dot -Tsvg "$dotfile" -o "graphs/${basename}.svg"
    fi
done

echo ""
echo "========================================"
echo "✅ 完成！生成的文件："
echo "========================================"
ls -lh graphs/*.png graphs/*.svg 2>/dev/null | awk '{print "   " $9 " (" $5 ")"}'

echo ""
echo "📂 查看生成的图片："
echo "   open graphs/              # macOS"
echo "   xdg-open graphs/          # Linux"
echo "   explorer graphs\\         # Windows"
echo ""
echo "🌐 在线查看 DOT 文件："
echo "   https://dreampuf.github.io/GraphvizOnline/"
echo ""

