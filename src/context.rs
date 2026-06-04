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

fn format_number(n: f64) -> String {
    if n.fract() == 0.0 && n.is_finite() {
        format!("{}", n as i64)
    } else {
        n.to_string()
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::String(s.to_string())
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Self::Number(n as f64)
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Self::Number(n)
    }
}

impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self {
        Self::Array(v)
    }
}

impl From<HashMap<String, Value>> for Value {
    fn from(map: HashMap<String, Value>) -> Self {
        Self::Object(map)
    }
}

impl From<serde_json::Value> for Value {
    fn from(json: serde_json::Value) -> Self {
        match json {
            serde_json::Value::Null => Self::Null,
            serde_json::Value::Bool(b) => Self::Bool(b),
            serde_json::Value::Number(n) => Self::Number(n.as_f64().unwrap_or(0.0)),
            serde_json::Value::String(s) => Self::String(s),
            serde_json::Value::Array(items) => {
                Self::Array(items.into_iter().map(Value::from).collect())
            }
            serde_json::Value::Object(map) => Self::Object(
                map.into_iter()
                    .map(|(k, v)| (k, Value::from(v)))
                    .collect(),
            ),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Context {
    data: HashMap<String, Value>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.data.insert(key.into(), value.into());
        self
    }

    pub fn from_map(map: HashMap<String, Value>) -> Self {
        Self { data: map }
    }

    pub fn from_json(json: &str) -> Result<Self, TemplateError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        match Value::from(value) {
            Value::Object(map) => Ok(Self { data: map }),
            _ => Err(TemplateError::TypeError {
                message: "json context must be a top-level object".into(),
            }),
        }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.data.get(key)
    }

    pub fn with_binding(&self, key: impl Into<String>, value: Value) -> Self {
        let mut data = self.data.clone();
        data.insert(key.into(), value);
        Self { data }
    }

    pub fn resolve_path(&self, path: &[String]) -> Result<&Value, TemplateError> {
        if path.is_empty() {
            return Err(TemplateError::VariableNotFound {
                path: String::new(),
            });
        }

        let root = self
            .data
            .get(&path[0])
            .ok_or_else(|| TemplateError::VariableNotFound {
                path: path.join("."),
            })?;

        if path.len() == 1 {
            Ok(root)
        } else {
            root.resolve_path(&path[1..]).map_err(|err| match err {
                TemplateError::VariableNotFound { .. } => TemplateError::VariableNotFound {
                    path: path.join("."),
                },
                other => other,
            })
        }
    }
}
