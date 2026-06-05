use crate::ast::Node;
use crate::error::TemplateError;

const VAR_OPEN: &str = "{{";
const VAR_CLOSE: &str = "}}";
const BLOCK_OPEN: &str = "{%";
const BLOCK_CLOSE: &str = "%}";

pub struct Parser<'a> {
    source: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn parse(source: &'a str) -> Result<Vec<Node>, TemplateError> {
        let mut parser = Self { source, pos: 0 };
        let nodes = parser.parse_nodes_until(None)?;
        if !parser.is_at_end() {
            return Err(TemplateError::UnexpectedEof {
                position: parser.pos,
            });
        }
        Ok(nodes)
    }

    fn parse_nodes_until(&mut self, stop: Option<&str>) -> Result<Vec<Node>, TemplateError> {
        let mut nodes = Vec::new();

        while !self.is_at_end() {
            if let Some(stop_tag) = stop {
                if self.peek_block_tag().as_deref() == Some(stop_tag) {
                    return Ok(nodes);
                }
            }

            if self.starts_with(VAR_OPEN) {
                nodes.push(self.parse_variable()?);
            } else if self.starts_with(BLOCK_OPEN) {
                let tag = self.peek_block_tag();
                if let Some(stop_tag) = stop {
                    if tag.as_deref() == Some(stop_tag) {
                        return Ok(nodes);
                    }
                    if tag.as_deref() == Some("else") && stop_tag == "endif" {
                        return Ok(nodes);
                    }
                }
                nodes.push(self.parse_block()?);
            } else {
                nodes.push(self.parse_literal()?);
            }
        }

        if stop.is_some() {
            return Err(TemplateError::UnclosedTag {
                tag: stop.unwrap().to_string(),
                position: self.pos,
            });
        }

        Ok(nodes)
    }

    fn parse_literal(&mut self) -> Result<Node, TemplateError> {
        let start = self.pos;
        while !self.is_at_end() && !self.starts_with(VAR_OPEN) && !self.starts_with(BLOCK_OPEN) {
            self.pos += 1;
        }
        Ok(Node::Literal(self.source[start..self.pos].to_string()))
    }

    fn parse_variable(&mut self) -> Result<Node, TemplateError> {
        let start = self.pos;
        self.consume_exact(VAR_OPEN)?;
        let inner_start = self.pos;

        let inner = self.read_until(VAR_CLOSE, start)?;
        self.consume_exact(VAR_CLOSE)?;

        let path = parse_path(inner_start, inner.trim())?;
        Ok(Node::Variable(path))
    }

    fn parse_block(&mut self) -> Result<Node, TemplateError> {
        let start = self.pos;
        self.consume_exact(BLOCK_OPEN)?;
        let inner = self.read_until(BLOCK_CLOSE, start)?;
        self.consume_exact(BLOCK_CLOSE)?;

        let content = inner.trim();
        if content.starts_with("if ") {
            return self.parse_if(content, start);
        }
        if content.starts_with("for ") {
            return self.parse_for(content, start);
        }

        Err(TemplateError::UnknownTag {
            tag: content.to_string(),
            position: start,
        })
    }

    fn parse_if(&mut self, content: &str, start: usize) -> Result<Node, TemplateError> {
        let condition_str = content.strip_prefix("if ").ok_or_else(|| TemplateError::InvalidTagSyntax {
            tag: content.to_string(),
            position: start,
        })?;
        let condition = parse_path(start, condition_str.trim())?;

        let then_branch = self.parse_nodes_until(Some("endif"))?;

        let else_branch = if self.peek_block_tag().as_deref() == Some("else") {
            self.consume_block_tag("else")?;
            let branch = self.parse_nodes_until(Some("endif"))?;
            Some(branch)
        } else {
            None
        };

        self.consume_block_tag("endif")?;

        Ok(Node::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn parse_for(&mut self, content: &str, start: usize) -> Result<Node, TemplateError> {
        let rest = content.strip_prefix("for ").ok_or_else(|| TemplateError::InvalidTagSyntax {
            tag: content.to_string(),
            position: start,
        })?;

        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() != 3 || parts[1] != "in" {
            return Err(TemplateError::InvalidTagSyntax {
                tag: content.to_string(),
                position: start,
            });
        }

        let item_name = parts[0].to_string();
        let collection = parse_path(start, parts[2])?;

        let body = self.parse_nodes_until(Some("endfor"))?;
        self.consume_block_tag("endfor")?;

        Ok(Node::For {
            item_name,
            collection,
            body,
        })
    }

    fn peek_block_tag(&self) -> Option<String> {
        if !self.starts_with(BLOCK_OPEN) {
            return None;
        }

        let after_open = self.pos + BLOCK_OPEN.len();
        if after_open >= self.source.len() {
            return None;
        }

        let rest = &self.source[after_open..];
        let close_idx = rest.find(BLOCK_CLOSE)?;
        Some(rest[..close_idx].trim().to_string())
    }

    fn consume_block_tag(&mut self, expected: &str) -> Result<(), TemplateError> {
        let start = self.pos;
        self.consume_exact(BLOCK_OPEN)?;
        let inner = self.read_until(BLOCK_CLOSE, start)?;
        self.consume_exact(BLOCK_CLOSE)?;

        let tag = inner.trim();
        if tag != expected {
            return Err(TemplateError::MissingEndTag {
                expected: expected.to_string(),
                found: tag.to_string(),
                position: start,
            });
        }
        Ok(())
    }

    fn read_until(&mut self, delimiter: &str, tag_start: usize) -> Result<String, TemplateError> {
        let remaining = &self.source[self.pos..];
        let end = remaining.find(delimiter).ok_or_else(|| TemplateError::UnclosedTag {
            tag: delimiter.to_string(),
            position: tag_start,
        })?;
        let inner = remaining[..end].to_string();
        self.pos += end;
        Ok(inner)
    }

    fn consume_exact(&mut self, expected: &str) -> Result<(), TemplateError> {
        if !self.starts_with(expected) {
            return Err(TemplateError::UnexpectedEof {
                position: self.pos,
            });
        }
        self.pos += expected.len();
        Ok(())
    }

    fn starts_with(&self, s: &str) -> bool {
        self.source[self.pos..].starts_with(s)
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.source.len()
    }
}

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
