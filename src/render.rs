use crate::ast::Node;
use crate::context::{Context, Value};
use crate::error::TemplateError;

pub fn render(nodes: &[Node], context: &Context) -> Result<String, TemplateError> {
    let mut output = String::new();
    render_nodes(nodes, context, &mut output)?;
    Ok(output)
}

