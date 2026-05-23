# template-engine

A lightweight template engine in Rust. Parse a custom `.template` format, bind runtime data, and render formatted text such as HTML.

Built with a hand-rolled parser (standard library only) and optional JSON context via `serde` / `serde_json`.

## Why I made this

Most web frameworks ship with a template engine, but using one without understanding how it works hides a lot of interesting mechanics — lexing, parsing, AST construction, and evaluation. I built this project to work through those steps deliberately in Rust, starting from scratch with only the standard library.

The goal wasn't to replace Jinja, Handlebars, or Tera. It was to answer a few concrete questions for myself:

- How does a template get broken into literal text and dynamic tokens?
- What does a minimal but useful syntax look like for variables, conditionals, and loops?
- How do you bind runtime data safely and fail clearly when a variable is missing?
- What changes when you compile a template once and render it many times?

Starting with string scanning and a small AST kept the first version approachable. Adding JSON context, nested property access, and cached compilation pushed the design toward something you'd actually recognize as a real engine — without jumping straight to parser-combinator libraries.

If you're learning Rust or curious about how templating works under the hood, this repo is meant to be readable end-to-end: parser in `parser.rs`, evaluator in `render.rs`, and a public API that stays small on purpose.

## Features

- **Variable interpolation** — `{{ page_title }}`, `{{ user.profile.age }}`
- **Conditionals** — `{% if condition %} ... {% else %} ... {% endif %}`
- **Loops** — `{% for item in items %} ... {% endfor %}`
- **Nested property access** — dot-path lookup on object values
- **Compiled templates** — parse once into a cached AST, render many times
- **JSON context** — pass arbitrary JSON objects as template data
- **Descriptive errors** — missing variables, unclosed tags, type mismatches

## Quick start

Add the crate to your project (local path or published crate):

```toml
[dependencies]
template-engine = { path = "../template-engine" }
```

```rust
use template_engine::{Context, Template};

fn main() -> Result<(), template_engine::TemplateError> {
    let template = Template::compile(
        r#"<html>
  <head><title>{{ page_title }}</title></head>
  <body>
    <h1>Welcome back, {{ user }}!</h1>
  </body>
</html>"#,
    )?;

    let context = Context::new()
        .insert("page_title", "Dashboard")
        .insert("user", "Alex");

    println!("{}", template.render(&context)?);
    Ok(())
}
```

Run the included example:

```bash
cargo run --example dashboard
```

## Template syntax

### Variables

```html
<title>{{ page_title }}</title>
<p>{{ user.profile.name }}</p>
```

Whitespace inside tags is ignored: `{{ page_title }}` and `{{page_title}}` are equivalent.

### Conditionals

```html
{% if is_logged_in %}
  <p>Welcome, {{ user }}!</p>
{% else %}
  <p>Please log in.</p>
{% endif %}
```

Conditions are truthy when the value is a non-empty string, non-zero number, `true`, or a non-empty array/object.

### Loops

```html
<ul>
{% for item in items %}
  <li>{{ item }}</li>
{% endfor %}
</ul>
```

The collection must be an array. Each iteration binds `item` in a scoped context.

## Data binding

### Rust context

Use `Context` with a builder-style API and a `Value` enum for structured data:

```rust
use std::collections::HashMap;
use template_engine::{Context, Value};

let context = Context::new()
    .insert("page_title", "Dashboard")
    .insert("is_logged_in", true)
    .insert(
        "items",
        Value::Array(vec![
            Value::from("Reports"),
            Value::from("Settings"),
        ]),
    );

// Nested objects
let mut profile = HashMap::new();
profile.insert("city".into(), Value::from("Berlin"));

let mut user = HashMap::new();
user.insert("profile".into(), Value::Object(profile));

let context = Context::new().insert("user", Value::Object(user));
// {{ user.profile.city }} → "Berlin"
```

### JSON context

```rust
let template = Template::compile("{{ user.profile.city }}")?;
let output = template.render_json(r#"{"user": {"profile": {"city": "Berlin"}}}"#)?;
```

Or in one step:

```rust
use template_engine::render_str_json;

let output = render_str_json(
    "Hello, {{ name }}!",
    r#"{"name": "World"}"#,
)?;
```

## API overview

| Function / type | Description |
|-----------------|-------------|
| `Template::compile(source)` | Parse template and cache AST |
| `Template::from_file(path)` | Load and compile a `.template` file |
| `Template::render(&context)` | Render with a `Context` |
| `Template::render_json(json)` | Render with a JSON object string |
| `render_str(template, &context)` | Parse and render in one call |
| `render_str_json(template, json)` | Parse and render with JSON |
| `Context::new().insert(key, value)` | Build runtime data |
| `Context::from_json(json)` | Build context from JSON |
| `TemplateError` | All parse and render errors |

### Cached compilation

When a template is rendered repeatedly, compile it once:

```rust
let template = Template::compile(source)?;

template.render(&context_a)?;
template.render(&context_b)?; // reuses cached AST, no re-parsing
```

## Error handling

All operations return `Result<T, TemplateError>`. Common cases:

| Error | Cause |
|-------|-------|
| `VariableNotFound` | Template references a path not present in context |
| `UnclosedTag` | Missing `}}`, `%}`, `{% endif %}`, etc. |
| `InvalidTagSyntax` | Malformed tag (e.g. `{% for x %}`) |
| `TypeError` | Property access on a non-object, or loop over non-array |

```rust
match template.render(&context) {
    Ok(html) => println!("{html}"),
    Err(e) => eprintln!("render failed: {e}"),
}
```

## Project layout

```
src/
  lib.rs       Public API
  parser.rs    Lexer / parser (std only)
  ast.rs       AST node definitions
  context.rs   Value enum and Context
  render.rs    Template evaluator
  error.rs     Error types
examples/
  dashboard.rs Full HTML example with if/for
tests/
  integration.rs End-to-end tests
```

## Development

```bash
cargo test
cargo run --example dashboard
```

## Design notes

The parser is implemented with `std::str` slicing and delimiter scanning — no parser-combinator crates — to keep the first iteration simple and transparent. `serde_json` is used only for optional JSON context loading; the core engine has no other external dependencies.

Possible future extensions: filters (`{{ name \| upper }}`), includes/partials, and a whitespace-control mode for HTML minification.
