//! Session handling: the JWT comes from the login `Authorization` response
//! header, lives in the OS keychain and is decoded locally (claims are trusted
//! only for display/guards; the API is the authority).

use std::time::{SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use keyring::Entry;
use serde::{Deserialize, Serialize};

use super::error::AppError;

const KEYCHAIN_SERVICE: &str = "miteve-desktop";
const KEYCHAIN_ACCOUNT: &str = "jwt";

/// Decoded session info exposed to the webview.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub user_id: String,
    pub authorities: Vec<String>,
    pub expires_at: i64,
}

impl SessionInfo {
    pub fn is_expired(&self) -> bool {
        if self.expires_at == 0 {
            return false;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or_default();
        now >= self.expires_at
    }

    /// Parity with the web admin guard. The frontend checks `authorities`
    /// itself, so this stays as the tested Rust-side contract.
    #[allow(dead_code)]
    pub fn can_read_admin(&self) -> bool {
        self.authorities.iter().any(|a| a == "read-admin-page")
    }
}

fn entry() -> Result<Entry, AppError> {
    Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT).map_err(|e| AppError::Auth(e.to_string()))
}

pub fn save_token(token: &str) -> Result<(), AppError> {
    entry()?
        .set_password(token)
        .map_err(|e| AppError::Auth(format!("keychain unavailable: {e}")))
}

pub fn load_token() -> Result<Option<String>, AppError> {
    match entry()?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(AppError::Auth(format!("keychain unavailable: {e}"))),
    }
}

pub fn clear_token() -> Result<(), AppError> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(AppError::Auth(format!("keychain unavailable: {e}"))),
    }
}

/// Decodes the JWT payload. `sub` is the user id; `authorities` may be a list
/// or a single space/comma separated string depending on the token.
pub fn decode(token: &str) -> Result<SessionInfo, AppError> {
    let payload = token
        .split('.')
        .nth(1)
        .ok_or_else(|| AppError::Auth("malformed token".into()))?;
    let bytes = URL_SAFE_NO_PAD
        .decode(payload.trim_end_matches('='))
        .map_err(|e| AppError::Auth(format!("malformed token: {e}")))?;
    let claims: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|e| AppError::Auth(format!("malformed claims: {e}")))?;

    let user_id = match claims.get("sub") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(value) => value.to_string(),
        None => String::new(),
    };
    let authorities = match claims.get("authorities") {
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        Some(serde_json::Value::String(raw)) => raw
            .split([',', ' '])
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    };
    let expires_at = claims
        .get("exp")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_default();

    Ok(SessionInfo {
        user_id,
        authorities,
        expires_at,
    })
}

/// Loads the stored token (if any) and returns its session, clearing expired
/// tokens so the UI falls back to the login screen.
pub fn current_session() -> Result<Option<SessionInfo>, AppError> {
    let Some(token) = load_token()? else {
        return Ok(None);
    };
    let session = decode(&token)?;
    if session.is_expired() {
        clear_token()?;
        return Ok(None);
    }
    Ok(Some(session))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token_with_claims(claims: &str) -> String {
        let payload = URL_SAFE_NO_PAD.encode(claims.as_bytes());
        format!("header.{payload}.signature")
    }

    #[test]
    fn decodes_string_authorities() {
        let token = token_with_claims(
            r#"{"sub":"7","authorities":["read-admin-page","ROLE_USER"],"exp":1900000000}"#,
        );
        let session = decode(&token).unwrap();
        assert_eq!(session.user_id, "7");
        assert!(session.can_read_admin());
        assert_eq!(session.authorities.len(), 2);
    }

    #[test]
    fn decodes_single_string_authority() {
        let token = token_with_claims(r#"{"sub":7,"authorities":"read-admin-page","exp":0}"#);
        let session = decode(&token).unwrap();
        assert_eq!(session.user_id, "7");
        assert_eq!(session.authorities, vec!["read-admin-page"]);
        assert!(!session.is_expired());
    }

    #[test]
    fn rejects_malformed_tokens() {
        assert!(decode("nope").is_err());
        assert!(decode("a.b.c").is_err());
    }
}
