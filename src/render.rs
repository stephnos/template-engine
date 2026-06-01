use crate::ast::Node;
use crate::context::{Context, Value};
use crate::error::TemplateError;

pub fn render(nodes: &[Node], context: &Context) -> Result<String, TemplateError> {
    let mut output = String::new();
    render_nodes(nodes, context, &mut output)?;
    Ok(output)
}

fn render_nodes(nodes: &[Node], context: &Context, output: &mut String) -> Result<(), TemplateError> {
    for node in nodes {
        render_node(node, context, output)?;
    }
    Ok(())
}

fn render_node(node: &Node, context: &Context, output: &mut String) -> Result<(), TemplateError> {
    match node {
        Node::Literal(text) => {
            output.push_str(text);
            Ok(())
        }
        Node::Variable(path) => {
            let value = context.resolve_path(path)?;
            output.push_str(&value.as_display_string()?);
            Ok(())
        }
        Node::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let value = context.resolve_path(condition)?;
            let branch = if value.is_truthy() {
                then_branch
            } else {
                else_branch.as_deref().unwrap_or(&[])
            };
            render_nodes(branch, context, output)
        }
        Node::For {
            item_name,
            collection,
            body,
        } => {
            let value = context.resolve_path(collection)?;
            let items = match value {
                Value::Array(items) => items,
                _ => {
                    return Err(TemplateError::TypeError {
                        message: format!(
                            "for-loop requires an array at `{}`",
                            collection.join(".")
                        ),
                    });
                }
            };

            for item in items {
                let loop_context = context.with_binding(item_name, item.clone());
                render_nodes(body, &loop_context, output)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Parser;
    use std::collections::HashMap;

    #[test]
    fn renders_dashboard_example() {
        let template = r#"<html>
  <head><title>{{ page_title }}</title></head>
  <body>
    <h1>Welcome back, {{ user }}!</h1>
  </body>
</html>"#;

        let ast = Parser::parse(template).unwrap();
        let context = Context::new()
            .insert("page_title", "Dashboard")
            .insert("user", "Alex");

        let result = render(&ast, &context).unwrap();
        assert!(result.contains("<title>Dashboard</title>"));
        assert!(result.contains("Welcome back, Alex!"));
    }

    #[test]
    fn errors_on_missing_variable() {
        let ast = Parser::parse("{{ missing }}").unwrap();
        let context = Context::new();
        let err = render(&ast, &context).unwrap_err();
        assert!(matches!(err, TemplateError::VariableNotFound { .. }));
    }

    #[test]
    fn renders_nested_property() {
        let mut profile = HashMap::new();
        profile.insert("age".into(), Value::from(30));

        let mut user = HashMap::new();
        user.insert("profile".into(), Value::Object(profile));

        let mut data = HashMap::new();
        data.insert("user".into(), Value::Object(user));

        let context = Context::from_map(data);
        let ast = Parser::parse("Age: {{ user.profile.age }}").unwrap();
        assert_eq!(render(&ast, &context).unwrap(), "Age: 30");
    }
}
