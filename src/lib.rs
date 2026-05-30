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
pub fn render_str(template: &str, context: &Context) -> Result<String, TemplateError> {
    Template::compile(template)?.render(context)
}

/// Convenience function: parse and render with JSON context.
pub fn render_str_json(template: &str, json: &str) -> Result<String, TemplateError> {
    Template::compile(template)?.render_json(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_compiles_once_and_renders_many_times() {
        let tmpl = Template::compile("Hello, {{ name }}!").unwrap();

        let alice = Context::new().insert("name", "Alice");
        let bob = Context::new().insert("name", "Bob");

        assert_eq!(tmpl.render(&alice).unwrap(), "Hello, Alice!");
        assert_eq!(tmpl.render(&bob).unwrap(), "Hello, Bob!");
    }

    #[test]
    fn conditional_and_loop_rendering() {
        let source = r#"{% if is_logged_in %}Hi {{ user }}{% else %}Please log in{% endif %}
{% for item in items %}- {{ item }}
{% endfor %}"#;

        let tmpl = Template::compile(source).unwrap();
        let context = Context::new()
            .insert("is_logged_in", true)
            .insert("user", "Alex")
            .insert(
                "items",
                Value::Array(vec![
                    Value::from("apple"),
                    Value::from("banana"),
                ]),
            );

        let out = tmpl.render(&context).unwrap();
        assert!(out.contains("Hi Alex"));
        assert!(out.contains("- apple"));
        assert!(out.contains("- banana"));
    }

    #[test]
    fn json_context_works() {
        let tmpl = Template::compile("{{ greeting }}, {{ name }}!").unwrap();
        let out = tmpl
            .render_json(r#"{"greeting": "Hello", "name": "World"}"#)
            .unwrap();
        assert_eq!(out, "Hello, World!");
    }

    #[test]
    fn nested_object_via_json() {
        let tmpl = Template::compile("{{ user.profile.city }}").unwrap();
        let out = tmpl
            .render_json(r#"{"user": {"profile": {"city": "Berlin"}}}"#)
            .unwrap();
        assert_eq!(out, "Berlin");
    }

    #[test]
    fn render_str_helper() {
        let ctx = Context::new().insert("x", "42");
        assert_eq!(render_str("Value: {{ x }}", &ctx).unwrap(), "Value: 42");
    }
}
