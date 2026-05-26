mod ast;
mod context;
mod error;
mod parser;
mod render;

pub use ast::Node;
pub use context::{Context, Value};
pub use error::TemplateError;
pub use parser::Parser;
pub use render::render;

use std::path::Path;

/// A compiled template whose AST is cached for repeated rendering.
#[derive(Debug, Clone)]
pub fn render_str(template: &str, context: &Context) -> Result<String, TemplateError> {
    Template::compile(template)?.render(context)
}

/// Convenience function: parse and render with JSON context.
