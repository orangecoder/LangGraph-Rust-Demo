/// 示例4: AI Agent 工作流
/// 
/// 这个示例展示了一个完整的 AI Agent 工作流，包含：
/// - 任务规划
/// - 工具调用
/// - 循环执行
/// - 结果汇总
use anyhow::Result;
use async_trait::async_trait;
use langgraph_examples::{ConditionalEdgeFn, GraphBuilder, GraphState, Node};
use std::sync::Arc;

// 任务接收节点
struct TaskInputNode;

#[async_trait]
impl Node for TaskInputNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("📋 接收任务");
        
        let task = "帮我分析一下今天的天气，然后推荐合适的活动";
        state.set("task", task)?;
        state.set("steps", Vec::<String>::new())?;
        state.set("max_iterations", 5)?;
        state.set("current_iteration", 0)?;
        
        println!("   任务: {}", task);
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "task_input"
    }
}

// 规划节点
struct PlanNode;

#[async_trait]
impl Node for PlanNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🗓️  制定计划");
        
        let _task: String = state.get("task").unwrap_or_default();
        let current_iteration: i32 = state.get("current_iteration").unwrap_or(0);
        
        // 根据任务制定执行步骤
        let plan = vec![
            "调用天气API获取当前天气".to_string(),
            "分析天气数据".to_string(),
            "根据天气推荐活动".to_string(),
        ];
        
        state.set("plan", plan.clone())?;
        state.set("current_iteration", current_iteration + 1)?;
        
        println!("   计划步骤:");
        for (i, step) in plan.iter().enumerate() {
            println!("   {}. {}", i + 1, step);
        }
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "plan"
    }
}

// 工具执行节点
struct ExecuteToolNode;

#[async_trait]
impl Node for ExecuteToolNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🔧 执行工具");
        
        let plan: Vec<String> = state.get("plan").unwrap_or_default();
        let mut steps: Vec<String> = state.get("steps").unwrap_or_default();
        
        // 模拟执行第一个计划步骤
        if let Some(next_step) = plan.first() {
            println!("   执行: {}", next_step);
            
            // 模拟工具调用
            tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
            
            let result = match next_step.as_str() {
                s if s.contains("天气API") => {
                    "✓ 天气数据: 晴天，温度 22°C，湿度 45%".to_string()
                }
                s if s.contains("分析") => {
                    "✓ 分析结果: 天气良好，适合户外活动".to_string()
                }
                s if s.contains("推荐") => {
                    "✓ 推荐活动: 户外跑步、骑行、野餐".to_string()
                }
                _ => "✓ 步骤完成".to_string(),
            };
            
            steps.push(result.clone());
            println!("   {}", result);
            
            // 移除已完成的步骤
            let remaining_plan: Vec<String> = plan.into_iter().skip(1).collect();
            state.set("plan", remaining_plan)?;
            state.set("steps", steps)?;
        }
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "execute_tool"
    }
}

// 检查节点
struct CheckNode;

#[async_trait]
impl Node for CheckNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("✅ 检查进度");
        
        let plan: Vec<String> = state.get("plan").unwrap_or_default();
        let current_iteration: i32 = state.get("current_iteration").unwrap_or(0);
        let max_iterations: i32 = state.get("max_iterations").unwrap_or(5);
        
        let is_complete = plan.is_empty();
        let exceeded_limit = current_iteration >= max_iterations;
        
        if is_complete {
            state.set("status", "completed")?;
            println!("   ✓ 所有步骤已完成");
        } else if exceeded_limit {
            state.set("status", "max_iterations")?;
            println!("   ⚠ 达到最大迭代次数");
        } else {
            state.set("status", "continue")?;
            println!("   → 继续执行 (剩余 {} 步)", plan.len());
        }
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "check"
    }
}

// 总结节点
struct SummaryNode;

#[async_trait]
impl Node for SummaryNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        println!("📊 生成总结");
        
        let steps: Vec<String> = state.get("steps").unwrap_or_default();
        let task: String = state.get("task").unwrap_or_default();
        
        println!("\n========================================");
        println!("🎯 任务: {}", task);
        println!("========================================");
        println!("\n执行步骤:");
        for (i, step) in steps.iter().enumerate() {
            println!("{}. {}", i + 1, step);
        }
        println!("\n✅ 任务完成！");
        println!("========================================");
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "summary"
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("========================================");
    println!("🤖 LangGraph 示例 4: AI Agent 工作流");
    println!("========================================\n");

    // 定义条件路由
    let route_condition: ConditionalEdgeFn = Arc::new(|state: &GraphState| {
        let status: String = state.get("status").unwrap_or_default();
        match status.as_str() {
            "continue" => "execute_tool".to_string(),
            _ => "summary".to_string(),
        }
    });

    // 构建图
    let graph = GraphBuilder::new("agent_workflow")
        .add_node(Arc::new(TaskInputNode))
        .add_node(Arc::new(PlanNode))
        .add_node(Arc::new(ExecuteToolNode))
        .add_node(Arc::new(CheckNode))
        .add_node(Arc::new(SummaryNode))
        .add_edge("task_input", "plan")
        .add_edge("plan", "execute_tool")
        .add_edge("execute_tool", "check")
        .add_conditional_edge("check", route_condition)
        .set_entry_point("task_input")
        .add_end_node("summary")
        .build();

    // 执行图
    let initial_state = GraphState::new();
    println!("开始执行 Agent 工作流...\n");
    let _final_state = graph.execute(initial_state).await?;

    Ok(())
}

