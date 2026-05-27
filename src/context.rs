use std::collections::HashMap;

use crate::error::TemplateError;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Bool(bool),
    Number(f64),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
    Null,
}

impl Value {
    pub fn from_str(s: impl Into<String>) -> Self {
        Self::String(s.into())
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(b) => *b,
            Self::String(s) => !s.is_empty(),
            Self::Number(n) => *n != 0.0,
            Self::Array(a) => !a.is_empty(),
            Self::Object(o) => !o.is_empty(),
        }
    }

    pub fn as_display_string(&self) -> Result<String, TemplateError> {
        match self {
            Self::String(s) => Ok(s.clone()),
            Self::Bool(b) => Ok(b.to_string()),
            Self::Number(n) => Ok(format_number(*n)),
            Self::Null => Ok(String::new()),
            Self::Array(_) | Self::Object(_) => Err(TemplateError::TypeError {
                message: "cannot render array or object as text; use a for-loop or access a property"
                    .into(),
            }),
        }
    }

    pub fn resolve_path(&self, path: &[String]) -> Result<&Value, TemplateError> {
        if path.is_empty() {
            return Ok(self);
        }

        let mut current = self;
        for segment in path {
            current = match current {
                Self::Object(map) => map.get(segment).ok_or_else(|| TemplateError::VariableNotFound {
                    path: segment.clone(),
                })?,
                _ => {
                    return Err(TemplateError::TypeError {
                        message: format!("cannot access property `{segment}` on non-object value"),
                    });
                }
            };
        }
        Ok(current)
    }
}

