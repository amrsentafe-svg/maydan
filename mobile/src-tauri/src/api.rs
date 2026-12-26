use crate::auth::{refresh_request, session_near_expiry};
use crate::config::{BACKEND_API_URL, SUPABASE_ANON_KEY, SUPABASE_URL};
use crate::models::Session;
use reqwest::{Client, Response};
use serde_json::Value;
use reqwest::Method;

pub fn session_file(path: &std::path::Path) -> std::path::PathBuf {
    path.join("maydan-session.json")
}

pub fn save_session(path: &std::path::Path, session: &Session) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|_| "تعذر تجهيز التخزين الخاص".to_owned())?;
    let file = session_file(path);
    let contents = serde_json::to_vec(session).map_err(|_| "تعذر حفظ الجلسة".to_owned())?;
    std::fs::write(file, contents).map_err(|_| "تعذر حفظ الجلسة".to_owned())
}

pub fn load_session(path: &std::path::Path) -> Option<Session> {
    std::fs::read(session_file(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

fn backend_error(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value.get("error").and_then(Value::as_str).map(ToOwned::to_owned))
        .unwrap_or_else(|| "تعذر تنفيذ الطلب".to_owned())
}

async fn response_body(response: Response) -> Result<Value, String> {
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if status.is_success() {
        return serde_json::from_str(&body).map_err(|_| "استجابة الخادم غير صالحة".to_owned());
    }
    if status.as_u16() == 401 {
        return Err("SessionExpired".to_owned());
    }
    Err(backend_error(&body))
}

pub async fn refresh_if_needed(client: &Client, session: &mut Session) -> Result<(), String> {
    if session_near_expiry(session) {
        let refresh_token = session.refresh_token.clone();
        let refreshed = refresh_request(client, &refresh_token).await?;
        session.access_token = refreshed.access_token;
        session.refresh_token = refreshed.refresh_token;
        session.expires_at = crate::auth::now_seconds_for_api() + refreshed.expires_in;
    }
    Ok(())
}

pub async fn postgrest_get(
    client: &Client,
    session: &mut Session,
    path: &str,
    query: &[(&str, String)],
) -> Result<Value, String> {
    refresh_if_needed(client, session).await?;

    let query_refs: Vec<(&str, &str)> =
        query.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let mut response = client
        .get(format!("{SUPABASE_URL}{path}"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(&session.access_token)
        .query(&query_refs)
        .send()
        .await
        .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;

    if response.status().as_u16() == 401 {
        let refresh_token = session.refresh_token.clone();
        let refreshed = refresh_request(client, &refresh_token).await?;
        session.access_token = refreshed.access_token;
        session.refresh_token = refreshed.refresh_token;
        session.expires_at = crate::auth::now_seconds_for_api() + refreshed.expires_in;
        let retry_refs: Vec<(&str, &str)> =
            query.iter().map(|(key, value)| (*key, value.as_str())).collect();
        response = client
            .get(format!("{SUPABASE_URL}{path}"))
            .header("apikey", SUPABASE_ANON_KEY)
            .bearer_auth(&session.access_token)
            .query(&retry_refs)
            .send()
            .await
            .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;
    }
    response_body(response).await
}

pub async fn backend_get(client: &Client, session: &Session, path: &str) -> Result<Value, String> {
    let response = client
        .get(format!("{BACKEND_API_URL}{path}"))
        .bearer_auth(&session.access_token)
        .send()
        .await
        .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;
    response_body(response).await
}

pub async fn postgrest_mutate(
    client: &Client,
    session: &mut Session,
    method: Method,
    path: &str,
    query: &[(&str, String)],
    body: &Value,
) -> Result<Value, String> {
    refresh_if_needed(client, session).await?;

    let query_refs: Vec<(&str, &str)> =
        query.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let mut response = client
        .request(method.clone(), format!("{SUPABASE_URL}{path}"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(&session.access_token)
        .header("Prefer", "return=representation")
        .query(&query_refs)
        .json(body)
        .send()
        .await
        .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;

    if response.status().as_u16() == 401 {
        let refresh_token = session.refresh_token.clone();
        let refreshed = refresh_request(client, &refresh_token).await?;
        session.access_token = refreshed.access_token;
        session.refresh_token = refreshed.refresh_token;
        session.expires_at = crate::auth::now_seconds_for_api() + refreshed.expires_in;
        let retry_refs: Vec<(&str, &str)> =
            query.iter().map(|(key, value)| (*key, value.as_str())).collect();
        response = client
            .request(method, format!("{SUPABASE_URL}{path}"))
            .header("apikey", SUPABASE_ANON_KEY)
            .bearer_auth(&session.access_token)
            .header("Prefer", "return=representation")
            .query(&retry_refs)
            .json(body)
            .send()
            .await
            .map_err(|_| "تعذر الاتصال بالخادم".to_owned())?;
    }
    response_body(response).await
}
