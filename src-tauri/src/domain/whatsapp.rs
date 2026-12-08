use serde::{Deserialize, Serialize};

pub fn normalize_phone(raw: &str) -> Result<String, String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err("Phone number is required.".into());
    }
    // Pakistan default: 03xxxxxxxxx -> 92xxxxxxxxxx; allow already-international
    let normalized = if let Some(s) = digits.strip_prefix("00") {
        s.to_string()
    } else if let Some(s) = digits.strip_prefix('0') {
        format!("92{}", s)
    } else {
        digits
    };
    if normalized.len() < 10 || normalized.len() > 15 {
        return Err("Enter a valid phone number with country code.".into());
    }
    Ok(normalized)
}

pub fn render_template(body: &str, vars: &[(&str, &str)]) -> Result<String, String> {
    let mut out = body.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{{{}}}}}", k), v);
    }
    if out.contains("{{") {
        return Err("Template has missing/unknown fields. Please fix the template.".into());
    }
    Ok(out)
}

pub fn wa_me_url(phone: &str, text: &str) -> Result<String, String> {
    let p = normalize_phone(phone)?;
    let encoded = urlencoding::encode(text);
    Ok(format!("https://wa.me/{}?text={}", p, encoded))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatsappTemplateDto {
    pub id: String,
    pub name: String,
    pub purpose: String,
    pub language: String,
    pub body: String,
    pub is_active: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertTemplateRequest {
    pub id: Option<String>,
    pub name: String,
    pub purpose: String,
    pub language: String,
    pub body: String,
    pub is_active: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunicationLogDto {
    pub id: String,
    pub patient_id: Option<String>,
    pub reminder_id: Option<String>,
    pub template_id: Option<String>,
    pub phone: String,
    pub status: String,
    pub reason: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreparedMessageDto {
    pub reminder_id: String,
    pub patient_id: String,
    pub patient_name: String,
    pub phone: String,
    pub message: String,
    pub template_id: Option<String>,
    pub wa_url: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareReminderRequest {
    pub reminder_id: String,
    pub template_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkCommunicationRequest {
    pub reminder_id: Option<String>,
    pub patient_id: Option<String>,
    pub template_id: Option<String>,
    pub phone: String,
    pub rendered_message: String,
    pub status: String,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenWhatsappRequest {
    pub url: String,
    pub reminder_id: Option<String>,
    pub patient_id: Option<String>,
    pub template_id: Option<String>,
    pub phone: String,
    pub rendered_message: String,
}
