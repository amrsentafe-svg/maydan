use crate::models::{Profile, Session};
use reqwest::Client;
use serde::Deserialize;
use std::{
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::config::{SUPABASE_ANON_KEY, SUPABASE_URL};

pub struct AppState {
    pub client: Client,
    pub session: Arc<Mutex<Option<Session>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            session: Arc::new(Mutex::new(None)),
        }
    }
}

#[derive(Deserialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub user: AuthUser,
}

#[derive(Deserialize)]
pub struct AuthUser {
    pub id: String,
}

#[derive(Deserialize)]
struct AuthError {
    error_description: Option<String>,
    msg: Option<String>,
    message: Option<String>,
    error: Option<String>,
}

pub fn now_seconds_for_api() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn auth_error_message(body: &str, fallback: &str) -> String {
    serde_json::from_str::<AuthError>(body)
        .ok()
        .and_then(|error| {
            error
                .error_description
                .or(error.msg)
                .or(error.message)
                .or(error.error)
        })
        .unwrap_or_else(|| fallback.to_owned())
}

pub async fn login_request(client: &Client, email: &str, password: &str) -> Result<AuthResponse, String> {
    let response = client
        .post(format!("{SUPABASE_URL}/auth/v1/token?grant_type=password"))
        .header("apikey", SUPABASE_ANON_KEY)
        .json(&serde_json::json!({ "email": email, "password": password }))
        .send()
        .await
        .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;

    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(auth_error_message(&body, "البريد الإلكتروني أو كلمة المرور غير صحيحة"));
    }
    serde_json::from_str(&body).map_err(|_| "استجابة تسجيل الدخول غير صالحة".to_owned())
}

pub async fn refresh_request(client: &Client, refresh_token: &str) -> Result<AuthResponse, String> {
    let response = client
        .post(format!("{SUPABASE_URL}/auth/v1/token?grant_type=refresh_token"))
        .header("apikey", SUPABASE_ANON_KEY)
        .json(&serde_json::json!({ "refresh_token": refresh_token }))
        .send()
        .await
        .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;

    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err("SessionExpired".to_owned());
    }
    serde_json::from_str(&body).map_err(|_| "SessionExpired".to_owned())
}

pub async fn load_profile(client: &Client, access_token: &str, user_id: &str) -> Result<Profile, String> {
    let user_filter = format!("eq.{user_id}");
    let response = client
        .get(format!("{SUPABASE_URL}/rest/v1/e_profiles"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(access_token)
        .query(&[("select", "*"), ("id", user_filter.as_str())])
        .send()
        .await
        .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;

    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if status.as_u16() == 401 {
        return Err("SessionExpired".to_owned());
    }
    if !status.is_success() {
        return Err(auth_error_message(&body, "تعذر تحميل حسابك"));
    }
    let profiles: Vec<Profile> =
        serde_json::from_str(&body).map_err(|_| "تعذر قراءة بيانات الحساب".to_owned())?;
    profiles
        .into_iter()
        .next()
        .ok_or_else(|| "تعذر العثور على حسابك".to_owned())
}

pub fn validate_profile(profile: &Profile) -> Result<(), String> {
    if profile.role != "site" || !profile.active {
        return Err("هذا الحساب غير مخصص لتطبيق الميدان".to_owned());
    }
    Ok(())
}

pub fn session_near_expiry(session: &Session) -> bool {
    session.expires_at.saturating_sub(now_seconds_for_api()) < 300
}

pub fn auth_error_from_401() -> String {
    "SessionExpired".to_owned()
}
