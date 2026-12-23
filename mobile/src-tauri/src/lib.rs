mod api;
mod auth;
mod config;
mod models;

use api::{load_session, postgrest_get, save_session};
use auth::{load_profile, login_request, validate_profile};
use models::{Project, ProjectAssignment, ProjectWithAssignment, Session};
use tauri::{AppHandle, Manager, State};

use crate::auth::AppState;

fn data_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|_| "تعذر الوصول إلى التخزين الخاص".to_owned())
}

#[tauri::command]
async fn login(
    app: AppHandle,
    state: State<'_, AppState>,
    email: String,
    password: String,
) -> Result<Session, String> {
    let auth_response = login_request(&state.client, &email, &password).await?;
    let profile = load_profile(&state.client, &auth_response.access_token, &auth_response.user.id).await?;
    validate_profile(&profile)?;

    let session = Session {
        profile,
        access_token: auth_response.access_token,
        refresh_token: auth_response.refresh_token,
        expires_at: auth::now_seconds_for_api() + auth_response.expires_in,
    };
    save_session(&data_dir(&app)?, &session)?;
    {
        let mut guard = state
            .session
            .lock()
            .map_err(|_| "تعذر فتح الجلسة".to_owned())?;
        *guard = Some(session.clone());
    }
    Ok(session)
}

#[tauri::command]
async fn logout(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut guard = state
            .session
            .lock()
            .map_err(|_| "تعذر فتح الجلسة".to_owned())?;
        *guard = None;
    }
    let file = api::session_file(&data_dir(&app)?);
    match std::fs::remove_file(file) {
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("تعذر تسجيل الخروج".to_owned()),
    }
}

#[tauri::command]
async fn session(app: AppHandle, state: State<'_, AppState>) -> Result<Option<Session>, String> {
    let dir = data_dir(&app)?;
    let mut current = {
        let guard = state
            .session
            .lock()
            .map_err(|_| "تعذر فتح الجلسة".to_owned())?;
        match guard.clone() {
            Some(value) => value,
            None => match load_session(&dir) {
                Some(value) => value,
                None => return Ok(None),
            },
        }
    };

    match api::refresh_if_needed(&state.client, &mut current).await {
        Ok(_) => {
            if let Err(error) = validate_profile(&current.profile) {
                *state.session.lock().map_err(|_| "تعذر فتح الجلسة".to_owned())? = None;
                let _ = std::fs::remove_file(api::session_file(&dir));
                return Err(error);
            }
            save_session(&dir, &current)?;
            *state.session.lock().map_err(|_| "تعذر فتح الجلسة".to_owned())? =
                Some(current.clone());
            Ok(Some(current))
        }
        Err(_) => {
            *state.session.lock().map_err(|_| "تعذر فتح الجلسة".to_owned())? = None;
            let _ = std::fs::remove_file(api::session_file(&dir));
            Err("SessionExpired".to_owned())
        }
    }
}

#[tauri::command]
async fn my_projects(state: State<'_, AppState>, app: AppHandle) -> Result<Vec<ProjectWithAssignment>, String> {
    let dir = data_dir(&app)?;
    let mut current = {
        let guard = state
            .session
            .lock()
            .map_err(|_| "تعذر فتح الجلسة".to_owned())?;
        guard
            .clone()
            .or_else(|| load_session(&dir))
            .ok_or_else(|| "SessionExpired".to_owned())?
    };

    let user_filter = format!("eq.{}", current.profile.id);
    let assignments_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_project_assignments",
        &[
            ("select", "project_id,is_leader".to_owned()),
            ("user_id", user_filter),
        ],
    )
    .await?;
    let assignments: Vec<ProjectAssignment> = serde_json::from_value(assignments_value)
        .map_err(|_| "تعذر قراءة تكليفات المشاريع".to_owned())?;

    if assignments.is_empty() {
        save_session(&dir, &current)?;
        *state.session.lock().map_err(|_| "تعذر فتح الجلسة".to_owned())? = Some(current);
        return Ok(Vec::new());
    }

    let ids = assignments
        .iter()
        .map(|assignment| assignment.project_id.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let projects_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_projects",
        &[
            ("select", "id,code,name,location,status,progress,expected_start,expected_end".to_owned()),
            ("id", format!("in.({ids})")),
            ("order", "name.asc".to_owned()),
        ],
    )
    .await?;
    let projects: Vec<Project> = serde_json::from_value(projects_value)
        .map_err(|_| "تعذر قراءة المشاريع".to_owned())?;

    let mut result = Vec::new();
    for project in projects {
        let is_leader = assignments
            .iter()
            .find(|assignment| assignment.project_id == project.id)
            .map(|assignment| assignment.is_leader)
            .unwrap_or(false);
        result.push(ProjectWithAssignment { project, is_leader });
    }

    save_session(&dir, &current)?;
    *state.session.lock().map_err(|_| "تعذر فتح الجلسة".to_owned())? = Some(current);
    Ok(result)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![login, logout, session, my_projects])
        .run(tauri::generate_context!())
        .expect("error while running Maydan");
}
