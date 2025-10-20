/// 示例5: 图可视化
/// 
/// 这个示例展示如何将图结构导出为 Graphviz DOT 格式
/// 并生成可视化图片
use anyhow::Result;
use async_trait::async_trait;
use langgraph_examples::{ConditionalEdgeFn, GraphBuilder, GraphState, Node};
use std::fs;
use std::sync::Arc;

// 定义一些简单的节点用于演示
struct StartNode;
struct ProcessNode;
struct DecideNode;
struct PathANode;
struct PathBNode;
struct EndNode;

#[async_trait]
impl Node for StartNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        Ok(state)
    }
    fn name(&self) -> &str { "start" }
}

#[async_trait]
impl Node for ProcessNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        Ok(state)
    }
    fn name(&self) -> &str { "process" }
}

#[async_trait]
impl Node for DecideNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        Ok(state)
    }
    fn name(&self) -> &str { "decide" }
}

#[async_trait]
impl Node for PathANode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        Ok(state)
    }
    fn name(&self) -> &str { "path_a" }
}

#[async_trait]
impl Node for PathBNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        Ok(state)
    }
    fn name(&self) -> &str { "path_b" }
}

#[async_trait]
impl Node for EndNode {
    async fn execute(&self, state: GraphState) -> Result<GraphState> {
        Ok(state)
    }
    fn name(&self) -> &str { "end" }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("========================================");
    println!("🎨 LangGraph 示例 5: 图可视化");
    println!("========================================\n");

    // 创建输出目录
    fs::create_dir_all("graphs")?;

    // 示例 1: 简单线性图
    println!("📊 生成示例 1: 简单线性图");
    let simple_graph = GraphBuilder::new("simple_linear_graph")
        .add_node(Arc::new(StartNode))
        .add_node(Arc::new(ProcessNode))
        .add_node(Arc::new(EndNode))
        .add_edge("start", "process")
        .add_edge("process", "end")
        .set_entry_point("start")
        .add_end_node("end")
        .build();

    let dot = simple_graph.to_dot();
    fs::write("graphs/simple_graph.dot", &dot)?;
    println!("   ✅ 已生成: graphs/simple_graph.dot");

    // 示例 2: 条件分支图
    println!("\n📊 生成示例 2: 条件分支图");
    
    let condition: ConditionalEdgeFn = Arc::new(|state: &GraphState| {
        let value: i32 = state.get("value").unwrap_or(0);
        if value >= 50 {
            "path_a".to_string()
        } else {
            "path_b".to_string()
        }
    });

    let conditional_graph = GraphBuilder::new("conditional_graph")
        .add_node(Arc::new(StartNode))
        .add_node(Arc::new(DecideNode))
        .add_node(Arc::new(PathANode))
        .add_node(Arc::new(PathBNode))
        .add_node(Arc::new(EndNode))
        .add_edge("start", "decide")
        .add_conditional_edge("decide", condition)
        .add_edge("path_a", "end")
        .add_edge("path_b", "end")
        .set_entry_point("start")
        .add_end_node("end")
        .build();

    let dot = conditional_graph.to_dot();
    fs::write("graphs/conditional_graph.dot", &dot)?;
    println!("   ✅ 已生成: graphs/conditional_graph.dot");

    // 示例 3: 复杂工作流
    println!("\n📊 生成示例 3: 复杂工作流图");
    
    let complex_condition: ConditionalEdgeFn = Arc::new(|_state: &GraphState| {
        "path_a".to_string()
    });

    let complex_graph = GraphBuilder::new("complex_workflow")
        .add_node(Arc::new(StartNode))
        .add_node(Arc::new(ProcessNode))
        .add_node(Arc::new(DecideNode))
        .add_node(Arc::new(PathANode))
        .add_node(Arc::new(PathBNode))
        .add_node(Arc::new(EndNode))
        .add_edge("start", "process")
        .add_edge("process", "decide")
        .add_conditional_edge("decide", complex_condition)
        .add_edge("path_a", "end")
        .add_edge("path_b", "process") // 循环回 process
        .set_entry_point("start")
        .add_end_node("end")
        .build();

    let dot = complex_graph.to_dot();
    fs::write("graphs/complex_graph.dot", &dot)?;
    println!("   ✅ 已生成: graphs/complex_graph.dot");

    // 打印使用说明
    println!("\n========================================");
    println!("📝 使用说明:");
    println!("========================================");
    println!("\n1️⃣  查看 DOT 文件:");
    println!("   cat graphs/simple_graph.dot");
    
    println!("\n2️⃣  生成 PNG 图片 (需要安装 Graphviz):");
    println!("   dot -Tpng graphs/simple_graph.dot -o graphs/simple_graph.png");
    println!("   dot -Tpng graphs/conditional_graph.dot -o graphs/conditional_graph.png");
    println!("   dot -Tpng graphs/complex_graph.dot -o graphs/complex_graph.png");
    
    println!("\n3️⃣  生成 SVG 图片:");
    println!("   dot -Tsvg graphs/simple_graph.dot -o graphs/simple_graph.svg");
    
    println!("\n4️⃣  生成 PDF:");
    println!("   dot -Tpdf graphs/simple_graph.dot -o graphs/simple_graph.pdf");
    
    println!("\n5️⃣  在线查看 DOT 文件:");
    println!("   访问: https://dreampuf.github.io/GraphvizOnline/");
    println!("   复制 DOT 文件内容，粘贴到网页中即可查看");

    println!("\n📦 安装 Graphviz:");
    println!("   macOS:   brew install graphviz");
    println!("   Ubuntu:  sudo apt-get install graphviz");
    println!("   Windows: choco install graphviz");

    println!("\n🎨 或使用便捷脚本:");
    println!("   ./generate_graph_images.sh");

    println!("\n========================================");
    println!("✅ 所有 DOT 文件已生成在 graphs/ 目录");
    println!("========================================\n");

    Ok(())
}

