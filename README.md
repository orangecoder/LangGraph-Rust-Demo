# LangGraph Rust 示例集合

这个项目包含了多个 LangGraph 的 Rust 实现示例，展示了如何使用图结构来构建复杂的工作流和 AI Agent。

## 📚 示例列表

### 1. 简单线性工作流 (`simple_graph.rs`)
展示了最基础的图结构，包含三个顺序执行的节点。

**流程**: Start → Process → End

**运行**:
```bash
cargo run --example simple_graph
```

**输出**:
```
========================================
📊 LangGraph 示例 1: 简单线性工作流
========================================

开始执行图...

📍 执行节点: start
🚀 开始节点: 初始化数据
📍 执行节点: process
⚙️  处理节点: 处理数据
   收到消息: Hello from Start
   当前计数: 0
📍 执行节点: end
🏁 结束节点: 完成处理
   最终消息: Hello from Start -> Processed
   最终计数: 1
✅ 到达结束节点: end

========================================
📋 最终状态:
========================================
{
  "count": 1,
  "processed_at": "2025-10-20T07:38:39.896657+00:00",
  "message": "Hello from Start -> Processed"
}
```

**特点**:
- 线性执行流程
- 状态传递
- 基本的节点实现

---

### 2. 条件边和分支 (`conditional_edges.rs`)
展示了如何使用条件边来实现分支逻辑。

**流程**: Input → Check → (High Path | Low Path) → Final

**运行**:
```bash
cargo run --example conditional_edges
```

**输出**:
```
========================================
🔀 LangGraph 示例 2: 条件边和分支
========================================

开始执行图...

📍 执行节点: input
📥 输入节点: 接收数据
   接收到的值: 75
📍 执行节点: check
🔍 检查节点: 评估条件
   值: 75, 阈值: 50
📍 执行节点: high_path
⬆️  高值路径: 处理高值情况
📍 执行节点: final
🏁 最终节点: 汇总结果
   结果: 高值处理: 75 是一个高值
   乘数: 2
✅ 到达结束节点: final

========================================
📋 最终状态:
========================================
{
  "result": "高值处理: 75 是一个高值",
  "comparison": "high",
  "multiplier": 2,
  "value": 75,
  "threshold": 50
}
```

**特点**:
- 条件判断
- 动态路由
- 多路径汇聚

---

### 3. 聊天机器人 (`chatbot.rs`)
实现了一个完整的聊天机器人工作流，包含意图识别和多种响应策略。

**流程**: Receive → Understand → Decide → (Answer | Search | Clarify) → Respond

**运行**:
```bash
cargo run --example chatbot
```

**输出**:
```
========================================
💬 LangGraph 示例 3: 聊天机器人
========================================

开始执行聊天机器人流程...

📍 执行节点: receive
📨 接收消息
   用户: 什么是 Rust 编程语言？
📍 执行节点: understand
🧠 理解意图
   检测到的意图: definition
   置信度: 0.85
📍 执行节点: decide
🎯 决策
   决定的动作: answer
📍 执行节点: answer
💬 生成回答
   回答已生成
📍 执行节点: respond
📤 发送响应

========================================
🤖 机器人: Rust 是一门系统编程语言，专注于安全性、并发性和性能。
它提供了内存安全保证，没有垃圾回收机制，并且具有现代化的语法和工具链。
========================================

========================================
📊 会话统计:
========================================
意图: definition
动作: answer
```

**特点**:
- 自然语言理解
- 意图分类
- 多策略响应
- 实际应用场景

---

### 4. AI Agent 工作流 (`agent_workflow.rs`)
展示了一个完整的 AI Agent，包含任务规划、工具调用和循环执行。

**流程**: Task Input → Plan → Execute Tool → Check → (继续 | Summary)

**运行**:
```bash
cargo run --example agent_workflow
```

**输出**:
```
========================================
🤖 LangGraph 示例 4: AI Agent 工作流
========================================

开始执行 Agent 工作流...

📍 执行节点: task_input
📋 接收任务
   任务: 帮我分析一下今天的天气，然后推荐合适的活动
📍 执行节点: plan
🗓️  制定计划
   计划步骤:
   1. 调用天气API获取当前天气
   2. 分析天气数据
   3. 根据天气推荐活动
📍 执行节点: execute_tool
🔧 执行工具
   执行: 调用天气API获取当前天气
   ✓ 天气数据: 晴天，温度 22°C，湿度 45%
📍 执行节点: check
✅ 检查进度
   → 继续执行 (剩余 2 步)
📍 执行节点: execute_tool
🔧 执行工具
   执行: 分析天气数据
   ✓ 分析结果: 天气良好，适合户外活动
📍 执行节点: check
✅ 检查进度
   → 继续执行 (剩余 1 步)
📍 执行节点: execute_tool
🔧 执行工具
   执行: 根据天气推荐活动
   ✓ 推荐活动: 户外跑步、骑行、野餐
📍 执行节点: check
✅ 检查进度
   ✓ 所有步骤已完成
📍 执行节点: summary
📊 生成总结

========================================
🎯 任务: 帮我分析一下今天的天气，然后推荐合适的活动
========================================

执行步骤:
1. ✓ 天气数据: 晴天，温度 22°C，湿度 45%
2. ✓ 分析结果: 天气良好，适合户外活动
3. ✓ 推荐活动: 户外跑步、骑行、野餐

✅ 任务完成！
========================================
```

**特点**:
- 任务规划
- 循环执行
- 工具调用
- 进度检查
- 结果汇总

---

## 🚀 快速开始

1. **安装依赖**:
```bash
cargo build
```

2. **运行示例**:
```bash
# 运行简单图示例
cargo run --example simple_graph

# 运行条件边示例
cargo run --example conditional_edges

# 运行聊天机器人示例
cargo run --example chatbot

# 运行 Agent 工作流示例
cargo run --example agent_workflow
```

3. **运行所有示例**:
```bash
./run_all_examples.sh
```

---

## 🏗️ 核心概念

### GraphState
状态对象，在节点之间传递数据：
```rust
let mut state = GraphState::new();
state.set("key", value)?;
let value: Type = state.get("key").unwrap();
```

### Node
节点是图中的执行单元：
```rust
#[async_trait]
impl Node for MyNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        // 处理逻辑
        Ok(state)
    }
    
    fn name(&self) -> &str {
        "my_node"
    }
}
```

### Edge
边定义了节点之间的连接：

**直接边**:
```rust
graph.add_edge("node1", "node2");
```

**条件边**:
```rust
let condition: ConditionalEdgeFn = Arc::new(|state: &GraphState| {
    if some_condition(state) {
        "path1".to_string()
    } else {
        "path2".to_string()
    }
});
graph.add_conditional_edge("decision_node", condition);
```

### Graph
图是由节点和边组成的工作流：
```rust
let graph = GraphBuilder::new("my_graph")
    .add_node(Arc::new(Node1))
    .add_node(Arc::new(Node2))
    .add_edge("node1", "node2")
    .set_entry_point("node1")
    .add_end_node("node2")
    .build();

let result = graph.execute(initial_state).await?;
```

---

## 📖 示例对比

| 示例 | 复杂度 | 条件边 | 循环 | 适用场景 |
|------|--------|--------|------|----------|
| simple_graph | ⭐ | ❌ | ❌ | 学习基础概念 |
| conditional_edges | ⭐⭐ | ✅ | ❌ | 分支决策 |
| chatbot | ⭐⭐⭐ | ✅ | ❌ | 对话系统 |
| agent_workflow | ⭐⭐⭐⭐ | ✅ | ✅ | AI Agent |

---

## 🎯 应用场景

- **工作流引擎**: 自动化业务流程
- **AI Agent**: 智能代理和助手
- **聊天机器人**: 对话系统
- **数据处理管道**: ETL 流程
- **决策系统**: 规则引擎
- **状态机**: 复杂状态管理

---

## 🎨 可视化

项目支持将工作流图导出为 Graphviz DOT 格式！

### 快速使用

```bash
# 生成可视化示例
cargo run --example visualize_graphs

# 查看生成的 DOT 文件
cat graphs/simple_graph.dot

# 转换为图片（需要安装 Graphviz）
dot -Tpng graphs/simple_graph.dot -o graphs/simple_graph.png

# 或使用便捷脚本
./visualize_all_examples.sh
```

### 在代码中使用

```rust
let graph = GraphBuilder::new("my_graph")
    .add_node(Arc::new(MyNode))
    .build();

// 生成 DOT 格式
let dot = graph.to_dot();
std::fs::write("graph.dot", dot)?;
```

### 在线查看

如果没有安装 Graphviz，可以使用在线工具：
- https://dreampuf.github.io/GraphvizOnline/
- https://edotor.net/

---

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！