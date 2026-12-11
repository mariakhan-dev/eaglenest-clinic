use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LicenseStatusDto {
    pub state: String, // trial | active | grace | expired | invalid | unlicensed
    pub product_id: String,
    pub installation_id: String,
    pub device_hash: String,
    pub request_code: String,
    pub customer_name: Option<String>,
    pub license_id: Option<String>,
    pub issued_at: Option<String>,
    pub valid_from: Option<String>,
    pub expires_at: Option<String>,
    pub issuer_id: Option<String>,
    pub note: Option<String>,
    pub last_error: Option<String>,
    pub can_write: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicensePayload {
    pub schema_version: u32,
    pub license_id: String,
    pub product_id: String,
    pub customer_name: String,
    pub installation_id: String,
    pub device_hash: String,
    pub issued_at: String,
    pub valid_from: String,
    pub expires_at: String,
    pub issuer_id: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedLicense {
    pub payload: LicensePayload,
    /// base64 signature over canonical JSON payload bytes
    pub signature: String,
    pub algorithm: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportLicenseRequest {
    pub license_text: String,
}
