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
pub struct Template {
    ast: Vec<Node>,
    source: String,
}

impl Template {
    /// Parse a template string and cache the resulting AST.
    pub fn compile(source: &str) -> Result<Self, TemplateError> {
        let ast = Parser::parse(source)?;
        Ok(Self {
            ast,
            source: source.to_string(),
        })
    }

    /// Read a `.template` file from disk and compile it.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, TemplateError> {
        let source = std::fs::read_to_string(path.as_ref()).map_err(|err| {
            TemplateError::TypeError {
                message: format!("failed to read template file: {err}"),
            }
        })?;
        Self::compile(&source)
    }

    /// Render the template with the given context.
    pub fn render(&self, context: &Context) -> Result<String, TemplateError> {
        render::render(&self.ast, context)
    }

    /// Render using a JSON object string as context.
    pub fn render_json(&self, json: &str) -> Result<String, TemplateError> {
        let context = Context::from_json(json)?;
        self.render(&context)
    }

    /// Access the cached AST (useful for inspection or testing).
    pub fn ast(&self) -> &[Node] {
        &self.ast
    }

    /// Original template source.
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Convenience function: parse and render in one step.
