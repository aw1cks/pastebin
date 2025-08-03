use crate::http::templates::TemplateManager;

use sqlx::PgPool;

#[derive(Clone)]
pub(crate) struct PasteRepository {
    pub(crate) pool: PgPool,
    pub(crate) tmpl: TemplateManager<'static>,
}

impl PasteRepository {
    pub(crate) async fn new(conf: crate::config::Cli) -> Self {
        let pool = crate::db::connect(conf)
            .await
            .expect("Postgres connection failed");
        let tmpl = TemplateManager::new().expect("Failed to initialize Jinja template engine");
        Self { pool, tmpl }
    }
}
