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
fn if_else_and_for_loops() {
    let source = "{% if active %}ON{% else %}OFF{% endif %}|{% for n in nums %}{{ n }}{% endfor %}";
    let template = Template::compile(source).unwrap();

    let context = Context::new()
        .insert("active", false)
        .insert(
            "nums",
            Value::Array(vec![Value::from(1), Value::from(2), Value::from(3)]),
        );

    assert_eq!(template.render(&context).unwrap(), "OFF|123");
}

#[test]
fn nested_property_access() {
    let mut inner = HashMap::new();
    inner.insert("city".into(), Value::from("Paris"));

    let mut user = HashMap::new();
    user.insert("address".into(), Value::Object(inner));

    let context = Context::from_map([("user".into(), Value::Object(user))].into());
    let template = Template::compile("City: {{ user.address.city }}").unwrap();

    assert_eq!(template.render(&context).unwrap(), "City: Paris");
}

#[test]
fn json_context_integration() {
    let template = Template::compile("{{ a }} + {{ b }} = {{ sum }}").unwrap();
    let out = template
        .render_json(r#"{"a": "1", "b": "2", "sum": "3"}"#)
        .unwrap();
    assert_eq!(out, "1 + 2 = 3");
}

#[test]
fn ast_is_cached_across_renders() {
    let template = Template::compile("{{ x }}").unwrap();
    assert_eq!(template.ast().len(), 1);

    let first = template.render(&Context::new().insert("x", "1")).unwrap();
    let second = template.render(&Context::new().insert("x", "2")).unwrap();

    assert_eq!(first, "1");
    assert_eq!(second, "2");
}

#[test]
fn unclosed_tag_is_parse_error() {
    let err = Template::compile("{% if x %}hello").unwrap_err();
    assert!(matches!(err, TemplateError::UnclosedTag { .. }));
}

#[test]
fn template_file_round_trip() {
    let path = std::env::temp_dir().join("test_dashboard.template");
    std::fs::write(&path, "Hello, {{ name }}!").unwrap();

    let template = Template::from_file(&path).unwrap();
    let out = template
        .render(&Context::new().insert("name", "World"))
        .unwrap();

    assert_eq!(out, "Hello, World!");
    let _ = std::fs::remove_file(path);
}
