// TODO: More thorough injection prevention
use crate::db::error::PasteError;
use crate::http::inkjet::Themer;

// use chrono::NaiveDateTime;
use ipnetwork::IpNetwork;
use serde::{Deserialize, Serialize};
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
    pub(crate) content: String,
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
        let result = Some(
            sqlx::query_as!(
                Paste,
                r#"
            INSERT INTO paste (title, mime_type, source_ip, request_id, content)
            VALUES($1, $2, $3, $4, $5)
            RETURNING paste_id, title, mime_type, source_ip, request_id, content
            "#,
                paste.title,
                mime_type,
                source_ip,
                request_id,
                paste.content
            )
            .fetch_one(&self.pool)
            .await?,
        );

        result.ok_or(PasteError::NotFound)
    }

    pub(crate) async fn read_paste(&self, paste: Uuid) -> Result<Paste, PasteError> {
        sqlx::query_as!(
            Paste,
            r#"
            SELECT
                paste_id,
                title,
                mime_type,
                source_ip,
                request_id,
                content
            FROM paste
            WHERE paste_id = $1
            "#,
            paste
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|_| PasteError::NotFound)
    }

    pub(crate) async fn list_pastes(&self) -> Result<Vec<Paste>, PasteError> {
        let results = sqlx::query_as!(
            Paste,
            r#"
            SELECT
                paste_id,
                title,
                mime_type,
                source_ip,
                request_id,
                content
            FROM paste
            ORDER BY pk;
            "#
        )
        .fetch_all(&self.pool)
        .await?;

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

        // TODO: proper query builder
        // TODO: use a transaction to ensure atomicity
        let mut query_builder = sqlx::QueryBuilder::new("UPDATE paste SET");
        let mut fields_updated = 0;
        if let Some(title) = paste.title {
            query_builder.push(" title = ");
            query_builder.push_bind(title);
            query_builder.push(",");
            fields_updated += 1;
        }
        if let Some(mime_type) = paste.mime_type {
            query_builder.push(" mime_type = ");
            query_builder.push_bind(mime_type);
            query_builder.push(",");
            fields_updated += 1;
        }
        if let Some(content) = paste.content {
            query_builder.push(" content = ");
            query_builder.push_bind(content);
            query_builder.push(",");
            fields_updated += 1;
        }
        if fields_updated == 0 {
            return Err(PasteError::NullUpdate);
        }

        query_builder.push(" source_ip = ");
        query_builder.push_bind(source_ip);
        query_builder.push(",");
        query_builder.push(" request_id = ");
        query_builder.push_bind(request_id);

        query_builder.push(" WHERE paste_id = ");
        query_builder.push_bind(id);
        query_builder.push(" RETURNING paste_id, title, mime_type, source_ip, request_id, content");

        let result = query_builder
            .build_query_as::<Paste>()
            .fetch_one(&self.pool)
            .await?;

        Ok(result)
    }

    pub(crate) async fn delete_paste(&self, paste: Uuid) -> Result<(), PasteError> {
        let result = sqlx::query!(
            r#"
            DELETE FROM paste
            WHERE paste_id = $1
            "#,
            paste
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(PasteError::NotFound);
        }

        Ok(())
    }
}
