use minijinja::{value::Value, Environment, Error};

#[derive(Clone)]
pub(crate) struct TemplateManager<'a> {
    env: Environment<'a>,
}

impl<'a> TemplateManager<'a> {
    pub(crate) fn new() -> Result<Self, Error> {
        let mut env = Environment::new();
        env.add_template("paste", include_str!("paste.html.jinja"))?;
        Ok(Self { env })
    }
}

pub(crate) trait PasteTemplate {
    fn render_paste(&self, context: Value) -> Result<String, Error>;
}

impl<'a> PasteTemplate for TemplateManager<'a> {
    fn render_paste(&self, context: Value) -> Result<String, Error> {
        let tmpl = self.env.get_template("paste")?;
        tmpl.render(context)
    }
}
