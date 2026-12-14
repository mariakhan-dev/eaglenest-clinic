//! Application-level error with a safe public message and an optional
//! internal detail that may only go to the redacted local log.

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub detail: Option<String>,
    pub fields: Option<BTreeMap<String, String>>,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable,
            detail: None,
            fields: None,
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new("VALIDATION_FAILED", message, false)
    }

    pub fn field(mut self, field: &str, message: impl Into<String>) -> Self {
        let mut fields = self.fields.take().unwrap_or_default();
        fields.insert(field.to_string(), message.into());
        self.fields = Some(fields);
        self
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new("CONFLICT", message, false)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new("NOT_FOUND", message, false)
    }

    pub fn denied(message: impl Into<String>) -> Self {
        Self::new("PERMISSION_DENIED", message, false)
    }

    pub fn required(message: impl Into<String>) -> Self {
        Self::new("AUTH_REQUIRED", message, false)
    }

    pub fn db(error: sqlx::Error) -> Self {
        Self {
            code: "DATABASE_UNAVAILABLE".to_string(),
            message: "The local database could not complete the request. Please retry.".to_string(),
            retryable: true,
            detail: Some(error.to_string()),
            fields: None,
        }
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self {
            code: "INTERNAL_ERROR".to_string(),
            message: "The request could not be completed. Please retry.".to_string(),
            retryable: true,
            detail: Some(detail.into()),
            fields: None,
        }
    }

    /// Attach an internal detail that is logged but never shown to the user.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::db(error)
    }
}
