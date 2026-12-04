use serde::Serialize;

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
        }
    }
}
