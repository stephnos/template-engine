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
