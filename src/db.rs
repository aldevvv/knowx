use crate::knowledge::{Document, DocumentPage, DocumentSummary, KnowledgeError};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::time::Duration;
use uuid::Uuid;

pub async fn connect(options: PgConnectOptions) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(4)
        .acquire_timeout(Duration::from_secs(10))
        .connect_with(options.statement_cache_capacity(0))
        .await
}

pub async fn migrate(options: PgConnectOptions) -> Result<(), sqlx::migrate::MigrateError> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?;
    let result = sqlx::migrate!().run(&pool).await;
    pool.close().await;
    result
}

pub async fn create(
    pool: &PgPool,
    title: &str,
    content: &str,
    agent_id: &str,
) -> Result<Document, KnowledgeError> {
    let id = Uuid::new_v4().to_string();
    sqlx::query_as::<_, Document>(
        r#"INSERT INTO knowledge_documents (id, title, content, agent_id)
           VALUES ($1::uuid, $2, $3, $4)
           RETURNING id::text AS id, title, content, agent_id,
             to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') AS created_at"#,
    )
    .bind(id)
    .bind(title)
    .bind(content)
    .bind(agent_id)
    .persistent(false)
    .fetch_one(pool)
    .await
    .map_err(|error| storage_error("create", error))
}

pub async fn get(pool: &PgPool, id: Uuid) -> Result<Document, KnowledgeError> {
    sqlx::query_as::<_, Document>(
        r#"SELECT id::text AS id, title, content, agent_id,
             to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') AS created_at
           FROM knowledge_documents WHERE id = $1::uuid"#,
    )
    .bind(id.to_string())
    .persistent(false)
    .fetch_optional(pool)
    .await
    .map_err(|error| storage_error("get", error))?
    .ok_or(KnowledgeError::NotFound)
}

pub async fn list(pool: &PgPool, limit: i64, offset: i64) -> Result<DocumentPage, KnowledgeError> {
    let mut documents = sqlx::query_as::<_, DocumentSummary>(
        r#"SELECT id::text AS id, title, agent_id,
             to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.US"Z"') AS created_at
           FROM knowledge_documents ORDER BY created_at DESC, id DESC
           LIMIT $1 OFFSET $2"#,
    )
    .bind(limit + 1)
    .bind(offset)
    .persistent(false)
    .fetch_all(pool)
    .await
    .map_err(|error| storage_error("list", error))?;
    let has_more = documents.len() > limit as usize;
    if has_more {
        documents.pop();
    }
    Ok(DocumentPage {
        documents,
        limit,
        offset,
        has_more,
    })
}

fn storage_error(operation: &str, error: sqlx::Error) -> KnowledgeError {
    if let Some(code) = error
        .as_database_error()
        .and_then(|database| database.code())
    {
        eprintln!("knowx : database {operation} failed with SQLSTATE {code}");
    } else {
        eprintln!("knowx : database {operation} failed");
    }
    KnowledgeError::Storage
}
