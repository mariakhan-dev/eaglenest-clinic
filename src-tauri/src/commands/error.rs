use crate::application::error::AppError;
use crate::infrastructure::logging::Logger;
use serde::Serialize;
use std::collections::BTreeMap;

pub const DTO_SCHEMA_VERSION: u32 = 1;

/// Safe wire error. It never carries SQL, file paths, or raw internal details;
/// those go only to the redacted local log under the same correlation id.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub schema_version: u32,
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub correlation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_errors: Option<BTreeMap<String, String>>,
}

impl CommandError {
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        retryable: bool,
        correlation_id: impl Into<String>,
    ) -> Self {
        Self {
            schema_version: DTO_SCHEMA_VERSION,
            code: code.into(),
            message: message.into(),
            retryable,
            correlation_id: correlation_id.into(),
            field_errors: None,
        }
    }

    /// Convert a use-case error, logging only the internal detail.
    pub fn from_app(error: AppError, correlation_id: String, logger: &Logger) -> Self {
        if let Some(detail) = error.detail.as_deref() {
            logger.error("command_failed", Some(&correlation_id), detail);
        }
        Self {
            schema_version: DTO_SCHEMA_VERSION,
            code: error.code,
            message: error.message,
            retryable: error.retryable,
            correlation_id,
            field_errors: error.fields,
        }
    }
}
