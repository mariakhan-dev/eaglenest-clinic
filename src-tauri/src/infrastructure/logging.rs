//! Local structured logging with redaction.
//!
//! Phase 1 has no telemetry and no cloud log shipper. Logs stay in the app log
//! directory as JSON lines. Every message is redacted before it is written:
//! absolute user paths, tokens/passwords, email addresses, and long digit runs
//! (phone numbers, CNIC numbers) never reach disk.

use chrono::{SecondsFormat, Utc};
use serde_json::json;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Logger {
    file: Arc<Mutex<Option<File>>>,
}

impl Logger {
    pub fn new(dir: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&dir)?;
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("app.log"))?;
        Ok(Self {
            file: Arc::new(Mutex::new(Some(file))),
        })
    }

    pub fn disabled() -> Self {
        Self {
            file: Arc::new(Mutex::new(None)),
        }
    }

    pub fn info(&self, event: &str, correlation_id: Option<&str>, message: &str) {
        self.write("info", event, correlation_id, message);
    }

    pub fn warn(&self, event: &str, correlation_id: Option<&str>, message: &str) {
        self.write("warn", event, correlation_id, message);
    }

    pub fn error(&self, event: &str, correlation_id: Option<&str>, message: &str) {
        self.write("error", event, correlation_id, message);
    }

    fn write(&self, level: &str, event: &str, correlation_id: Option<&str>, message: &str) {
        let entry = json!({
            "ts": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            "level": level,
            "event": event,
            "correlationId": correlation_id,
            "message": redact(message),
        });

        let Ok(mut guard) = self.file.lock() else {
            return;
        };
        let Some(file) = guard.as_mut() else {
            return;
        };

        let _ = writeln!(file, "{entry}");
        let _ = file.flush();
    }
}

/// Redact values that must never appear in a local log file.
pub fn redact(input: &str) -> String {
    let mut output = String::with_capacity(input.len());

    for (index, token) in input.split_whitespace().enumerate() {
        if index > 0 {
            output.push(' ');
        }

        let lower = token.to_ascii_lowercase();

        if lower.contains(":\\users\\")
            || lower.contains(":\\documents and settings\\")
            || lower.starts_with("\\\\")
            || lower.starts_with("file://")
        {
            output.push_str("<redacted-path>");
        } else if let Some(key) = secret_key(&lower) {
            output.push_str(key);
            output.push_str("=<redacted>");
        } else if token.contains('@') && token.contains('.') {
            output.push_str("<redacted-email>");
        } else if has_long_digit_run(token) {
            output.push_str("<redacted-number>");
        } else {
            output.push_str(token);
        }
    }

    output
}

fn secret_key(lower: &str) -> Option<&'static str> {
    const KEYS: [&str; 7] = [
        "token=",
        "password=",
        "passwd=",
        "secret=",
        "api_key=",
        "apikey=",
        "authorization=",
    ];

    for key in KEYS {
        if lower.starts_with(key) {
            return Some(&key[..key.len() - 1]);
        }
    }
    None
}

fn has_long_digit_run(token: &str) -> bool {
    let mut run = 0usize;
    for character in token.chars() {
        if character.is_ascii_digit() {
            run += 1;
            if run >= 10 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_paths_secrets_emails_and_phone_numbers() {
        let text = r"failed at C:\Users\Ali\clinic.db token=abc123 password=letmein api_key=xyz Authorization=Bearer123 phone=03001234567 mail=ali@example.com";
        let safe = redact(text);

        assert!(!safe.contains("Ali"));
        assert!(!safe.contains("abc123"));
        assert!(!safe.contains("letmein"));
        assert!(!safe.contains("xyz"));
        assert!(!safe.contains("Bearer123"));
        assert!(!safe.contains("03001234567"));
        assert!(!safe.contains("ali@example.com"));
        assert!(safe.contains("<redacted-path>"));
        assert!(safe.contains("token=<redacted>"));
        assert!(safe.contains("password=<redacted>"));
        assert!(safe.contains("api_key=<redacted>"));
        assert!(safe.contains("authorization=<redacted>"));
        assert!(safe.contains("<redacted-number>"));
        assert!(safe.contains("<redacted-email>"));
    }
    #[test]
    fn keeps_ordinary_diagnostic_text() {
        let safe = redact("database ready schema=1 integrity=ok");
        assert_eq!(safe, "database ready schema=1 integrity=ok");
    }

    #[test]
    fn writes_json_lines_and_redacts() {
        let temp = tempfile::tempdir().unwrap();
        let logger = Logger::new(temp.path().to_path_buf()).unwrap();
        logger.error(
            "test_event",
            Some("cor-1"),
            r"open C:\Users\Ali\secret.db token=abc",
        );

        let text = std::fs::read_to_string(temp.path().join("app.log")).unwrap();
        assert!(text.contains("\"event\":\"test_event\""));
        assert!(text.contains("\"correlationId\":\"cor-1\""));
        assert!(text.contains("<redacted-path>"));
        assert!(!text.contains("Ali"));
        assert!(!text.contains("abc"));
    }
}
