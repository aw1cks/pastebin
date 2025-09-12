use inkjet::{formatter, theme, InkjetError, Language, ThemeError};
use phf::phf_map;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum HighlighterError {
    #[error("Unknown theme")]
    UnknownTheme,

    #[error("Theming error: {0}")]
    ThemeError(#[from] ThemeError),

    #[error("Highlighting error: {0}")]
    Highlighting(#[from] InkjetError),
}

pub(crate) static MIME_LANG: phf::Map<&'static str, Language> = phf_map! {
    "text/x-ada" => Language::Ada,
    //"text/x-apache-conf" => Language::ApacheConf,
    //"text/x-applescript" => Language::AppleScript,
    //"text/x-arduino" => Language::Arduino,
    "text/x-asm" => Language::Asm,
    //"text/x-asciidoc" => Language::AsciiDoc,
    "application/x-awk" => Language::Awk,
    "application/x-sh" => Language::Bash,
    "text/x-sh" => Language::Bash,
    //"application/x-batch" => Language::Batch,
    // Language::Bibtex
    "text/x-bicep" => Language::Bicep,
    // Language::Blueprint
    "text/x-c" => Language::C,
    "text/x-csrc" => Language::C,
    "text/x-csharp" => Language::CSharp,
    // Language::Capnp
    "text/x-c++" => Language::Cpp,
    "text/x-c++src" => Language::Cpp,
    "text/x-clojure" => Language::Clojure,
    //"text/x-cmake" => Language::CMake,
    //"text/x-cobol" => Language::Cobol,
    "text/x-css" => Language::Css,
    //"text/csv" => Language::Csv,
    "text/x-cue" => Language::Cue,
    // Language::D
    "text/x-dart" => Language::Dart,
    "text/x-diff" => Language::Diff,
    "text/x-git-diff" => Language::Diff,
    "text/x-patch" => Language::Diff,
    //"text/x-django" => Language::Django,
    //"text/x-jinja" => Language::Django,
    //"text/x-dns-zone-file" => Language::DnsZoneFile,
    "text/x-dockerfile" => Language::Dockerfile,
    //"text/vnd.graphviz" => Language::Dot,
    // Language::Eex
    // Language::Elisp
    // Language::Elixir
    "text/x-elm" => Language::Elm,
    //"application/x-erb" => Language::Erb,
    "text/x-erlang" => Language::Erlang,
    // Language::Fish
    // Language::Forth
    //"text/x-fsharp" => Language::FSharp,
    "text/x-fortran" => Language::Fortran,
    "text/x-gdscript" => Language::Gdscript,
    //"text/x-gherkin" => Language::Gherkin,
    "text/x-glsl" => Language::Glsl,
    "text/x-go" => Language::Go,
    //"application/graphql" => Language::GraphQl,
    //"text/x-groovy" => Language::Groovy,
    "text/x-haskell" => Language::Haskell,
    "text/x-hcl" => Language::Hcl,
    // Language::Heex
    //"text/x-hlsl" => Language::Hlsl,
    "text/html" => Language::Html,
    //"text/http" => Language::Http,
    "text/inf" => Language::Ini,
    "text/x-ini" => Language::Ini,
    "text/x-java" => Language::Java,
    "application/javascript" => Language::Javascript,
    "text/javascript" => Language::Javascript,
    "application/json" => Language::Json,
    //"application/json5" => Language::Json5,
    "text/jsx" => Language::Jsx,
    "text/x-julia" => Language::Julia,
    "text/x-kotlin" => Language::Kotlin,
    "text/x-latex" => Language::Latex,
    //"text/x-lisp" => Language::Lisp,
    //"textext/x-liquid" => Language::Liquid,
    //"text/x-log-file" => Language::LogFile,
    "text/x-lua" => Language::Lua,
    "text/x-makefile" => Language::Make,
    //"text/markdown" => Language::MarkDown,
    //"text/markup" => Language::MarkUp,
    //"text/x-matlab" => Language::MatLab,
    //"text/x-mermaid" => Language::Mermaid,
    // Language::Meson
    //"text/x-nginx-conf" => Language::NginxConf,
    "text/x-nix" => Language::Nix,
    "text/x-objectivec" => Language::ObjectiveC,
    //"text/x-ocaml" => Language::OCaml,
    // Language::OCamlInterface
    // Language::OpenScad
    "text/x-pascal" => Language::Pascal,
    //"text/x-perl" => Language::Perl,
    "application/x-httpd-php" => Language::Php,
    "text/x-php" => Language::Php,
    //"text/x-phpdoc" => Language::PhpDoc,
    //"text/x-plantuml" => Language::PlantUml,
    //"text/x-plsql" => Language::PlSql,
    //"text/x-powershell" => Language::PowerShell,
    //"text/x-prolog" => Language::ProLog,
    //"text/x-promql" => Language::PromQl,
    //"text/x-properties" => Language::Properties,
    "text/x-protobuf" => Language::ProtoBuf,
    //"text/x-puppet" => Language::Puppet,
    "application/x-python" => Language::Python,
    "text/x-python" => Language::Python,
    //"text/x-qml" => Language::Qml,
    "application/x-r" => Language::R,
    "text/x-r" => Language::R,
    "text/x-racket" => Language::Racket,
    "text/x-regex" => Language::Regex,
    //"text/x-rst" => Language::ReST,
    "text/x-ruby" => Language::Ruby,
    "text/rust" => Language::Rust,
    //"text/sass" => Language::Sass,
    //"text/x-sass" => Language::Sass,
    "text/x-scala" => Language::Scala,
    // Language::Scheme
    "text/x-scss" => Language::Scss,
    //"text/x-sh-session" => Language::ShellSession,
    //"text/x-smalltalk" => Language::Smalltalk,
    //"text/x-smarty" => Language::Smarty,
    "text/x-sql" => Language::Sql,
    "text/x-swift" => Language::Swift,
    //"text/x-systemd" => Language::Systemd,
    "text/x-toml" => Language::Toml,
    "text/tsx" => Language::Tsx,
    "application/typescript" => Language::Typescript,
    "text/typescript" => Language::Typescript,
    "text/x-vim" => Language::Vimscript,
    //"text/x-vb" => Language::VisualBasic,
    // Language::Wast
    // Language::Wat
    // Language::Wgsl
    // Language::X86asm
    "text/yaml" => Language::Yaml,
    //"text/x-yang" => Language::Yang,
    "text/x-zig" => Language::Zig,
};

fn get_language(mime_type: &str) -> Language {
    MIME_LANG
        .get(mime_type)
        .copied()
        .unwrap_or(Language::Plaintext)
}

#[derive(Default)]
pub(crate) struct HighlighterBuilder {
    theme_provider: Option<Box<dyn Fn() -> Result<theme::Theme, HighlighterError> + 'static>>,
    /*
    line_numbers: bool,
    line_number_start: usize,
    highlight_lines: Option<Vec<usize>>,
    wrap_lines: bool,
    tab_width: usize,
    */
    custom_mime_mappings: Vec<(&'static str, Language)>,
}

/*
impl Default for HighlighterBuilder {
    fn default() -> Self {
        Self {
            theme_provider: None,
            /*
            line_numbers: false,
            line_number_start: 1,
            highlight_lines: None,
            wrap_lines: false,
            tab_width: 4,
            */
            custom_mime_mappings: Vec::new(),
        }
    }
}
*/

impl HighlighterBuilder {
    /// Create a new builder with default settings
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Set a custom theme provider function
    #[allow(dead_code)]
    pub(crate) fn with_theme<F>(mut self, theme_func: F) -> Self
    where
        F: Fn() -> Result<theme::Theme, HighlighterError> + 'static,
    {
        self.theme_provider = Some(Box::new(theme_func));
        self
    }

    /// Use a predefined theme
    #[allow(dead_code)]
    pub(crate) fn with_theme_name(self, theme_name: String) -> Self {
        self.with_theme(move || match theme_name.as_str() {
            "kanagawa" => Ok(theme::Theme::from_helix(theme::vendored::KANAGAWA)?),
            "onedark" => Ok(theme::Theme::from_helix(theme::vendored::ONEDARK)?),
            "monokai" => Ok(theme::Theme::from_helix(theme::vendored::MONOKAI)?),
            _ => Err(HighlighterError::UnknownTheme),
        })
    }

    /// Add custom MIME type to language mappings
    #[allow(dead_code)]
    pub(crate) fn add_mime_mapping(mut self, mime_type: &'static str, language: Language) -> Self {
        self.custom_mime_mappings.push((mime_type, language));
        self
    }

    /// Add multiple custom MIME mappings at once
    #[allow(dead_code)]
    pub(crate) fn add_mime_mappings(mut self, mappings: Vec<(&'static str, Language)>) -> Self {
        self.custom_mime_mappings.extend(mappings);
        self
    }

    pub(crate) fn build(self) -> Result<Highlighter, HighlighterError> {
        let highlighter = inkjet::Highlighter::new();

        // Use provided theme or default
        let theme = match self.theme_provider {
            Some(provider) => provider()?,
            //None => theme::Theme::from_helix(theme::vendored::KANAGAWA),
            None => theme::Theme::from_helix(include_str!("themes/oxocarbon.toml"))?,
        };
        let formatter = formatter::ThemedHtml::new(theme);

        Ok(Highlighter {
            highlighter,
            formatter,
            custom_mime_mappings: self.custom_mime_mappings,
        })
    }
}

#[derive(Clone)]
pub(crate) struct Highlighter {
    highlighter: inkjet::Highlighter,
    formatter: formatter::ThemedHtml,
    custom_mime_mappings: Vec<(&'static str, Language)>,
}

impl Highlighter {
    #[allow(dead_code)]
    pub(crate) fn builder() -> HighlighterBuilder {
        HighlighterBuilder::new()
    }

    pub(crate) fn new() -> Result<Self, HighlighterError> {
        HighlighterBuilder::new().build()
    }

    fn get_language(&self, mime_type: &str) -> Language {
        self.custom_mime_mappings
            .iter()
            .find(|(m, _)| *m == mime_type)
            .map(|(_, lang)| *lang)
            .unwrap_or_else(|| get_language(mime_type))
    }

    pub(crate) fn render_as_html(
        &mut self,
        mime_type: &str,
        code: &str,
        lang_token: Option<&str>,
    ) -> Result<String, HighlighterError> {
        let lang = lang_token.map_or_else(
            || self.get_language(mime_type),
            |val| Language::from_token(val).unwrap_or(Language::Plaintext),
        );
        Ok(self
            .highlighter
            .highlight_to_string(lang, &self.formatter, code)?)
    }
}
