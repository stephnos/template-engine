use std::fmt;

#[derive(Debug)]
pub enum TemplateError {
    UnexpectedEof { position: usize },
    UnclosedTag { tag: String, position: usize },
    UnknownTag { tag: String, position: usize },
    InvalidTagSyntax { tag: String, position: usize },
    MissingEndTag { expected: String, found: String, position: usize },
    VariableNotFound { path: String },
    TypeError { message: String },
    Json(String),
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof { position } => {
                write!(f, "unexpected end of template at byte {position}")
            }
            Self::UnclosedTag { tag, position } => {
                write!(f, "unclosed tag `{tag}` starting at byte {position}")
            }
            Self::UnknownTag { tag, position } => {
                write!(f, "unknown tag `{tag}` at byte {position}")
            }
            Self::InvalidTagSyntax { tag, position } => {
                write!(f, "invalid tag syntax `{tag}` at byte {position}")
            }
            Self::MissingEndTag {
                expected,
                found,
                position,
            } => {
                write!(
                    f,
                    "expected closing tag `{expected}` but found `{found}` at byte {position}"
                )
            }
            Self::VariableNotFound { path } => {
                write!(f, "variable `{path}` not found in context")
            }
            Self::TypeError { message } => write!(f, "{message}"),
            Self::Json(err) => write!(f, "json error: {err}"),
        }
    }
}

impl std::error::Error for TemplateError {}

impl From<serde_json::Error> for TemplateError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err.to_string())
    }
}
