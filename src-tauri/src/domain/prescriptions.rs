use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Medicine {
    pub id: String,
    pub display_name: String,
    pub generic_name: String,
    pub strength: String,
    pub form: String,
    pub route: String,
    pub default_instructions: String,
    pub is_favorite: bool,
    pub is_active: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PrescriptionItem {
    pub id: String,
    pub medicine_id: Option<String>,
    pub medicine_name: String,
    pub generic_name: String,
    pub strength: String,
    pub form: String,
    pub dose: String,
    pub route: String,
    pub frequency: String,
    pub duration: String,
    pub quantity: String,
    pub timing: String,
    pub instructions: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SafetyWarning {
    pub code: String,
    pub message: String,
    pub medicine_name: String,
    pub alert_text: String,
}

pub fn validate_medicine_name(name: &str) -> Result<String, &'static str> {
    let t = name.trim();
    if t.is_empty() {
        return Err("Medicine name is required.");
    }
    if t.chars().count() > 120 {
        return Err("Medicine name is too long.");
    }
    Ok(t.to_string())
}

pub fn validate_item_name(name: &str) -> Result<String, &'static str> {
    let t = name.trim();
    if t.is_empty() {
        return Err("Medicine/item name is required.");
    }
    if t.chars().count() > 120 {
        return Err("Medicine name is too long.");
    }
    Ok(t.to_string())
}

pub fn normalize_optional(value: &str, max: usize) -> String {
    let t = value.trim();
    t.chars().take(max).collect()
}

pub fn compute_allergy_warnings(
    items: &[PrescriptionItem],
    allergy_alerts: &[String],
) -> Vec<SafetyWarning> {
    let mut out = Vec::new();
    for item in items {
        let name = item.medicine_name.to_lowercase();
        let generic = item.generic_name.to_lowercase();
        for alert in allergy_alerts {
            let needle = alert.trim().to_lowercase();
            if needle.len() < 2 {
                continue;
            }
            let hit = (!name.is_empty() && (name.contains(&needle) || needle.contains(&name)))
                || (!generic.is_empty()
                    && (generic.contains(&needle) || needle.contains(&generic)));
            if hit {
                out.push(SafetyWarning {
                    code: "ALLERGY_MATCH".into(),
                    message: "Possible allergy match (data-driven). Review before finalizing; not an automatic decision.".into(),
                    medicine_name: item.medicine_name.clone(),
                    alert_text: alert.clone(),
                });
            }
        }
    }
    // dedupe
    out.sort_by(|a, b| {
        (a.medicine_name.clone(), a.alert_text.clone())
            .cmp(&(b.medicine_name.clone(), b.alert_text.clone()))
    });
    out.dedup_by(|a, b| a.medicine_name == b.medicine_name && a.alert_text == b.alert_text);
    out
}
