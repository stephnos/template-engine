use crate::ast::Node;
use crate::context::{Context, Value};
use crate::error::TemplateError;

fn render_nodes(nodes: &[Node], context: &Context, output: &mut String) -> Result<(), TemplateError> {
    for node in nodes {
        render_node(node, context, output)?;
    }
    Ok(())
}

