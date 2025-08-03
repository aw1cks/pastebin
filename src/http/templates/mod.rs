use crate::db::paste::Paste;
use crate::highlighting::Highlighter;

use minijinja::{context, Environment, Error};

trait PasteThemedHtml {
    fn render(&self, lang: Option<&str>) -> Result<String, Box<dyn std::error::Error>>;
}

impl PasteThemedHtml for Paste {
    fn render(&self, lang: Option<&str>) -> Result<String, Box<dyn std::error::Error>> {
        let mut highlighter = Highlighter::new()?;

        highlighter.render_as_html(&self.mime_type, &self.content, lang)
    }
}

#[derive(Clone)]
pub(crate) struct TemplateManager {
    env: Environment<'static>,
}

impl TemplateManager {
    pub(crate) fn new() -> Result<Self, Error> {
        let mut env = Environment::new();
        env.add_template("paste", include_str!("paste.html.jinja"))?;
        Ok(Self { env })
    }
}

// TODO: proper error types
pub(crate) trait PasteTemplate {
    fn render_paste(
        &self,
        paste: &Paste,
        lang: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error>>;
}

impl PasteTemplate for TemplateManager {
    fn render_paste(
        &self,
        paste: &Paste,
        lang: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let tmpl = self.env.get_template("paste")?;
        Ok(tmpl.render(context!(
            assets => "../assets",
            title => paste.title,
            content => paste.render(lang)?,
        ))?)
    }
}
