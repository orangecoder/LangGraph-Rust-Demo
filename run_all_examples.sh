#!/bin/bash

# 运行所有 LangGraph 示例的脚本

echo "========================================"
echo "🚀 运行所有 LangGraph 示例"
echo "========================================"
echo ""

# 颜色定义
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 示例列表
examples=("simple_graph" "conditional_edges" "chatbot" "agent_workflow")

for example in "${examples[@]}"
do
    echo -e "${BLUE}========================================${NC}"
    echo -e "${GREEN}运行示例: $example${NC}"
    echo -e "${BLUE}========================================${NC}"
    echo ""
    
    cargo run --example "$example"
    
    echo ""
    echo "按 Enter 继续下一个示例..."
    read -r
    echo ""
done

echo -e "${GREEN}✅ 所有示例运行完成！${NC}"

