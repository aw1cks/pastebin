use crate::db::paste::Paste;
use crate::highlighting::{Highlighter, HighlighterError};

use minijinja::{context, Environment};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum TemplateError {
    #[error("Highlighting error: {0}")]
    Highlighting(#[from] HighlighterError),

    #[error("Templating error: {0}")]
    Templating(#[from] minijinja::Error),
}

trait PasteThemedHtml {
    fn render(&self, lang: Option<&str>) -> Result<String, HighlighterError>;
}

impl PasteThemedHtml for Paste {
    fn render(&self, lang: Option<&str>) -> Result<String, HighlighterError> {
        let mut highlighter = Highlighter::new()?;

        highlighter.render_as_html(&self.mime_type, &self.content, lang)
    }
}

#[derive(Clone)]
pub(crate) struct TemplateManager {
    env: Environment<'static>,
}

impl TemplateManager {
    pub(crate) fn new() -> Result<Self, TemplateError> {
        let mut env = Environment::new();
        env.add_template("paste", include_str!("paste.html.jinja"))?;

        Ok(Self { env })
    }
}

pub(crate) trait PasteTemplate {
    fn render_paste(&self, paste: &Paste, lang: Option<&str>) -> Result<String, TemplateError>;
}

impl PasteTemplate for TemplateManager {
    fn render_paste(&self, paste: &Paste, lang: Option<&str>) -> Result<String, TemplateError> {
        let tmpl = self.env.get_template("paste")?;
        Ok(tmpl.render(context!(
            assets => "../assets",
            title => paste.title,
            content => paste.render(lang)?,
        ))?)
    }
}
