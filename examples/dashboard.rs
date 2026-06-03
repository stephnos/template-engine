use std::collections::HashMap;

use template_engine::{Context, Template, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let template_source = r#"<html>
  <head><title>{{ page_title }}</title></head>
  <body>
    <h1>Welcome back, {{ user }}!</h1>
    {% if is_logged_in %}
    <ul>
    {% for item in items %}
      <li>{{ item }}</li>
    {% endfor %}
    </ul>
    {% else %}
    <p>Please log in to continue.</p>
    {% endif %}
  </body>
</html>"#;

    let template = Template::compile(template_source)?;

    let mut profile = HashMap::new();
    profile.insert("role".into(), Value::from("admin"));

    let mut user_obj = HashMap::new();
    user_obj.insert("name".into(), Value::from("Alex"));
    user_obj.insert("profile".into(), Value::Object(profile));

    let context = Context::new()
        .insert("page_title", "Dashboard")
        .insert("user", "Alex")
        .insert("is_logged_in", true)
        .insert(
            "items",
            Value::Array(vec![
                Value::from("Reports"),
                Value::from("Settings"),
                Value::from("Profile"),
            ]),
        )
        .insert("user_obj", Value::Object(user_obj));

    let html = template.render(&context)?;
    println!("{html}");

    // Demonstrate cached AST: re-render with different data without re-parsing.
    let guest = Context::new()
        .insert("page_title", "Dashboard")
        .insert("user", "Guest")
        .insert("is_logged_in", false)
        .insert("items", Value::Array(vec![]));

    println!("\n--- Guest view ---\n");
    println!("{}", template.render(&guest)?);

    Ok(())
}
