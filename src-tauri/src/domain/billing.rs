use serde::{Deserialize, Serialize};

pub fn normalize(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

pub fn validate_name(name: &str, label: &str) -> Result<String, String> {
    let t = name.trim();
    if t.is_empty() {
        return Err(format!("{} is required.", label));
    }
    if t.chars().count() > 160 {
        return Err(format!("{} is too long.", label));
    }
    Ok(t.to_string())
}

pub fn money_minor(value: i64, label: &str) -> Result<i64, String> {
    if value < 0 {
        return Err(format!("{} cannot be negative.", label));
    }
    Ok(value)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceItemInput {
    pub service_id: Option<String>,
    pub description: String,
    pub quantity: i64,
    pub unit_price_minor: i64,
}
