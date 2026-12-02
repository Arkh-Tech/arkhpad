use super::Language;

#[path = "extended.rs"]
mod extended;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Keyword,
    String,
    Number,
    Comment,
    Function,
    Type,
    Attribute,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub end: usize,
    pub kind: Kind,
}

// Bound cache and layout work for unusually large or highly fragmented files.
pub const MAX_BYTES: usize = 512 * 1024;
const MAX_SPANS: usize = 32_768;

// The worker calls this entry point; the same limits apply to every language.
pub(crate) fn analyze(language: Language, text: &str) -> Vec<Span> {
    if language == Language::Plain || text.len() > MAX_BYTES {
        return Vec::new();
    }
    tokenize(language, text)
}

fn push(spans: &mut Vec<Span>, end: usize, kind: Kind) {
    if let Some(last) = spans.last_mut()
        && last.kind == kind
    {
        last.end = end;
    } else {
        spans.push(Span { end, kind });
    }
}

fn line_end(text: &str, start: usize) -> usize {
    text[start..].find('\n').map_or(text.len(), |n| start + n)
}

fn through(text: &str, start: usize, delimiter: &str) -> usize {
    text[start..]
        .find(delimiter)
        .map_or(text.len(), |n| start + n + delimiter.len())
}

fn block_comment(text: &str, start: usize, nested: bool) -> usize {
    if !nested {
        return through(text, start + 2, "*/");
    }
    let mut depth = 1;
    let mut i = start + 2;
    let bytes = text.as_bytes();
    while i + 1 < bytes.len() {
        match &bytes[i..i + 2] {
            b"/*" => {
                depth += 1;
                i += 2;
            }
            b"*/" => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return i;
                }
            }
            _ => i += 1,
        }
    }
    text.len()
}

fn quoted(text: &str, start: usize, escapes: bool) -> usize {
    let bytes = text.as_bytes();
    let quote = bytes[start];
    let mut i = start + 1;
    while i < bytes.len() {
        if escapes && bytes[i] == b'\\' {
            i = (i + 2).min(bytes.len());
        } else if bytes[i] == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }
    text.len()
}

// Raw Rust strings, including byte strings, do not interpret backslash escapes.
fn raw_rust(text: &str) -> Option<usize> {
    let rest = text.strip_prefix("br").or_else(|| text.strip_prefix('r'))?;
    let hashes = rest.bytes().take_while(|&b| b == b'#').count();
    if hashes > 255 || rest.as_bytes().get(hashes) != Some(&b'"') {
        return None;
    }
    let start = text.len() - rest.len() + hashes + 1;
    Some(through(text, start, &format!("\"{}", "#".repeat(hashes))))
}

fn rust_char(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('\'')?;
    let first = rest.chars().next()?;
    if first == '\\' {
        // Bound the lookahead to the maximum size of a valid Rust escape.
        let limit = text.char_indices().nth(16).map_or(text.len(), |(i, _)| i);
        let sample = &text[..limit];
        let end = quoted(sample, 0, true);
        return (end > 3 && sample[..end].ends_with('\'') && !sample[..end].contains('\n'))
            .then_some(end);
    }
    let end = 1 + first.len_utf8();
    (first != '\n' && first != '\'' && text.as_bytes().get(end) == Some(&b'\'')).then_some(end + 1)
}

fn word_end(text: &str, start: usize, css: bool) -> usize {
    let mut end = start;
    for c in text[start..].chars() {
        if c.is_alphanumeric() || c == '_' || c == '$' || (css && c == '-') {
            end += c.len_utf8();
        } else {
            break;
        }
    }
    end
}

fn number_end(text: &str, start: usize) -> usize {
    let b = text.as_bytes();
    let mut i = start;
    if b.get(i) == Some(&b'0')
        && matches!(b.get(i + 1), Some(b'x' | b'X' | b'b' | b'B' | b'o' | b'O'))
    {
        i += 2;
        while b
            .get(i)
            .is_some_and(|c| c.is_ascii_hexdigit() || *c == b'_')
        {
            i += 1;
        }
        return i;
    }
    while b.get(i).is_some_and(|c| c.is_ascii_digit() || *c == b'_') {
        i += 1;
    }
    if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while b.get(i).is_some_and(|c| c.is_ascii_digit() || *c == b'_') {
            i += 1;
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let mut next = i + 1;
        if matches!(b.get(next), Some(b'+' | b'-')) {
            next += 1;
        }
        if b.get(next).is_some_and(u8::is_ascii_digit) {
            i = next + 1;
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
    }
    i
}

fn classify_word(language: Language, word: &str, rest: &str) -> Kind {
    use Kind::{Attribute, Function, Keyword, Plain, Type};
    use Language::{Css, JavaScript, Json, Php, Rust, TypeScript};
    let lower;
    let word = if language == Php {
        lower = word.to_ascii_lowercase();
        lower.as_str()
    } else {
        word
    };
    let keyword = match language {
        Rust => matches!(
            word,
            "as" | "async"
                | "await"
                | "break"
                | "const"
                | "continue"
                | "crate"
                | "dyn"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "self"
                | "static"
                | "struct"
                | "super"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
        ),
        Php => matches!(
            word,
            "abstract"
                | "and"
                | "array"
                | "as"
                | "break"
                | "case"
                | "catch"
                | "class"
                | "clone"
                | "const"
                | "continue"
                | "declare"
                | "default"
                | "do"
                | "echo"
                | "else"
                | "elseif"
                | "empty"
                | "enum"
                | "extends"
                | "false"
                | "final"
                | "finally"
                | "fn"
                | "for"
                | "foreach"
                | "function"
                | "global"
                | "if"
                | "implements"
                | "include"
                | "include_once"
                | "interface"
                | "isset"
                | "match"
                | "namespace"
                | "new"
                | "null"
                | "or"
                | "print"
                | "private"
                | "protected"
                | "public"
                | "readonly"
                | "require"
                | "require_once"
                | "return"
                | "static"
                | "switch"
                | "throw"
                | "trait"
                | "true"
                | "try"
                | "unset"
                | "use"
                | "while"
                | "yield"
        ),
        JavaScript | TypeScript => {
            matches!(
                word,
                "as" | "async"
                    | "await"
                    | "break"
                    | "case"
                    | "catch"
                    | "class"
                    | "const"
                    | "continue"
                    | "debugger"
                    | "default"
                    | "delete"
                    | "do"
                    | "else"
                    | "export"
                    | "extends"
                    | "false"
                    | "finally"
                    | "for"
                    | "from"
                    | "function"
                    | "if"
                    | "import"
                    | "in"
                    | "instanceof"
                    | "let"
                    | "new"
                    | "null"
                    | "of"
                    | "return"
                    | "static"
                    | "super"
                    | "switch"
                    | "this"
                    | "throw"
                    | "true"
                    | "try"
                    | "typeof"
                    | "undefined"
                    | "var"
                    | "void"
                    | "while"
                    | "yield"
            ) || (language == TypeScript
                && matches!(
                    word,
                    "abstract"
                        | "declare"
                        | "enum"
                        | "implements"
                        | "interface"
                        | "keyof"
                        | "namespace"
                        | "private"
                        | "protected"
                        | "public"
                        | "readonly"
                        | "satisfies"
                        | "type"
                ))
        }
        Json => matches!(word, "true" | "false" | "null"),
        _ => false,
    };
    if keyword {
        return Keyword;
    }
    let primitive = match language {
        Rust => matches!(
            word,
            "bool"
                | "char"
                | "str"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "f32"
                | "f64"
                | "Self"
        ),
        Php => matches!(
            word,
            "bool"
                | "float"
                | "int"
                | "string"
                | "mixed"
                | "object"
                | "void"
                | "never"
                | "iterable"
                | "callable"
        ),
        TypeScript => matches!(
            word,
            "any"
                | "bigint"
                | "boolean"
                | "never"
                | "number"
                | "object"
                | "string"
                | "symbol"
                | "unknown"
        ),
        _ => false,
    };
    let next = rest.trim_start();
    if primitive {
        Type
    } else if (language == Php && word.starts_with('$'))
        || (language == Css && next.starts_with(':'))
    {
        Attribute
    } else if language != Json
        && (next.starts_with('(') || (language == Rust && next.starts_with('!')))
    {
        Function
    } else if matches!(language, Rust | TypeScript) && word.starts_with(char::is_uppercase) {
        Type
    } else {
        Plain
    }
}

fn code_token(language: Language, text: &str, i: usize) -> (usize, Kind) {
    use Kind::*;
    let rest = &text[i..];
    let c = rest.chars().next().unwrap();
    if language != Language::Json {
        if (language != Language::Css && rest.starts_with("//"))
            || (language == Language::Php && rest.starts_with('#') && !rest.starts_with("#["))
        {
            let mut end = line_end(text, i);
            if language == Language::Php
                && let Some(offset) = text[i..end].find("?>")
            {
                end = i + offset;
            }
            return (end, Comment);
        }
        if rest.starts_with("/*") {
            return (block_comment(text, i, language == Language::Rust), Comment);
        }
    }
    if language == Language::Rust {
        if let Some(n) = raw_rust(rest) {
            return (i + n, String);
        }
        if c == '\''
            && let Some(n) = rust_char(rest)
        {
            return (i + n, String);
        }
    }
    if c == '"'
        || (c == '\'' && !matches!(language, Language::Rust | Language::Json))
        || (c == '`'
            && matches!(
                language,
                Language::JavaScript | Language::TypeScript | Language::Php
            ))
    {
        let end = quoted(text, i, true);
        let kind = if language == Language::Json && text[end..].trim_start().starts_with(':') {
            Attribute
        } else {
            String
        };
        return (end, kind);
    }
    if language == Language::Css && c == '#' {
        let end = i + 1 + rest[1..].bytes().take_while(u8::is_ascii_hexdigit).count();
        if end > i + 1
            && matches!(end - i - 1, 3 | 4 | 6 | 8)
            && !text[end..].starts_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return (end, Number);
        }
    }
    if c.is_ascii_digit() {
        return (number_end(text, i), Number);
    }
    if c.is_alphabetic() || c == '_' || c == '$' || (language == Language::Css && c == '-') {
        let end = word_end(text, i, language == Language::Css);
        return (end, classify_word(language, &text[i..end], &text[end..]));
    }
    // Batch whitespace, avoiding a quadratic trim_start for long gaps.
    if c.is_whitespace() {
        let end = text[i..].trim_start();
        return (text.len() - end.len(), Plain);
    }
    (i + c.len_utf8(), Plain)
}

fn php_open(rest: &str) -> Option<usize> {
    if rest
        .get(..5)
        .is_some_and(|tag| tag.eq_ignore_ascii_case("<?php"))
        && !rest[5..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
    {
        Some(5)
    } else if rest.starts_with("<?=") {
        Some(3)
    } else {
        None
    }
}

fn markup_tag(text: &str, i: usize, spans: &mut Vec<Span>) -> Option<usize> {
    let rest = &text[i..];
    if rest.starts_with("<!--") {
        let end = through(text, i + 4, "-->");
        push(spans, end, Kind::Comment);
        return Some(end);
    }
    if !rest.starts_with('<')
        || !rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
    {
        return None;
    }
    let mut pos = i + 1;
    // Tag name and opening punctuation share the keyword color.
    while let Some(c) = text[pos..].chars().next() {
        if c.is_whitespace() || matches!(c, '>' | '\'' | '"' | '=') {
            break;
        }
        pos += c.len_utf8();
    }
    push(spans, pos, Kind::Keyword);
    while pos < text.len() {
        if spans.len() > MAX_SPANS {
            return Some(text.len());
        }
        let c = text[pos..].chars().next().unwrap();
        let (end, kind) = match c {
            '>' => {
                push(spans, pos + 1, Kind::Keyword);
                return Some(pos + 1);
            }
            '\'' | '"' => (quoted(text, pos, false), Kind::String),
            '/' => (pos + 1, Kind::Keyword),
            '=' => (pos + 1, Kind::Plain),
            c if c.is_whitespace() => (text.len() - text[pos..].trim_start().len(), Kind::Plain),
            _ => {
                let mut end = pos;
                for c in text[pos..].chars() {
                    if c.is_whitespace() || matches!(c, '>' | '/' | '=' | '\'' | '"') {
                        break;
                    }
                    end += c.len_utf8();
                }
                (end, Kind::Attribute)
            }
        };
        push(spans, end, kind);
        pos = end;
    }
    Some(pos)
}

fn tokenize(language: Language, text: &str) -> Vec<Span> {
    if extended::supports(language) {
        return extended::tokenize(language, text);
    }
    let mut spans = Vec::new();
    let mut i = 0;
    let mut php_code = false;
    while i < text.len() {
        if language == Language::Php
            && let Some(n) = php_open(&text[i..])
            && !php_code
        {
            php_code = true;
            i += n;
            push(&mut spans, i, Kind::Keyword);
        } else if language == Language::Php && php_code && text[i..].starts_with("?>") {
            php_code = false;
            i += 2;
            push(&mut spans, i, Kind::Keyword);
        } else if language == Language::Html || (language == Language::Php && !php_code) {
            if let Some(end) = markup_tag(text, i, &mut spans) {
                i = end;
            } else {
                i += text[i..].chars().next().unwrap().len_utf8();
                push(&mut spans, i, Kind::Plain);
            }
        } else {
            let (end, kind) = code_token(language, text, i);
            i = end;
            push(&mut spans, i, kind);
        }
        if spans.len() > MAX_SPANS {
            return Vec::new();
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind_at(spans: &[Span], offset: usize) -> Kind {
        spans.iter().find(|span| span.end > offset).unwrap().kind
    }

    #[test]
    fn utf8_and_incomplete_input_keep_valid_coverage() {
        for language in [
            Language::Rust,
            Language::Php,
            Language::JavaScript,
            Language::TypeScript,
            Language::Html,
            Language::Css,
            Language::Json,
        ] {
            for text in [
                "",
                "Olá\n/* ç 😊",
                "<?php $nome = 'Olá'; ?>",
                "<a href=\"ação",
                "fn main() { let x = r#\"ç\"#; }",
                "{\"ação\": 1.2e-3}",
                "'a 'é' ",
                "// comentário\n",
                "\\😊",
                "<>",
                "<a = >",
                "0x 1..2 1e+",
            ] {
                let spans = tokenize(language, text);
                let mut previous = 0;
                for span in spans {
                    assert!(span.end > previous && text.is_char_boundary(span.end));
                    previous = span.end;
                }
                assert_eq!(previous, text.len());
            }
        }
    }

    #[test]
    fn highlights_expected_tokens() {
        for (language, text, needle, kind) in [
            (
                Language::Rust,
                "let nome = r#\"Olá\"#;",
                "let",
                Kind::Keyword,
            ),
            (
                Language::Rust,
                "/* outer /* nested */ fim */ let x = 1;",
                "fim",
                Kind::Comment,
            ),
            (Language::Rust, "let x = r#\"Olá\"#;", "Olá", Kind::String),
            (
                Language::Php,
                "<p>Olá</p><?php echo $nome; ?>",
                "echo",
                Kind::Keyword,
            ),
            (
                Language::Php,
                "<?php $nome = 'Olá'; ?>",
                "$nome",
                Kind::Attribute,
            ),
            (Language::JavaScript, "const x = 12;", "12", Kind::Number),
            (
                Language::TypeScript,
                "interface App {}",
                "interface",
                Kind::Keyword,
            ),
            (
                Language::Html,
                "<a href=\"link\">texto</a>",
                "href",
                Kind::Attribute,
            ),
            (
                Language::Html,
                "<a href=\"link\">texto</a>",
                "texto",
                Kind::Plain,
            ),
            (
                Language::Css,
                "a { color: #ff00aa; }",
                "color",
                Kind::Attribute,
            ),
            (
                Language::Json,
                "{\"nome\": \"Olá\", \"ok\": true}",
                "nome",
                Kind::Attribute,
            ),
            (
                Language::Json,
                "{\"nome\": \"Olá\", \"ok\": true}",
                "Olá",
                Kind::String,
            ),
        ] {
            let spans = tokenize(language, text);
            assert_eq!(kind_at(&spans, text.find(needle).unwrap()), kind);
        }
    }

    #[test]
    fn analysis_preserves_language_and_limits() {
        assert_eq!(kind_at(&analyze(Language::Rust, "let"), 0), Kind::Keyword);
        assert_eq!(kind_at(&analyze(Language::Rust, "abc"), 0), Kind::Plain);
        assert_eq!(kind_at(&analyze(Language::Json, "let"), 0), Kind::Plain);
        assert!(analyze(Language::Plain, "let").is_empty());
        assert!(analyze(Language::Rust, &"x".repeat(MAX_BYTES + 1)).is_empty());
        assert!(analyze(Language::Rust, &"let x ".repeat(MAX_SPANS)).is_empty());
    }
}
