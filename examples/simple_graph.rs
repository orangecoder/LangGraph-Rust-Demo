/// 示例1: 简单的线性工作流
/// 
/// 这个示例展示了如何创建一个简单的线性图，包含三个节点：
/// Start -> Process -> End
use anyhow::Result;
use async_trait::async_trait;
use langgraph_examples::{GraphBuilder, GraphState, Node};
use std::sync::Arc;

// 节点1: 开始节点
struct StartNode;

#[async_trait]
impl Node for StartNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🚀 开始节点: 初始化数据");
        state.set("message", "Hello from Start")?;
        state.set("count", 0)?;
        Ok(state)
    }

    fn name(&self) -> &str {
        "start"
    }
}

// 节点2: 处理节点
struct ProcessNode;

#[async_trait]
impl Node for ProcessNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("⚙️  处理节点: 处理数据");
        
        let message: String = state.get("message").unwrap_or_default();
        let count: i32 = state.get("count").unwrap_or(0);
        
        println!("   收到消息: {}", message);
        println!("   当前计数: {}", count);
        
        state.set("message", format!("{} -> Processed", message))?;
        state.set("count", count + 1)?;
        state.set("processed_at", chrono::Utc::now().to_rfc3339())?;
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "process"
    }
}

// 节点3: 结束节点
struct EndNode;

#[async_trait]
impl Node for EndNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        println!("🏁 结束节点: 完成处理");
        
        let message: String = state.get("message").unwrap_or_default();
        let count: i32 = state.get("count").unwrap_or(0);
        
        println!("   最终消息: {}", message);
        println!("   最终计数: {}", count);
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "end"
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("========================================");
    println!("📊 LangGraph 示例 1: 简单线性工作流");
    println!("========================================\n");

    // 构建图
    let graph = GraphBuilder::new("simple_linear_graph")
        .add_node(Arc::new(StartNode))
        .add_node(Arc::new(ProcessNode))
        .add_node(Arc::new(EndNode))
        .add_edge("start", "process")
        .add_edge("process", "end")
        .set_entry_point("start")
        .add_end_node("end")
        .build();

    // 创建初始状态
    let initial_state = GraphState::new();

    // 执行图
    println!("开始执行图...\n");
    let final_state = graph.execute(initial_state).await?;

    // 打印最终结果
    println!("\n========================================");
    println!("📋 最终状态:");
    println!("========================================");
    println!("{}", serde_json::to_string_pretty(&final_state.data)?);

    Ok(())
}

