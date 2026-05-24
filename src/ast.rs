#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Literal(String),
    Variable(Vec<String>),
    If {
        condition: Vec<String>,
        then_branch: Vec<Node>,
        else_branch: Option<Vec<Node>>,
    },
    For {
        item_name: String,
        collection: Vec<String>,
        body: Vec<Node>,
    },
}
