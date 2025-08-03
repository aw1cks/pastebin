use sqlx::PgPool;

#[derive(Clone)]
pub(crate) struct PasteRepository {
    pub(crate) pool: PgPool,
}

impl PasteRepository {
    pub(crate) async fn new(conf: crate::config::Cli) -> Self {
        let pool = crate::db::connect(conf)
            .await
            .expect("Postgres connection failed");
        Self { pool }
    }
}
