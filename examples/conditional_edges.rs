/// 示例2: 条件边和分支
/// 
/// 这个示例展示了如何使用条件边来创建分支逻辑：
/// Start -> Check -> (High Path | Low Path) -> End
use anyhow::Result;
use async_trait::async_trait;
use langgraph_examples::{ConditionalEdgeFn, GraphBuilder, GraphState, Node};
use std::sync::Arc;

// 开始节点：接收输入
struct InputNode;

#[async_trait]
impl Node for InputNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("📥 输入节点: 接收数据");
        
        // 模拟接收一个数值
        let value = 75; // 可以改变这个值来测试不同的分支
        state.set("value", value)?;
        
        println!("   接收到的值: {}", value);
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "input"
    }
}

// 检查节点：评估条件
struct CheckNode;

#[async_trait]
impl Node for CheckNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🔍 检查节点: 评估条件");
        
        let value: i32 = state.get("value").unwrap_or(0);
        let threshold = 50;
        
        println!("   值: {}, 阈值: {}", value, threshold);
        
        state.set("threshold", threshold)?;
        state.set("comparison", if value >= threshold { "high" } else { "low" })?;
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "check"
    }
}

// 高值处理节点
struct HighPathNode;

#[async_trait]
impl Node for HighPathNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("⬆️  高值路径: 处理高值情况");
        
        let value: i32 = state.get("value").unwrap_or(0);
        state.set("result", format!("高值处理: {} 是一个高值", value))?;
        state.set("multiplier", 2)?;
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "high_path"
    }
}

// 低值处理节点
struct LowPathNode;

#[async_trait]
impl Node for LowPathNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("⬇️  低值路径: 处理低值情况");
        
        let value: i32 = state.get("value").unwrap_or(0);
        state.set("result", format!("低值处理: {} 是一个低值", value))?;
        state.set("multiplier", 1)?;
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "low_path"
    }
}

// 结束节点
struct FinalNode;

#[async_trait]
impl Node for FinalNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        println!("🏁 最终节点: 汇总结果");
        
        let result: String = state.get("result").unwrap_or_default();
        let multiplier: i32 = state.get("multiplier").unwrap_or(1);
        
        println!("   结果: {}", result);
        println!("   乘数: {}", multiplier);
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "final"
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("========================================");
    println!("🔀 LangGraph 示例 2: 条件边和分支");
    println!("========================================\n");

    // 定义条件函数
    let route_condition: ConditionalEdgeFn = Arc::new(|state: &GraphState| {
        let value: i32 = state.get("value").unwrap_or(0);
        if value >= 50 {
            "high_path".to_string()
        } else {
            "low_path".to_string()
        }
    });

    // 构建图
    let graph = GraphBuilder::new("conditional_graph")
        .add_node(Arc::new(InputNode))
        .add_node(Arc::new(CheckNode))
        .add_node(Arc::new(HighPathNode))
        .add_node(Arc::new(LowPathNode))
        .add_node(Arc::new(FinalNode))
        .add_edge("input", "check")
        .add_conditional_edge("check", route_condition)
        .add_edge("high_path", "final")
        .add_edge("low_path", "final")
        .set_entry_point("input")
        .add_end_node("final")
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

