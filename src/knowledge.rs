use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, JsonSchema, FromRow)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub content: String,
    pub agent_id: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, JsonSchema, FromRow)]
pub struct DocumentSummary {
    pub id: String,
    pub title: String,
    pub agent_id: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDocument {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetDocument {
    pub id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListDocuments {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DocumentPage {
    pub documents: Vec<DocumentSummary>,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ErrorResponse {
    pub code: &'static str,
    pub message: &'static str,
}

pub enum KnowledgeError {
    Invalid(&'static str),
    NotFound,
    Storage,
}

impl KnowledgeError {
    pub fn response(self) -> ErrorResponse {
        match self {
            Self::Invalid(message) => ErrorResponse {
                code: "invalid_input",
                message,
            },
            Self::NotFound => ErrorResponse {
                code: "not_found",
                message: "document not found",
            },
            Self::Storage => ErrorResponse {
                code: "database_error",
                message: "database operation failed",
            },
        }
    }
}

impl CreateDocument {
    pub fn validate(self) -> Result<Self, KnowledgeError> {
        let title = self.title.trim();
        if title.is_empty()
            || title.chars().count() > 200
            || title.chars().any(|c| matches!(c, '\n' | '\r' | '\0'))
        {
            return Err(KnowledgeError::Invalid(
                "title must be one line of 1-200 characters without NUL",
            ));
        }
        if self.content.trim().is_empty()
            || self.content.len() > 1_048_576
            || self.content.contains('\0')
        {
            return Err(KnowledgeError::Invalid(
                "content must be nonempty Markdown of at most 1 MiB without NUL",
            ));
        }
        Ok(Self {
            title: title.to_owned(),
            content: self.content,
        })
    }
}

impl GetDocument {
    pub fn parsed_id(&self) -> Result<Uuid, KnowledgeError> {
        Uuid::parse_str(&self.id).map_err(|_| KnowledgeError::Invalid("id must be a UUID"))
    }
}

impl ListDocuments {
    pub fn validated(&self) -> Result<(i64, i64), KnowledgeError> {
        let limit = self.limit.unwrap_or(20);
        let offset = self.offset.unwrap_or(0);
        if !(1..=100).contains(&limit) {
            return Err(KnowledgeError::Invalid("limit must be between 1 and 100"));
        }
        if !(0..=10_000).contains(&offset) {
            return Err(KnowledgeError::Invalid(
                "offset must be between 0 and 10000",
            ));
        }
        Ok((limit, offset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_document_and_pagination() {
        assert!(
            CreateDocument {
                title: " ".into(),
                content: "x".into()
            }
            .validate()
            .is_err()
        );
        assert!(
            CreateDocument {
                title: "x".into(),
                content: " ".into()
            }
            .validate()
            .is_err()
        );
        assert!(
            CreateDocument {
                title: "x".into(),
                content: "x".repeat(1_048_577)
            }
            .validate()
            .is_err()
        );
        assert!(
            CreateDocument {
                title: "bad\nname".into(),
                content: "x".into()
            }
            .validate()
            .is_err()
        );
        assert!(
            CreateDocument {
                title: "valid".into(),
                content: "bad\0content".into()
            }
            .validate()
            .is_err()
        );
        assert!(
            ListDocuments {
                limit: Some(101),
                offset: None
            }
            .validated()
            .is_err()
        );
        assert!(
            ListDocuments {
                limit: Some(-1),
                offset: None
            }
            .validated()
            .is_err()
        );
        assert!(
            ListDocuments {
                limit: None,
                offset: Some(-1)
            }
            .validated()
            .is_err()
        );
        assert!(
            ListDocuments {
                limit: None,
                offset: None
            }
            .validated()
            .is_ok()
        );
        assert!(
            GetDocument {
                id: "invalid".into()
            }
            .parsed_id()
            .is_err()
        );
    }
}
