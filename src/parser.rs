use crate::ast::Node;
use crate::error::TemplateError;

const VAR_OPEN: &str = "{{";
const VAR_CLOSE: &str = "}}";
const BLOCK_OPEN: &str = "{%";
const BLOCK_CLOSE: &str = "%}";

