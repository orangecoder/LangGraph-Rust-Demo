/// 示例3: 简单聊天机器人工作流
/// 
/// 这个示例展示了一个聊天机器人的典型工作流：
/// Receive -> Understand -> Decide -> (Answer | Search | Clarify) -> Respond
use anyhow::Result;
use async_trait::async_trait;
use langgraph_examples::{ConditionalEdgeFn, GraphBuilder, GraphState, Node};
use std::sync::Arc;

// 接收消息节点
struct ReceiveNode;

#[async_trait]
impl Node for ReceiveNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("📨 接收消息");
        
        // 模拟用户输入
        let user_message = "什么是 Rust 编程语言？";
        state.set("user_message", user_message)?;
        state.set("timestamp", chrono::Utc::now().to_rfc3339())?;
        
        println!("   用户: {}", user_message);
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "receive"
    }
}

// 理解意图节点
struct UnderstandNode;

#[async_trait]
impl Node for UnderstandNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🧠 理解意图");
        
        let message: String = state.get("user_message").unwrap_or_default();
        
        // 简单的意图分类（实际应用中会使用 NLP 模型）
        let intent = if message.contains("什么是") || message.contains("介绍") {
            "definition"
        } else if message.contains("如何") || message.contains("怎么") {
            "how_to"
        } else {
            "general"
        };
        
        state.set("intent", intent)?;
        state.set("confidence", 0.85)?;
        
        println!("   检测到的意图: {}", intent);
        println!("   置信度: 0.85");
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "understand"
    }
}

// 决策节点
struct DecideNode;

#[async_trait]
impl Node for DecideNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🎯 决策");
        
        let intent: String = state.get("intent").unwrap_or_default();
        let confidence: f64 = state.get("confidence").unwrap_or(0.0);
        
        let action = if confidence < 0.5 {
            "clarify"
        } else if intent == "definition" {
            "answer"
        } else {
            "search"
        };
        
        state.set("action", action)?;
        
        println!("   决定的动作: {}", action);
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "decide"
    }
}

// 直接回答节点
struct AnswerNode;

#[async_trait]
impl Node for AnswerNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("💬 生成回答");
        
        let response = "Rust 是一门系统编程语言，专注于安全性、并发性和性能。\
                       它提供了内存安全保证，没有垃圾回收机制，\
                       并且具有现代化的语法和工具链。";
        
        state.set("bot_response", response)?;
        
        println!("   回答已生成");
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "answer"
    }
}

// 搜索节点
struct SearchNode;

#[async_trait]
impl Node for SearchNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("🔍 搜索信息");
        
        // 模拟搜索
        println!("   正在搜索相关信息...");
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        
        let response = "根据搜索结果，这里是相关信息...";
        state.set("bot_response", response)?;
        
        println!("   搜索完成");
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "search"
    }
}

// 请求澄清节点
struct ClarifyNode;

#[async_trait]
impl Node for ClarifyNode {
    async fn execute(&self, mut state: GraphState) -> Result<GraphState> {
        println!("❓ 请求澄清");
        
        let response = "抱歉，我不太理解您的问题。您能更详细地说明一下吗？";
        state.set("bot_response", response)?;
        
        println!("   请求用户澄清");
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "clarify"
    }
}

// 响应节点
struct RespondNode;

#[async_trait]
impl Node for RespondNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        println!("📤 发送响应");
        
        let response: String = state.get("bot_response").unwrap_or_default();
        
        println!("\n========================================");
        println!("🤖 机器人: {}", response);
        println!("========================================");
        
        Ok(state)
    }

    fn name(&self) -> &str {
        "respond"
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("========================================");
    println!("💬 LangGraph 示例 3: 聊天机器人");
    println!("========================================\n");

    // 定义路由条件
    let route_action: ConditionalEdgeFn = Arc::new(|state: &GraphState| {
        let action: String = state.get("action").unwrap_or_default();
        action
    });

    // 构建图
    let graph = GraphBuilder::new("chatbot_graph")
        .add_node(Arc::new(ReceiveNode))
        .add_node(Arc::new(UnderstandNode))
        .add_node(Arc::new(DecideNode))
        .add_node(Arc::new(AnswerNode))
        .add_node(Arc::new(SearchNode))
        .add_node(Arc::new(ClarifyNode))
        .add_node(Arc::new(RespondNode))
        .add_edge("receive", "understand")
        .add_edge("understand", "decide")
        .add_conditional_edge("decide", route_action)
        .add_edge("answer", "respond")
        .add_edge("search", "respond")
        .add_edge("clarify", "respond")
        .set_entry_point("receive")
        .add_end_node("respond")
        .build();

    // 执行图
    let initial_state = GraphState::new();
    println!("开始执行聊天机器人流程...\n");
    let final_state = graph.execute(initial_state).await?;

    println!("\n========================================");
    println!("📊 会话统计:");
    println!("========================================");
    let intent: String = final_state.get("intent").unwrap_or_default();
    let action: String = final_state.get("action").unwrap_or_default();
    println!("意图: {}", intent);
    println!("动作: {}", action);

    Ok(())
}

