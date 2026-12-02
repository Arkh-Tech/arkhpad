use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Plain,
    Rust,
    Php,
    JavaScript,
    TypeScript,
    Html,
    Css,
    Json,
    Python,
    C,
    Cpp,
    CSharp,
    Java,
    Go,
    Lua,
    Sql,
    Shell,
    PowerShell,
    Batch,
    Markdown,
    Toml,
    Yaml,
    Ini,
    Env,
    Xml,
    Scss,
    Dockerfile,
    Makefile,
    GitIgnore,
    Log,
}

impl Language {
    pub const ALL: [Self; 30] = [
        Self::Plain,
        Self::Batch,
        Self::C,
        Self::Cpp,
        Self::CSharp,
        Self::Css,
        Self::Dockerfile,
        Self::Env,
        Self::GitIgnore,
        Self::Go,
        Self::Html,
        Self::Ini,
        Self::Java,
        Self::JavaScript,
        Self::Json,
        Self::Log,
        Self::Lua,
        Self::Makefile,
        Self::Markdown,
        Self::Php,
        Self::PowerShell,
        Self::Python,
        Self::Rust,
        Self::Scss,
        Self::Shell,
        Self::Sql,
        Self::Toml,
        Self::TypeScript,
        Self::Xml,
        Self::Yaml,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Plain => "Texto simples",
            Self::Batch => "Batch",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::CSharp => "C#",
            Self::Css => "CSS",
            Self::Dockerfile => "Dockerfile",
            Self::Env => ".env",
            Self::GitIgnore => "Git Ignore",
            Self::Go => "Go",
            Self::Html => "HTML",
            Self::Ini => "INI",
            Self::Java => "Java",
            Self::JavaScript => "JavaScript",
            Self::Json => "JSON",
            Self::Log => "Log",
            Self::Lua => "Lua",
            Self::Makefile => "Makefile",
            Self::Markdown => "Markdown",
            Self::Php => "PHP",
            Self::PowerShell => "PowerShell",
            Self::Python => "Python",
            Self::Rust => "Rust",
            Self::Scss => "SCSS",
            Self::Shell => "Shell / Bash",
            Self::Sql => "SQL",
            Self::Toml => "TOML",
            Self::TypeScript => "TypeScript",
            Self::Xml => "XML",
            Self::Yaml => "YAML",
        }
    }

    pub fn detect(path: Option<&Path>) -> Self {
        let Some(path) = path else {
            return Self::Plain;
        };
        if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
            let name = name.to_ascii_lowercase();
            match name.as_str() {
                ".gitignore" | ".dockerignore" | ".ignore" => return Self::GitIgnore,
                "makefile" | "gnumakefile" => return Self::Makefile,
                "dockerfile" | "containerfile" => return Self::Dockerfile,
                ".env" => return Self::Env,
                _ if name.starts_with(".env.") => return Self::Env,
                _ if name.starts_with("dockerfile.") || name.starts_with("containerfile.") => {
                    return Self::Dockerfile;
                }
                _ => {}
            }
        }
        let Some(extension) = path.extension().and_then(|extension| extension.to_str()) else {
            return Self::Plain;
        };
        match extension.to_ascii_lowercase().as_str() {
            "rs" => Self::Rust,
            "php" | "phtml" => Self::Php,
            "js" | "mjs" | "cjs" => Self::JavaScript,
            "ts" | "mts" | "cts" => Self::TypeScript,
            "html" | "htm" => Self::Html,
            "css" => Self::Css,
            "json" => Self::Json,
            "py" | "pyw" => Self::Python,
            "c" | "h" => Self::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => Self::Cpp,
            "cs" => Self::CSharp,
            "java" => Self::Java,
            "go" => Self::Go,
            "lua" => Self::Lua,
            "sql" => Self::Sql,
            "sh" | "bash" | "zsh" => Self::Shell,
            "ps1" | "psm1" | "psd1" => Self::PowerShell,
            "bat" | "cmd" => Self::Batch,
            "md" | "markdown" => Self::Markdown,
            "toml" => Self::Toml,
            "yaml" | "yml" => Self::Yaml,
            "ini" => Self::Ini,
            "env" => Self::Env,
            "xml" | "xhtml" | "svg" => Self::Xml,
            "scss" => Self::Scss,
            "mk" => Self::Makefile,
            "log" => Self::Log,
            _ => Self::Plain,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_choices_have_unique_labels() {
        for (i, language) in Language::ALL.iter().enumerate() {
            assert!(!language.label().is_empty());
            assert!(
                !Language::ALL[..i]
                    .iter()
                    .any(|other| other.label() == language.label())
            );
        }
    }

    #[test]
    fn detects_extensions_without_guessing_plain_text() {
        for (name, expected) in [
            ("main.RS", Language::Rust),
            ("index.php", Language::Php),
            ("script.mjs", Language::JavaScript),
            ("app.component.ts", Language::TypeScript),
            ("index.html", Language::Html),
            ("styles.css", Language::Css),
            ("config.json", Language::Json),
            ("notes.txt", Language::Plain),
            ("README", Language::Plain),
            ("archive.bin", Language::Plain),
            ("app.py", Language::Python),
            ("main.c", Language::C),
            ("main.hpp", Language::Cpp),
            ("App.cs", Language::CSharp),
            ("Main.java", Language::Java),
            ("main.go", Language::Go),
            ("main.lua", Language::Lua),
            ("query.sql", Language::Sql),
            ("run.sh", Language::Shell),
            ("run.ps1", Language::PowerShell),
            ("run.cmd", Language::Batch),
            ("README.md", Language::Markdown),
            ("Cargo.toml", Language::Toml),
            ("config.yml", Language::Yaml),
            ("config.ini", Language::Ini),
            (".env.local", Language::Env),
            ("config.xml", Language::Xml),
            ("style.scss", Language::Scss),
            ("Dockerfile.dev", Language::Dockerfile),
            ("Makefile", Language::Makefile),
            (".gitignore", Language::GitIgnore),
            ("app.log", Language::Log),
        ] {
            assert_eq!(Language::detect(Some(Path::new(name))), expected);
        }
        assert_eq!(Language::detect(None), Language::Plain);
    }
}
