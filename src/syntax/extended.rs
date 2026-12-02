//! Basic lexical profiles for additional text formats. No parser or LSP required.
use super::{
    Kind, Language, MAX_SPANS, Span, block_comment, code_token, line_end, markup_tag, number_end,
    push, quoted, through, word_end,
};
use Kind::{Attribute, Comment, Function, Keyword, Number, Plain, String, Type};
use Language::{
    Batch, C, CSharp, Cpp, Css, Dockerfile, Env, GitIgnore, Go, Html, Ini, Java, JavaScript, Json,
    Log, Lua, Makefile, Markdown, Php, PowerShell, Python, Rust, Scss, Shell, Sql, Toml,
    TypeScript, Xml, Yaml,
};

pub(super) fn supports(language: Language) -> bool {
    !matches!(
        language,
        Language::Plain | Rust | Php | JavaScript | TypeScript | Html | Css | Json
    )
}

// Keyword tables deliberately classify only common lexical constructs.
fn keywords(language: Language) -> &'static str {
    match language {
        Python => {
            "and as assert async await break class continue def del elif else except False finally for from global if import in is lambda None nonlocal not or pass raise return True try while with yield match case"
        }
        C | Cpp => {
            "alignas alignof asm auto bool break case catch class const constexpr consteval constinit continue default delete do else enum explicit extern false for friend goto if inline namespace new noexcept nullptr operator private protected public register restrict return sizeof static struct switch template this throw true try typedef typename union using virtual volatile while"
        }
        CSharp => {
            "abstract as async await base break case catch checked class const continue default delegate do else enum event false finally fixed for foreach if in interface internal is lock namespace new null out override params private protected public readonly record ref return sealed static struct switch this throw true try typeof unchecked unsafe using var virtual void while yield"
        }
        Java => {
            "abstract assert break case catch class const continue default do else enum extends false final finally for if implements import instanceof interface native new null package private protected public record return sealed static super switch synchronized this throw throws transient true try var volatile while yield"
        }
        Go => {
            "break case chan const continue default defer else fallthrough false for func go goto if import interface map nil package range return select struct switch true type var"
        }
        Lua => {
            "and break do else elseif end false for function goto if in local nil not or repeat return then true until while"
        }
        Sql => {
            "add all alter and as asc begin between by case check column commit constraint create cross database default delete desc distinct drop else end exists false foreign from full group having in index inner insert into is join left like limit not null offset on or order outer primary references right rollback select set table then transaction true truncate union unique update values view when where with"
        }
        Shell => {
            "case do done elif else esac export fi for function if in local readonly return select then time trap until while unset"
        }
        PowerShell => {
            "begin break catch class continue data do dynamicparam else elseif end exit filter finally for foreach function if in param process return switch throw trap try until using while true false null"
        }
        Batch => {
            "call cd chdir cls echo endlocal exit for goto if in not pause rem set setlocal shift start title"
        }
        Dockerfile => {
            "add arg cmd copy entrypoint env expose from healthcheck label maintainer onbuild run shell stopsignal user volume workdir as"
        }
        Toml | Yaml | Ini | Env => "true false null yes no on off",
        Log => "trace debug info notice warn warning error fatal critical panic",
        _ => "",
    }
}

fn types(language: Language) -> &'static str {
    match language {
        Python => "bool bytes dict float int list object set str tuple",
        C | Cpp => "char double float int long short signed unsigned void size_t wchar_t",
        CSharp => {
            "bool byte char decimal double float int long object sbyte short string uint ulong ushort"
        }
        Java => "boolean byte char double float int long short void String",
        Go => {
            "any bool byte complex64 complex128 error float32 float64 int int8 int16 int32 int64 rune string uint uint8 uint16 uint32 uint64 uintptr"
        }
        Sql => {
            "bigint binary blob boolean char date datetime decimal double float int integer numeric real text time timestamp varchar"
        }
        _ => "",
    }
}

fn config(language: Language) -> bool {
    matches!(language, Toml | Yaml | Ini | Env)
}

fn insensitive(language: Language) -> bool {
    matches!(language, Sql | PowerShell | Batch | Dockerfile | Log | Ini)
}

fn classify(language: Language, word: &str, rest: &str) -> Kind {
    let same = |item: &str| {
        if insensitive(language) {
            item.eq_ignore_ascii_case(word)
        } else {
            item == word
        }
    };
    // Keys take precedence over values in structured configuration files.
    if (config(language)
        && rest
            .trim_start_matches([' ', '\t'])
            .starts_with(if language == Yaml { ':' } else { '=' }))
        || (language == Makefile && rest.trim_start_matches([' ', '\t']).starts_with([':', '=']))
        || (matches!(language, Shell | PowerShell | Makefile) && word.starts_with('$'))
    {
        Attribute
    } else if keywords(language).split_ascii_whitespace().any(same) {
        Keyword
    } else if types(language).split_ascii_whitespace().any(same) {
        Type
    } else if matches!(
        language,
        Python | C | Cpp | CSharp | Java | Go | Lua | Sql | PowerShell
    ) && rest.trim_start_matches([' ', '\t']).starts_with('(')
    {
        Function
    } else {
        Plain
    }
}

fn token(
    language: Language,
    text: &str,
    i: usize,
    fence: &mut Option<char>,
    at_line_start: bool,
) -> (usize, Kind) {
    let rest = &text[i..];
    let c = rest.chars().next().unwrap();
    if language == GitIgnore {
        let end = line_end(text, i);
        if end > i {
            return (
                end,
                if c == '#' {
                    Comment
                } else if c == '!' {
                    Keyword
                } else {
                    Attribute
                },
            );
        }
    }
    if language == Markdown {
        if matches!(c, '`' | '~')
            && (rest.starts_with("```") || rest.starts_with("~~~"))
            && at_line_start
        {
            let end = line_end(text, i);
            if fence.is_none() {
                *fence = Some(c);
            } else if *fence == Some(c) {
                *fence = None;
            }
            return (end, Keyword);
        }
        if fence.is_some() {
            let end = line_end(text, i);
            if end > i {
                return (end, String);
            }
        }
        if c == '#' && at_line_start {
            return (line_end(text, i), Keyword);
        }
        if c == '`' {
            let len = rest[1..].find(['`', '\n']).map_or(text.len(), |n| {
                let end = i + 1 + n;
                if text.as_bytes()[end] == b'`' {
                    end + 1
                } else {
                    end
                }
            });
            return (len, String);
        }
        if rest.starts_with("<!--") {
            return (through(text, i + 4, "-->"), Comment);
        }
        if c == '[' {
            // Bound lookahead for incomplete links on very long lines.
            let end = rest.char_indices().nth(256).map_or(rest.len(), |(n, _)| n);
            let sample = &rest[..end];
            let sample = sample.split('\n').next().unwrap_or_default();
            if let Some(n) = sample.find(']') {
                return (i + n + 1, Attribute);
            }
        }
        if matches!(c, '*' | '_' | '>' | '-' | '+') {
            return (i + c.len_utf8(), Keyword);
        }
        return (i + c.len_utf8(), Plain);
    }
    if language == Scss {
        if rest.starts_with("//") {
            return (line_end(text, i), Comment);
        }
        if c == '$' {
            return (word_end(text, i, true), Attribute);
        }
        if c == '@' {
            return (word_end(text, i + 1, true), Keyword);
        }
        return code_token(Css, text, i);
    }
    let c_family = matches!(language, C | Cpp | CSharp | Java | Go);
    if (c_family && rest.starts_with("//"))
        || (matches!(
            language,
            Python | Shell | PowerShell | Toml | Yaml | Ini | Env | Dockerfile | Makefile
        ) && c == '#')
        || (matches!(language, Lua | Sql)
            && rest.starts_with("--")
            && !(language == Lua && rest.starts_with("--[[")))
        || (language == Ini && c == ';')
        || (language == Batch
            && (rest.starts_with("::")
                || rest.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("rem"))
                    && rest[3..].starts_with(char::is_whitespace))
            && at_line_start)
    {
        return (line_end(text, i), Comment);
    }
    if matches!(language, C | Cpp) && c == '#' && at_line_start {
        return (line_end(text, i), Keyword);
    }
    if (c_family || language == Sql) && rest.starts_with("/*") {
        return (block_comment(text, i, false), Comment);
    }
    if language == PowerShell && rest.starts_with("<#") {
        return (through(text, i + 2, "#>"), Comment);
    }
    if language == Lua {
        if rest.starts_with("--[[") {
            return (through(text, i + 4, "]]"), Comment);
        }
        if rest.starts_with("[[") {
            return (through(text, i + 2, "]]"), String);
        }
    }
    if matches!(language, Toml | Ini) && c == '[' && at_line_start {
        let end = line_end(text, i);
        if let Some(n) = text[i..end].rfind(']') {
            return (i + n + 1, Type);
        }
    }
    if matches!(language, Python | Toml) && (rest.starts_with("\"\"\"") || rest.starts_with("'''"))
    {
        return (through(text, i + 3, &rest[..3]), String);
    }
    if language == Batch && c == '%' {
        let end = line_end(text, i);
        if let Some(n) = text[i + 1..end].find('%') {
            return (i + n + 2, Attribute);
        }
    }
    if c == '"'
        || (c == '\'' && !matches!(language, Batch | Log))
        || (c == '`' && matches!(language, Go | Sql | Shell))
    {
        // Single quotes in shell and TOML, and Go raw strings, are literal.
        let escapes =
            !(c == '\'' && matches!(language, Shell | Toml | Sql) || c == '`' && language == Go);
        return (quoted(text, i, escapes), String);
    }
    if c.is_ascii_digit() {
        return (number_end(text, i), Number);
    }
    if c.is_alphabetic() || c == '_' || c == '$' {
        let end = word_end(text, i, config(language) || language == Makefile);
        return (end, classify(language, &text[i..end], &text[end..]));
    }
    if c.is_whitespace() {
        return (text.len() - rest.trim_start().len(), Plain);
    }
    (i + c.len_utf8(), Plain)
}

pub(super) fn tokenize(language: Language, text: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut i = 0;
    let mut fence = None;
    let mut at_line_start = true;
    while i < text.len() {
        let start = i;
        if language == Xml {
            if text[i..].starts_with("<![CDATA[") {
                i = through(text, i + 9, "]]>");
                push(&mut spans, i, String);
            } else if let Some(end) = markup_tag(text, i, &mut spans) {
                i = end;
            } else {
                i += text[i..].chars().next().unwrap().len_utf8();
                push(&mut spans, i, Plain);
            }
        } else {
            let (end, kind) = token(language, text, i, &mut fence, at_line_start);
            i = end;
            push(&mut spans, i, kind);
        }
        let consumed = &text[start..i];
        at_line_start = if let Some((_, tail)) = consumed.rsplit_once('\n') {
            tail.trim().is_empty()
        } else {
            at_line_start && consumed.trim().is_empty()
        };
        if spans.len() > MAX_SPANS {
            return Vec::new();
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extended_tokens_and_utf8_coverage() {
        for (language, text, needle, expected) in [
            (
                Python,
                "def saudação():\n    return '''Olá'''",
                "def",
                Keyword,
            ),
            (C, "#include <stdio.h>\nint main() {}", "int", Type),
            (Cpp, "class App {};", "class", Keyword),
            (CSharp, "public string Nome = \"Olá\";", "string", Type),
            (Java, "class App { String nome; }", "String", Type),
            (Go, "package main\nvar x = `Olá`", "Olá", String),
            (
                Lua,
                "--[[ comentário ]]\nlocal nome = 'Olá'",
                "comentário",
                Comment,
            ),
            (Sql, "SELECT nome FROM app -- comentário", "SELECT", Keyword),
            (Shell, "#!/bin/sh\necho $nome", "$nome", Attribute),
            (
                PowerShell,
                "<# comentário #>\nfunction Teste {}",
                "comentário",
                Comment,
            ),
            (Batch, "REM comentário\necho %NOME%", "%NOME%", Attribute),
            (Markdown, "# Título\n```rs\nlet x = 2;\n```", "let", String),
            (Toml, "[package]\nname = 'Olá'", "name", Attribute),
            (Yaml, "nome: 'Olá'\nativo: true", "nome", Attribute),
            (Ini, "[app]\nnome=Olá", "[app]", Type),
            (Env, "APP_NAME=\"Olá\"", "APP_NAME", Attribute),
            (
                Xml,
                "<app nome=\"Olá\"><![CDATA[a < b]]></app>",
                "a < b",
                String,
            ),
            (Scss, "$cor: #ffffff;\n// comentário", "$cor", Attribute),
            (Dockerfile, "FROM rust:1\nRUN echo Olá", "FROM", Keyword),
            (Makefile, "all:\n\techo Olá", "all", Attribute),
            (
                GitIgnore,
                "# comentário\n*.log\n!keep.log",
                "*.log",
                Attribute,
            ),
            (Log, "2026-12-01 ERROR Olá", "ERROR", Keyword),
        ] {
            let spans = tokenize(language, text);
            let offset = text.find(needle).unwrap();
            assert_eq!(
                spans.iter().find(|span| span.end > offset).unwrap().kind,
                expected,
                "{language:?}"
            );
            for sample in [
                text,
                "",
                "\nç😊\n",
                "\"não terminado",
                "'",
                "#",
                "[",
                "$",
                "```",
            ] {
                let spans = tokenize(language, sample);
                let mut start = 0;
                for span in spans {
                    assert!(span.end > start && sample.is_char_boundary(span.end));
                    start = span.end;
                }
                assert_eq!(start, sample.len(), "{language:?}");
            }
        }
    }
}
