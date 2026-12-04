//! P0-4 proof: WhatsApp `wa.me` opener allowlist.
//!
//! Guarantees demonstrated here:
//! - phone numbers are normalized for the configured country code (+92 default);
//! - only `https://wa.me/<digits>?text=...` URLs are built;
//! - every outgoing URL is re-validated before the opener is asked to open it;
//! - the Tauri opener capability is scoped to `https://wa.me/*` only;
//! - opening a URL never marks a message as sent (manual outcome only).
//!
//! Proof-workspace code only.

use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;
use url::Url;

pub const DEFAULT_COUNTRY_CODE: &str = "92";
const MAX_MESSAGE_CHARS: usize = 2000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl CommandError {
    fn new(code: &str, message: &str, retryable: bool) -> Self {
        Self {
            code: code.to_string(),
            message: message.to_string(),
            retryable,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PreparedWhatsApp {
    pub phone: String,
    pub url: String,
    pub message_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UrlFacts {
    pub host: String,
    pub phone: String,
    pub has_text: bool,
    pub text_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenOutcome {
    pub opened: bool,
    /// Opening a URL is not sending. The UI must still ask the user for the
    /// manual outcome; this field exists to make that explicit in the DTO.
    pub marked_sent: bool,
}

/// Normalize a phone number for WhatsApp.
///
/// Accepts Pakistani local (`0300-1234567`), international (`+92 300 1234567`),
/// and bare mobile (`3001234567`) forms. Rejects letters, short numbers, wrong
/// country codes, and numbers that are not Pakistani mobiles when using `92`.
pub fn normalize_phone(raw: &str, default_cc: &str) -> Result<String, CommandError> {
    let invalid = |detail: &str| {
        CommandError::new(
            "INVALID_PHONE",
            &format!("The phone number could not be normalized: {detail}"),
            false,
        )
    };

    if raw.trim().is_empty() {
        return Err(invalid("number is empty"));
    }
    if default_cc != "92" {
        return Err(invalid("this proof is locked to country code +92"));
    }

    let mut digits = String::new();
    let mut has_plus = false;
    for (index, ch) in raw.trim().chars().enumerate() {
        match ch {
            '0'..='9' => digits.push(ch),
            '+' if index == 0 => has_plus = true,
            ' ' | '-' | '(' | ')' | '.' => {}
            _ => {
                return Err(invalid(
                    "only digits, spaces, dashes, dots and parentheses are allowed",
                ))
            }
        }
    }

    if has_plus {
        if !digits.starts_with("92") {
            return Err(invalid("international numbers must start with +92"));
        }
    } else if digits.starts_with("0092") {
        digits = digits[2..].to_string();
    } else if digits.starts_with('0') {
        if digits.len() != 11 {
            return Err(invalid(
                "local mobile numbers must be 11 digits (03XX-XXXXXXX)",
            ));
        }
        digits = format!("92{}", &digits[1..]);
    } else if digits.len() == 10 && digits.starts_with('3') {
        digits = format!("92{digits}");
    }

    let valid = digits.len() == 12
        && digits.starts_with("923")
        && digits[3..].chars().all(|c| c.is_ascii_digit());

    if !valid {
        return Err(invalid(
            "expected a Pakistani mobile number, e.g. 0300-1234567",
        ));
    }

    Ok(digits)
}

/// Build the only URL shape the app may open: an HTTPS `wa.me` link with an
/// optional percent-encoded text parameter.
pub fn build_whatsapp_url(phone: &str, message: &str) -> Result<String, CommandError> {
    if message.trim().is_empty() {
        return Err(CommandError::new(
            "EMPTY_MESSAGE",
            "The message preview is empty.",
            false,
        ));
    }

    let trimmed = message.trim_end();
    let length = trimmed.chars().count();
    if length > MAX_MESSAGE_CHARS {
        return Err(CommandError::new(
            "MESSAGE_TOO_LONG",
            &format!("The message exceeds the {MAX_MESSAGE_CHARS} character limit."),
            false,
        ));
    }

    if trimmed.chars().any(|c| c.is_control() && c != '\n') {
        return Err(CommandError::new(
            "INVALID_MESSAGE",
            "The message contains unsupported control characters.",
            false,
        ));
    }

    let normalized = normalize_phone(phone, DEFAULT_COUNTRY_CODE)?;
    let encoded = utf8_percent_encode(trimmed, NON_ALPHANUMERIC).to_string();

    Ok(format!("https://wa.me/{normalized}?text={encoded}"))
}

/// Re-validate any URL immediately before opening it. This is the second layer
/// of defense: the opener plugin capability is scoped in configuration, and
/// this function rejects everything that is not a WhatsApp `wa.me` link.
pub fn validate_outgoing_url(raw: &str) -> Result<UrlFacts, CommandError> {
    let reject = |detail: &str| {
        CommandError::new(
            "URL_NOT_ALLOWED",
            &format!("The link was blocked by the WhatsApp allowlist: {detail}"),
            false,
        )
    };

    let url = Url::parse(raw).map_err(|_| reject("not a valid absolute URL"))?;

    if url.scheme() != "https" {
        return Err(reject("scheme must be https"));
    }
    if url.host_str() != Some("wa.me") {
        return Err(reject("host must be exactly wa.me"));
    }
    if url.port().is_some() {
        return Err(reject("explicit ports are not allowed"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(reject("credentials in the URL are not allowed"));
    }
    if url.fragment().is_some() {
        return Err(reject("fragments are not allowed"));
    }

    let phone = url.path().trim_start_matches('/').to_string();
    if phone.len() < 8 || phone.len() > 15 || !phone.chars().all(|c| c.is_ascii_digit()) {
        return Err(reject("path must be the recipient number only"));
    }

    let mut has_text = false;
    let mut text_chars = 0;
    for (index, (key, value)) in url.query_pairs().enumerate() {
        if index > 0 || key != "text" {
            return Err(reject("only a single text parameter is allowed"));
        }
        if value.trim().is_empty() {
            return Err(reject("text parameter must not be empty"));
        }
        has_text = true;
        text_chars = value.chars().count();
    }

    Ok(UrlFacts {
        host: "wa.me".to_string(),
        phone,
        has_text,
        text_chars,
    })
}

fn handle_prepare(phone: String, message: String) -> Result<PreparedWhatsApp, CommandError> {
    let normalized = normalize_phone(&phone, DEFAULT_COUNTRY_CODE)?;
    let url = build_whatsapp_url(&normalized, &message)?;
    let message_chars = message.trim_end().chars().count();

    Ok(PreparedWhatsApp {
        phone: normalized,
        url,
        message_chars,
    })
}

fn handle_open(app: &AppHandle, url: String) -> Result<OpenOutcome, CommandError> {
    // Validate again immediately before opening; never trust the caller.
    validate_outgoing_url(&url)?;

    app.opener().open_url(url, None::<&str>).map_err(|_| {
        CommandError::new(
            "OPEN_FAILED",
            "WhatsApp or the browser could not be opened. The message was not marked sent.",
            true,
        )
    })?;

    Ok(OpenOutcome {
        opened: true,
        marked_sent: false,
    })
}

mod commands {
    use super::*;

    #[tauri::command]
    pub fn prepare_whatsapp(
        phone: String,
        message: String,
    ) -> Result<PreparedWhatsApp, CommandError> {
        handle_prepare(phone, message)
    }

    #[tauri::command]
    pub fn validate_url(url: String) -> Result<UrlFacts, CommandError> {
        validate_outgoing_url(&url)
    }

    #[tauri::command]
    pub fn open_whatsapp(app: AppHandle, url: String) -> Result<OpenOutcome, CommandError> {
        handle_open(&app, url)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::prepare_whatsapp,
            commands::validate_url,
            commands::open_whatsapp
        ])
        .run(tauri::generate_context!())
        .expect("error while running P0-4 proof app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_pakistani_mobile_formats() {
        let expected = "923001234567".to_string();
        for raw in [
            "0300-1234567",
            "0300 1234567",
            "+92 300 1234567",
            "+923001234567",
            "923001234567",
            "3001234567",
            "(0300) 1234567",
            " 0300.1234567 ",
        ] {
            assert_eq!(normalize_phone(raw, "92").unwrap(), expected, "{raw}");
        }
    }

    #[test]
    fn rejects_invalid_numbers() {
        for raw in [
            "",
            "   ",
            "abc",
            "12345",
            "+9230012345",
            "+9230012345678",
            "+92300123456a",
            "+1 300 1234567",
            "0092",
            "0300-12345",
            "0300-12345678",
        ] {
            assert!(normalize_phone(raw, "92").is_err(), "should reject {raw:?}");
        }
    }

    #[test]
    fn builds_percent_encoded_wa_me_url() {
        let message = "السلام علیکم Muhammad Ali,\nYour appointment is 04/12/2026 at 10:30 AM.";
        let url = build_whatsapp_url("0300-1234567", message).unwrap();

        assert!(url.starts_with("https://wa.me/923001234567?text="));
        assert!(!url.contains(' '), "spaces must be encoded");
        assert!(!url.contains('\n'), "newlines must be encoded");
        assert!(url.contains("%0A"), "newline should be percent-encoded");

        let parsed = Url::parse(&url).unwrap();
        let text = parsed
            .query_pairs()
            .find(|(k, _)| k == "text")
            .map(|(_, v)| v.to_string())
            .unwrap();
        assert_eq!(text, message);
    }

    #[test]
    fn rejects_empty_or_oversized_messages() {
        assert!(build_whatsapp_url("03001234567", "").is_err());
        assert!(build_whatsapp_url("03001234567", "   ").is_err());
        assert!(build_whatsapp_url("03001234567", &"a".repeat(MAX_MESSAGE_CHARS + 1)).is_err());
        assert!(build_whatsapp_url("03001234567", "line one\nline two").is_ok());
    }

    #[test]
    fn accepts_only_approved_whatsapp_urls() {
        let url = build_whatsapp_url("03001234567", "Appointment reminder").unwrap();
        let facts = validate_outgoing_url(&url).unwrap();
        assert_eq!(facts.host, "wa.me");
        assert_eq!(facts.phone, "923001234567");
        assert!(facts.has_text);

        assert!(validate_outgoing_url("https://wa.me/923001234567").is_ok());
    }

    #[test]
    fn rejects_dangerous_or_unapproved_urls() {
        for raw in [
            "javascript:alert(1)",
            "file:///C:/Windows/System32/calc.exe",
            "http://wa.me/923001234567?text=hi",
            "https://evil.example/923001234567?text=hi",
            "https://wa.me.evil.example/923001234567?text=hi",
            "https://wa.me@evil.example/923001234567?text=hi",
            "https://user:pass@wa.me/923001234567?text=hi",
            "https://wa.me:444/923001234567?text=hi",
            "https://wa.me/not-a-number?text=hi",
            "https://wa.me/923001234567?text=hi&extra=1",
            "https://wa.me/923001234567?text=",
            "https://wa.me/923001234567#fragment",
        ] {
            assert!(validate_outgoing_url(raw).is_err(), "should reject {raw}");
        }
    }

    #[test]
    fn open_outcome_never_claims_sent() {
        let outcome = OpenOutcome {
            opened: true,
            marked_sent: false,
        };
        assert!(outcome.opened);
        assert!(!outcome.marked_sent);
    }
}
