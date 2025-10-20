use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// 状态定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphState {
    pub data: HashMap<String, serde_json::Value>,
}

impl GraphState {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
        self.data
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    pub fn set<T: Serialize>(&mut self, key: &str, value: T) -> Result<()> {
        let json_value = serde_json::to_value(value)?;
        self.data.insert(key.to_string(), json_value);
        Ok(())
    }
}

impl Default for GraphState {
    fn default() -> Self {
        Self::new()
    }
}

/// 节点 trait
#[async_trait]
pub trait Node: Send + Sync {
    async fn execute(&self, state: GraphState) -> Result<GraphState>;
    fn name(&self) -> &str;
}

/// 条件边函数类型
pub type ConditionalEdgeFn =
    Arc<dyn Fn(&GraphState) -> String + Send + Sync>;

/// 边类型
#[derive(Clone)]
pub enum Edge {
    Direct(String),                    // 直接边
    Conditional(ConditionalEdgeFn),    // 条件边
}

/// 图定义
pub struct Graph {
    pub name: String,
    pub nodes: HashMap<String, Arc<dyn Node>>,
    pub edges: HashMap<String, Edge>,
    pub entry_point: Option<String>,
    pub end_nodes: Vec<String>,
}

impl Graph {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            nodes: HashMap::new(),
            edges: HashMap::new(),
            entry_point: None,
            end_nodes: Vec::new(),
        }
    }

    /// 添加节点
    pub fn add_node(&mut self, node: Arc<dyn Node>) {
        let name = node.name().to_string();
        self.nodes.insert(name, node);
    }

    /// 添加直接边
    pub fn add_edge(&mut self, from: impl Into<String>, to: impl Into<String>) {
        self.edges
            .insert(from.into(), Edge::Direct(to.into()));
    }

    /// 添加条件边
    pub fn add_conditional_edge(
        &mut self,
        from: impl Into<String>,
        condition: ConditionalEdgeFn,
    ) {
        self.edges
            .insert(from.into(), Edge::Conditional(condition));
    }

    /// 设置入口点
    pub fn set_entry_point(&mut self, node: impl Into<String>) {
        self.entry_point = Some(node.into());
    }

    /// 添加结束节点
    pub fn add_end_node(&mut self, node: impl Into<String>) {
        self.end_nodes.push(node.into());
    }

    /// 执行图
    pub async fn execute(&self, initial_state: GraphState) -> Result<GraphState> {
        let mut state = initial_state;
        let mut current_node = self
            .entry_point
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No entry point set"))?
            .clone();

        loop {
            println!("📍 执行节点: {}", current_node);

            // 执行当前节点
            let node = self
                .nodes
                .get(&current_node)
                .ok_or_else(|| anyhow::anyhow!("Node not found: {}", current_node))?;

            state = node.execute(state).await?;

            // 检查是否是结束节点
            if self.end_nodes.contains(&current_node) {
                println!("✅ 到达结束节点: {}", current_node);
                break;
            }

            // 获取下一个节点
            let edge = self
                .edges
                .get(&current_node)
                .ok_or_else(|| anyhow::anyhow!("No edge from node: {}", current_node))?;

            current_node = match edge {
                Edge::Direct(next) => next.clone(),
                Edge::Conditional(condition) => condition(&state),
            };
        }

        Ok(state)
    }

    /// 生成 Graphviz DOT 格式
    /// 
    /// 返回一个可以用 graphviz 渲染的 DOT 格式字符串
    /// 
    /// # 示例
    /// 
    /// ```
    /// let dot = graph.to_dot();
    /// std::fs::write("graph.dot", dot)?;
    /// // 然后运行: dot -Tpng graph.dot -o graph.png
    /// ```
    pub fn to_dot(&self) -> String {
        let mut dot = String::new();
        
        // 图的开始
        dot.push_str(&format!("digraph {} {{\n", self.name.replace(' ', "_")));
        dot.push_str("    rankdir=TB;\n");
        dot.push_str("    node [shape=box, style=rounded, fontname=\"Arial\"];\n");
        dot.push_str("    edge [fontname=\"Arial\"];\n\n");
        
        // 收集所有在边中出现的节点（包括目标节点）
        let mut all_node_names: std::collections::HashSet<String> = 
            self.nodes.keys().cloned().collect();
        
        // 添加边中引用但可能不在 nodes 中的节点
        for edge in self.edges.values() {
            match edge {
                Edge::Direct(to) => {
                    all_node_names.insert(to.clone());
                }
                Edge::Conditional(_) => {
                    // 条件边在运行时才能确定目标，暂时无法静态分析
                }
            }
        }
        
        // 定义节点样式
        for node_name in &all_node_names {
            let style = "filled";
            let mut color = "lightblue";
            let mut shape = "box";
            
            // 入口节点
            if self.entry_point.as_ref() == Some(node_name) {
                color = "lightgreen";
                shape = "ellipse";
            }
            
            // 结束节点
            if self.end_nodes.contains(node_name) {
                color = "lightcoral";
                shape = "doubleoctagon";
            }
            
            dot.push_str(&format!(
                "    \"{}\" [label=\"{}\", fillcolor=\"{}\", style=\"{}\", shape=\"{}\"];\n",
                node_name, node_name, color, style, shape
            ));
        }
        
        dot.push_str("\n");
        
        // 添加边
        for (from, edge) in &self.edges {
            match edge {
                Edge::Direct(to) => {
                    dot.push_str(&format!("    \"{}\" -> \"{}\";\n", from, to));
                }
                Edge::Conditional(_) => {
                    // 条件边 - 我们需要找出所有可能的目标
                    // 由于无法静态分析，我们用虚线表示
                    // 可以尝试收集所有可能的目标节点
                    let possible_targets: Vec<_> = all_node_names
                        .iter()
                        .filter(|n| *n != from)
                        .collect();
                    
                    for target in possible_targets {
                        dot.push_str(&format!(
                            "    \"{}\" -> \"{}\" [style=dashed, label=\"conditional\", color=gray];\n",
                            from, target
                        ));
                    }
                }
            }
        }
        
        dot.push_str("}\n");
        
        dot
    }
}

/// 构建器模式
pub struct GraphBuilder {
    graph: Graph,
}

impl GraphBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            graph: Graph::new(name),
        }
    }

    pub fn add_node(mut self, node: Arc<dyn Node>) -> Self {
        self.graph.add_node(node);
        self
    }

    pub fn add_edge(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.graph.add_edge(from, to);
        self
    }

    pub fn add_conditional_edge(
        mut self,
        from: impl Into<String>,
        condition: ConditionalEdgeFn,
    ) -> Self {
        self.graph.add_conditional_edge(from, condition);
        self
    }

    pub fn set_entry_point(mut self, node: impl Into<String>) -> Self {
        self.graph.set_entry_point(node);
        self
    }

    pub fn add_end_node(mut self, node: impl Into<String>) -> Self {
        self.graph.add_end_node(node);
        self
    }

    pub fn build(self) -> Graph {
        self.graph
    }
}

