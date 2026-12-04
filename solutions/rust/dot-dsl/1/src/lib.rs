pub mod graph {
    use std::collections::HashMap;

    use self::graph_items::{edge::Edge, node::Node};

    pub struct Graph {
        pub nodes: Vec<Node>,
        pub edges: Vec<Edge>,
        pub attrs: HashMap<String, String>,
    }

    impl Graph {
        pub fn new() -> Self {
            Self {
                nodes: vec![],
                edges: vec![],
                attrs: HashMap::new(),
            }
        }
        pub fn with_nodes(self, nodes: &[Node]) -> Self {
            Self {
                nodes: nodes.to_vec(),
                ..self
            }
        }
        pub fn with_attrs(self, attrs: &[(&str, &str)]) -> Self {
            Self {
                attrs: attrs
                    .into_iter()
                    .map(|&(x, y)| (x.to_owned(), y.to_owned()))
                    .collect(),
                ..self
            }
        }
        pub fn with_edges(self, edges: &[Edge]) -> Self {
            Self {
                edges: edges.to_vec(),
                ..self
            }
        }
        pub fn node(&self, name: &str) -> Option<&Node> {
            self.nodes.iter().find(|&node| node.name == name)
        }
    }

    pub mod graph_items {
        pub mod node {
            use std::collections::HashMap;

            #[derive(Clone, PartialEq, Eq, Debug)]
            pub struct Node {
                pub name: String,
                attrs: HashMap<String, String>,
            }

            impl Node {
                pub fn new(s: &str) -> Self {
                    Self {
                        name: String::from(s),
                        attrs: HashMap::new(),
                    }
                }
                pub fn with_attrs(self, attrs: &[(&str, &str)]) -> Self {
                    Self {
                        attrs: attrs
                            .into_iter()
                            .map(|&(x, y)| (x.to_owned(), y.to_owned()))
                            .collect(),
                        ..self
                    }
                }
                pub fn attr(&self, key: &str) -> Option<&str> {
                    self.attrs.get(&String::from(key)).map(|x| x.as_str())
                }
            }
        }
        pub mod edge {
            use std::collections::HashMap;

            #[derive(Clone, PartialEq, Eq, Debug)]
            pub struct Edge {
                nodes: (String, String),
                attrs: HashMap<String, String>,
            }

            impl Edge {
                pub fn new(node1: &str, node2: &str) -> Self {
                    Self {
                        nodes: (String::from(node1), String::from(node2)),
                        attrs: HashMap::new(),
                    }
                }
                pub fn with_attrs(self, attrs: &[(&str, &str)]) -> Self {
                    Self {
                        attrs: attrs
                            .into_iter()
                            .map(|&(x, y)| (x.to_owned(), y.to_owned()))
                            .collect(),
                        ..self
                    }
                }
                pub fn attr(&self, key: &str) -> Option<&str> {
                    self.attrs.get(&String::from(key)).map(|x| x.as_str())
                }
            }
        }
    }
}
