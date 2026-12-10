use crate::{
    db,
    knowledge::{
        CreateDocument, Document, DocumentPage, ErrorResponse, GetDocument, ListDocuments,
    },
};
use rmcp::{
    handler::server::wrapper::{Json, Parameters},
    tool, tool_router,
};
use sqlx::PgPool;

pub struct KnowxServer {
    pool: PgPool,
    agent_id: String,
}

impl KnowxServer {
    pub fn new(pool: PgPool, agent_id: String) -> Self {
        Self { pool, agent_id }
    }
}

#[tool_router(server_handler)]
impl KnowxServer {
    #[tool(description = "Create a Markdown knowledge document")]
    async fn create_document(
        &self,
        Parameters(input): Parameters<CreateDocument>,
    ) -> Result<Json<Document>, Json<ErrorResponse>> {
        let input = input.validate().map_err(|error| Json(error.response()))?;
        db::create(&self.pool, &input.title, &input.content, &self.agent_id)
            .await
            .map(Json)
            .map_err(|error| Json(error.response()))
    }

    #[tool(description = "Retrieve a knowledge document by UUID")]
    async fn get_document(
        &self,
        Parameters(input): Parameters<GetDocument>,
    ) -> Result<Json<Document>, Json<ErrorResponse>> {
        let id = input.parsed_id().map_err(|error| Json(error.response()))?;
        db::get(&self.pool, id)
            .await
            .map(Json)
            .map_err(|error| Json(error.response()))
    }

    #[tool(
        description = "List knowledge document summaries, newest first, with bounded pagination"
    )]
    async fn list_documents(
        &self,
        Parameters(input): Parameters<ListDocuments>,
    ) -> Result<Json<DocumentPage>, Json<ErrorResponse>> {
        let (limit, offset) = input.validated().map_err(|error| Json(error.response()))?;
        db::list(&self.pool, limit, offset)
            .await
            .map(Json)
            .map_err(|error| Json(error.response()))
    }
}
