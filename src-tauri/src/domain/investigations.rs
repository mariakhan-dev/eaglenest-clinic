use serde::{Deserialize, Serialize};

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

pub fn normalize(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

pub fn validate_status(status: &str, allowed: &[&str]) -> Result<String, String> {
    let t = status.trim();
    if allowed.contains(&t) {
        Ok(t.to_string())
    } else {
        Err("Invalid status.".into())
    }
}

#[allow(dead_code)]
pub fn render_template(body: &str, fields: &[(&str, &str)]) -> Result<String, String> {
    let mut out = body.to_string();
    for (k, v) in fields {
        out = out.replace(&format!("{{{{{}}}}}", k), v);
    }
    // block unresolved required placeholders (simple: any remaining {{...}})
    if out.contains("{{") && out.contains("}}") {
        // find a sample
        let start = out.find("{{").unwrap();
        let end = out[start..]
            .find("}}")
            .map(|i| start + i + 2)
            .unwrap_or(out.len());
        return Err(format!(
            "Missing required template field: {}",
            &out[start..end]
        ));
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InvestigationItemInput {
    pub catalog_id: Option<String>,
    pub item_name: String,
    pub instruction: String,
}
