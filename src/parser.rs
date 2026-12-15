use std::env;

pub fn tokenize(input: &str) -> Result<Vec<String>, String> {
    tokenize_with(input, |name| env::var(name).ok())
}

fn tokenize_with<F>(input: &str, mut lookup: F) -> Result<Vec<String>, String>
where F: FnMut(&str) -> Option<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();
    let mut escaped = false;
    let mut started = false;

    while let Some(ch) = chars.next() {
        if escaped {
            current.push(ch);
            escaped = false;
            started = true;
            continue;
        }
        match (quote, ch) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => { current.push(ch); started = true; }
            (Some('"'), '\\') => escaped = true,
            (Some('"'), '$') | (None, '$') => {
                expand_parameter(&mut chars, &mut current, &mut lookup);
                started = true;
            }
            (Some('"'), _) | (Some(_), _) => { current.push(ch); started = true; }
            (None, '\'' ) | (None, '"') => { quote = Some(ch); started = true; }
            (None, '\\') => { escaped = true; started = true; }
            (None, c) if c.is_whitespace() => {
                if started { words.push(std::mem::take(&mut current)); started = false; }
            }
            (None, '~') if !started && current.is_empty() => {
                let boundary = chars.peek().is_none_or(|next| next.is_whitespace() || *next == '/');
                if boundary { current.push_str(&lookup("HOME").unwrap_or_else(|| "~".to_owned())); }
                else { current.push('~'); }
                started = true;
            }
            (None, _) => { current.push(ch); started = true; }
        }
    }
    if escaped { current.push('\\'); }
    if quote.is_some() { return Err("syntax error: unmatched quote".to_owned()); }
    if started { words.push(current); }
    Ok(words)
}

fn expand_parameter<I, F>(chars: &mut std::iter::Peekable<I>, output: &mut String, lookup: &mut F)
where I: Iterator<Item = char>, F: FnMut(&str) -> Option<String> {
    match chars.peek().copied() {
        Some('{') => {
            chars.next();
            let mut name = String::new();
            let mut closed = false;
            for ch in chars.by_ref() {
                if ch == '}' { closed = true; break; }
                name.push(ch);
            }
            if closed && valid_name(&name) {
                output.push_str(&lookup(&name).unwrap_or_default());
            } else {
                output.push_str("${");
                output.push_str(&name);
                if closed { output.push('}'); }
            }
        }
        Some(ch) if ch == '_' || ch.is_ascii_alphabetic() => {
            let mut name = String::new();
            while let Some(ch) = chars.peek().copied() {
                if ch == '_' || ch.is_ascii_alphanumeric() { name.push(ch); chars.next(); }
                else { break; }
            }
            output.push_str(&lookup(&name).unwrap_or_default());
        }
        Some('?') => { chars.next(); output.push_str(&lookup("VYSH_STATUS").unwrap_or_else(|| "0".to_owned())); }
        Some(' => { output.push('$'); output.push(other); chars.next(); }
        None => output.push('$'),
    }
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch == '_' || ch.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::{tokenize, tokenize_with};

    #[test] fn splits_simple_arguments() {
        assert_eq!(tokenize("echo hello world").unwrap(), vec!["echo", "hello", "world"]);
    }
    #[test] fn keeps_quoted_spaces() {
        assert_eq!(tokenize("echo \"hello world\"").unwrap(), vec!["echo", "hello world"]);
    }
    #[test] fn keeps_empty_quoted_argument() {
        assert_eq!(tokenize("echo ''").unwrap(), vec!["echo", ""]);
    }
    #[test] fn rejects_unmatched_quotes() { assert!(tokenize("echo 'unfinished").is_err()); }
    #[test] fn expands_variables() {
        let words = tokenize_with(r#"echo $USER "hello ${USER}""#, |key| (key == "USER").then(|| "cris".to_owned())).unwrap();
        assert_eq!(words, vec!["echo", "cris", "hello cris"]);
    }
    #[test] fn single_quotes_disable_expansion() {
        let words = tokenize_with("echo '$USER'", |key| Some(format!("value-{key}"))).unwrap();
        assert_eq!(words, vec!["echo", "$USER"]);
    }
    #[test] fn missing_variables_expand_to_empty() {
        assert_eq!(tokenize_with("echo $MISSING", |_| None).unwrap(), vec!["echo", ""]);
    }
    #[test]
    fn expands_last_command_status() {
        let words = tokenize_with("echo $?", |key| (key == "VYSH_STATUS").then(|| "7".to_owned())).unwrap();
        assert_eq!(words, vec!["echo", "7"]);
    }\n    #[test] fn expands_home() {
        assert_eq!(tokenize_with("cd ~/docs", |_| Some("/home/test".to_owned())).unwrap(), vec!["cd", "/home/test/docs"]);
    }
}
) => { chars.next(); output.push_str(&std::process::id().to_string()); }
        Some(other) => { output.push('$'); output.push(other); chars.next(); }
        None => output.push('$'),
    }
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch == '_' || ch.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::{tokenize, tokenize_with};

    #[test] fn splits_simple_arguments() {
        assert_eq!(tokenize("echo hello world").unwrap(), vec!["echo", "hello", "world"]);
    }
    #[test] fn keeps_quoted_spaces() {
        assert_eq!(tokenize("echo \"hello world\"").unwrap(), vec!["echo", "hello world"]);
    }
    #[test] fn keeps_empty_quoted_argument() {
        assert_eq!(tokenize("echo ''").unwrap(), vec!["echo", ""]);
    }
    #[test] fn rejects_unmatched_quotes() { assert!(tokenize("echo 'unfinished").is_err()); }
    #[test] fn expands_variables() {
        let words = tokenize_with(r#"echo $USER "hello ${USER}""#, |key| (key == "USER").then(|| "cris".to_owned())).unwrap();
        assert_eq!(words, vec!["echo", "cris", "hello cris"]);
    }
    #[test] fn single_quotes_disable_expansion() {
        let words = tokenize_with("echo '$USER'", |key| Some(format!("value-{key}"))).unwrap();
        assert_eq!(words, vec!["echo", "$USER"]);
    }
    #[test] fn missing_variables_expand_to_empty() {
        assert_eq!(tokenize_with("echo $MISSING", |_| None).unwrap(), vec!["echo", ""]);
    }
    #[test] fn expands_home() {
        assert_eq!(tokenize_with("cd ~/docs", |_| Some("/home/test".to_owned())).unwrap(), vec!["cd", "/home/test/docs"]);
    }
}
) => { chars.next(); output.push_str(&std::process::id().to_string()); }
        Some(other) => { output.push('$'); output.push(other); chars.next(); }
        None => output.push('$'),
    }
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch == '_' || ch.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::{tokenize, tokenize_with};

    #[test] fn splits_simple_arguments() {
        assert_eq!(tokenize("echo hello world").unwrap(), vec!["echo", "hello", "world"]);
    }
    #[test] fn keeps_quoted_spaces() {
        assert_eq!(tokenize("echo \"hello world\"").unwrap(), vec!["echo", "hello world"]);
    }
    #[test] fn keeps_empty_quoted_argument() {
        assert_eq!(tokenize("echo ''").unwrap(), vec!["echo", ""]);
    }
    #[test] fn rejects_unmatched_quotes() { assert!(tokenize("echo 'unfinished").is_err()); }
    #[test] fn expands_variables() {
        let words = tokenize_with(r#"echo $USER "hello ${USER}""#, |key| (key == "USER").then(|| "cris".to_owned())).unwrap();
        assert_eq!(words, vec!["echo", "cris", "hello cris"]);
    }
    #[test] fn single_quotes_disable_expansion() {
        let words = tokenize_with("echo '$USER'", |key| Some(format!("value-{key}"))).unwrap();
        assert_eq!(words, vec!["echo", "$USER"]);
    }
    #[test] fn missing_variables_expand_to_empty() {
        assert_eq!(tokenize_with("echo $MISSING", |_| None).unwrap(), vec!["echo", ""]);
    }
    #[test]
    fn expands_last_command_status() {
        let words = tokenize_with("echo $?", |key| (key == "VYSH_STATUS").then(|| "7".to_owned())).unwrap();
        assert_eq!(words, vec!["echo", "7"]);
    }\n    #[test] fn expands_home() {
        assert_eq!(tokenize_with("cd ~/docs", |_| Some("/home/test".to_owned())).unwrap(), vec!["cd", "/home/test/docs"]);
    }
}
) => { chars.next(); output.push_str(&std::process::id().to_string()); }
        Some(other) => { output.push('$'); output.push(other); chars.next(); }
        None => output.push('$'),
    }
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch == '_' || ch.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::{tokenize, tokenize_with};

    #[test] fn splits_simple_arguments() {
        assert_eq!(tokenize("echo hello world").unwrap(), vec!["echo", "hello", "world"]);
    }
    #[test] fn keeps_quoted_spaces() {
        assert_eq!(tokenize("echo \"hello world\"").unwrap(), vec!["echo", "hello world"]);
    }
    #[test] fn keeps_empty_quoted_argument() {
        assert_eq!(tokenize("echo ''").unwrap(), vec!["echo", ""]);
    }
    #[test] fn rejects_unmatched_quotes() { assert!(tokenize("echo 'unfinished").is_err()); }
    #[test] fn expands_variables() {
        let words = tokenize_with(r#"echo $USER "hello ${USER}""#, |key| (key == "USER").then(|| "cris".to_owned())).unwrap();
        assert_eq!(words, vec!["echo", "cris", "hello cris"]);
    }
    #[test] fn single_quotes_disable_expansion() {
        let words = tokenize_with("echo '$USER'", |key| Some(format!("value-{key}"))).unwrap();
        assert_eq!(words, vec!["echo", "$USER"]);
    }
    #[test] fn missing_variables_expand_to_empty() {
        assert_eq!(tokenize_with("echo $MISSING", |_| None).unwrap(), vec!["echo", ""]);
    }
    #[test] fn expands_home() {
        assert_eq!(tokenize_with("cd ~/docs", |_| Some("/home/test".to_owned())).unwrap(), vec!["cd", "/home/test/docs"]);
    }
}
