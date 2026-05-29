use std::collections::HashMap;

use template_engine::{Context, Template, TemplateError, Value};

const DASHBOARD_TEMPLATE: &str = r#"<html>
  <head><title>{{ page_title }}</title></head>
  <body>
    <h1>Welcome back, {{ user }}!</h1>
  </body>
</html>"#;

#[test]
fn dashboard_example_from_requirements() {
    let template = Template::compile(DASHBOARD_TEMPLATE).unwrap();
    let context = Context::new()
        .insert("page_title", "Dashboard")
        .insert("user", "Alex");

    let html = template.render(&context).unwrap();

    assert!(html.contains("<title>Dashboard</title>"));
    assert!(html.contains("<h1>Welcome back, Alex!</h1>"));
}

#[test]
fn missing_variable_returns_error() {
    let template = Template::compile("{{ unknown }}").unwrap();
    let err = template.render(&Context::new()).unwrap_err();

    assert!(matches!(err, TemplateError::VariableNotFound { .. }));
    assert!(err.to_string().contains("unknown"));
}

#[test]
