use crate::ast::Node;
use crate::error::TemplateError;

const VAR_OPEN: &str = "{{";
const VAR_CLOSE: &str = "}}";
const BLOCK_OPEN: &str = "{%";
const BLOCK_CLOSE: &str = "%}";

fn parse_path(position: usize, raw: &str) -> Result<Vec<String>, TemplateError> {
    if raw.is_empty() {
        return Err(TemplateError::InvalidTagSyntax {
            tag: raw.to_string(),
            position,
        });
    }

    let segments: Vec<String> = raw
        .split('.')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();

    if segments.is_empty() {
        return Err(TemplateError::InvalidTagSyntax {
            tag: raw.to_string(),
            position,
        });
    }

    Ok(segments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Node;

    #[test]
    fn parses_literals_and_variables() {
        let nodes = Parser::parse("Hello, {{ name }}!").unwrap();
        assert_eq!(
            nodes,
            vec![
                Node::Literal("Hello, ".into()),
                Node::Variable(vec!["name".into()]),
                Node::Literal("!".into()),
            ]
        );
    }

    #[test]
    fn parses_property_access() {
        let nodes = Parser::parse("{{ user.profile.name }}").unwrap();
        assert_eq!(
            nodes,
            vec![Node::Variable(vec![
                "user".into(),
                "profile".into(),
                "name".into()
            ])]
        );
    }

    #[test]
    fn parses_if_block() {
        let nodes = Parser::parse("{% if show %}yes{% else %}no{% endif %}").unwrap();
        assert!(matches!(
            nodes[0],
            Node::If {
                ref condition,
                ref else_branch,
                ..
            } if condition == &vec!["show".to_string()] && else_branch.is_some()
        ));
    }

    #[test]
    fn parses_for_block() {
        let nodes = Parser::parse("{% for item in items %}{{ item }}{% endfor %}").unwrap();
        assert!(matches!(
            nodes[0],
            Node::For {
                ref item_name,
                ref collection,
                ..
            } if item_name == "item" && collection == &vec!["items".to_string()]
        ));
    }
}
