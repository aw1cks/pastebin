// TODO: More thorough injection prevention
use crate::db::error::PasteError;
use crate::http::inkjet::Themer;

// use chrono::NaiveDateTime;
use ipnetwork::IpNetwork;
use serde::{Deserialize, Serialize};
use sqlx::Postgres;
use sqlx::{FromRow, PgPool};
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

// TODO: there has got to be a better way to do this... maybe a trait we can implement?
async fn convert_to_ipnetwork(addr: SocketAddr) -> Result<IpNetwork, ipnetwork::IpNetworkError> {
    match addr.ip() {
        IpAddr::V4(ip) => IpNetwork::new(ip.into(), 32),
        IpAddr::V6(ip) => IpNetwork::new(ip.into(), 128),
    }
}

#[derive(Debug, FromRow, Deserialize, Serialize)]
pub(crate) struct Paste {
    pub(crate) paste_id: Uuid,

    pub(crate) title: String,
    pub(crate) mime_type: String,

    // These are just internal to the DB for audit purpose...
    // Skip serializing & don't warn that they're unused - we expect that
    #[serde(skip_serializing)]
    #[allow(dead_code)]
    pub(crate) source_ip: IpNetwork,
    #[serde(skip_serializing)]
    #[allow(dead_code)]
    request_id: Uuid,
    // created_at: NaiveDateTime,
    // updated_at: NaiveDateTime,
    // Showing the content really clutters the response from the UI. Let's omit it.
    #[serde(skip_serializing)]
    pub(crate) content: String,
}

struct PasteUpdateQueryBuilder<'a> {
    fields_present: u8,
    builder: sqlx::QueryBuilder<'a, Postgres>,
}

impl<'a> PasteUpdateQueryBuilder<'a> {
    fn new() -> Self {
        let query_builder = sqlx::QueryBuilder::new("UPDATE paste SET ");
        Self {
            fields_present: 0,
            builder: query_builder,
        }
    }
    fn maybe_push<T>(&mut self, field: Option<T>, name: &str) -> &mut Self
    where
        T: for<'q> sqlx::Encode<'q, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + 'a,
    {
        if let Some(unwrapped) = field {
            if self.fields_present > 0 {
                self.builder.push(", ");
            }

            self.builder.push(format!("{name} = "));
            self.builder.push_bind(unwrapped);

            self.fields_present += 1;
        }

        self
    }
    fn where_id(&mut self, id: Uuid) -> &mut Self {
        self.builder.push(" WHERE paste_id = ");
        self.builder.push_bind(id);

        self
    }
    fn returning(&mut self) -> &mut Self {
        self.builder.push(" RETURNING *");

        self
    }
}

#[derive(Clone)]
pub(crate) struct PasteRepository {
    pool: PgPool,
    // UGLY: I've ended up coupling the state to the DB.
    // We need to fix this. For now, shoving the Inkjet themer in here.
    // TODO: Remove State<->DB coupling
    // TODO: Consider if global state is appropriate for the themer
    // TODO: Consider Arc<RWLock<Themer>> instead of Arc<Mutex<Themer>>
    themer: Arc<Mutex<Themer>>,
}

impl PasteRepository {
    pub(crate) fn new(pool: PgPool) -> Result<Self, Box<dyn std::error::Error>> {
        let themer = Arc::new(Mutex::new(Themer::new()?));
        Ok(Self { pool, themer })
    }

    pub(crate) fn themer(&self) -> &Arc<Mutex<Themer>> {
        &self.themer
    }

    pub(crate) async fn create_paste(
        &self,
        paste: crate::http::paste::CreatePaste,
        addr: SocketAddr,
        request_id: Uuid,
    ) -> Result<Paste, PasteError> {
        // TODO: timestamps
        let source_ip = convert_to_ipnetwork(addr).await?;
        let mime_type = crate::http::mime::from_filename(paste.title.clone(), paste.mime_type);

        let mut txn = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE READ WRITE")
            .await?;
        let result = sqlx::query_file_as!(
            Paste,
            "src/db/create_paste.sql",
            paste.title,
            mime_type,
            source_ip,
            request_id,
            paste.content
        )
        .fetch_one(&mut *txn)
        .await?;
        txn.commit().await?;

        Ok(result)
    }

    pub(crate) async fn read_paste(&self, paste: Uuid) -> Result<Paste, PasteError> {
        let mut txn = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE READ ONLY")
            .await?;
        let result = sqlx::query_file_as!(Paste, "src/db/read_paste.sql", paste)
            .fetch_one(&mut *txn)
            .await
            .map_err(|_| PasteError::NotFound);
        txn.commit().await?;

        result
    }

    pub(crate) async fn list_pastes(&self) -> Result<Vec<Paste>, PasteError> {
        let mut txn = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE READ ONLY")
            .await?;
        let results = sqlx::query_file_as!(Paste, "src/db/list_pastes.sql")
            .fetch_all(&mut *txn)
            .await?;
        txn.commit().await?;

        Ok(results)
    }

    pub(crate) async fn update_paste(
        &self,
        id: Uuid,
        paste: crate::http::paste::UpdatePaste,
        addr: SocketAddr,
        request_id: Uuid,
    ) -> Result<Paste, PasteError> {
        // TODO: timestamps
        let source_ip = convert_to_ipnetwork(addr).await?;

        let mut query_build = PasteUpdateQueryBuilder::new();
        let query_build = query_build
            .maybe_push(paste.title, "title")
            .maybe_push(paste.mime_type, "mime_type")
            .maybe_push(paste.content, "content");

        if query_build.fields_present == 0 {
            return Err(PasteError::NullUpdate);
        }

        let query_build = query_build
            .maybe_push(Some(source_ip), "source_ip")
            .maybe_push(Some(request_id), "request_id")
            .where_id(id)
            .returning();

        let mut txn = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE READ WRITE")
            .await?;
        let result = query_build
            .builder
            .build_query_as::<Paste>()
            .fetch_one(&mut *txn)
            .await?;
        txn.commit().await?;

        Ok(result)
    }

    pub(crate) async fn delete_paste(&self, paste: Uuid) -> Result<(), PasteError> {
        let mut txn = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE READ WRITE")
            .await?;
        let result = sqlx::query_file!("src/db/delete_paste.sql", paste)
            .execute(&mut *txn)
            .await?;
        txn.commit().await?;

        if result.rows_affected() == 0 {
            return Err(PasteError::NotFound);
        }

        Ok(())
    }
}
