/// Tokenizes a command line while preserving whitespace inside quoted arguments.
/// This first parser intentionally does not perform variable expansion, pipelines,
/// redirections, globbing, or command substitution yet.
pub fn tokenize(input: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut started = false;

    for ch in input.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            started = true;
            continue;
        }

        match (quote, ch) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => current.push(ch),
            (Some('"'), '\\') => escaped = true,
            (Some('"'), _) => current.push(ch),
            (None, '\'') | (None, '"') => {
                quote = Some(ch);
                started = true;
            }
            (None, '\\') => {
                escaped = true;
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            (None, _) => {
                current.push(ch);
                started = true;
            }
            (Some(_), _) => current.push(ch),
        }
    }

    if escaped {
        current.push('\\');
    }
    if quote.is_some() {
        return Err("syntax error: unmatched quote".to_owned());
    }
    if started {
        words.push(current);
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::tokenize;

    #[test]
    fn splits_simple_arguments() {
        assert_eq!(tokenize("echo hello world").unwrap(), vec!["echo", "hello", "world"]);
    }

    #[test]
    fn keeps_quoted_spaces() {
        assert_eq!(tokenize("echo \"hello world\"").unwrap(), vec!["echo", "hello world"]);
    }

    #[test]
    fn keeps_empty_quoted_argument() {
        assert_eq!(tokenize("echo ''").unwrap(), vec!["echo", ""]);
    }

    #[test]
    fn rejects_unmatched_quotes() {
        assert!(tokenize("echo 'unfinished").is_err());
    }
}
