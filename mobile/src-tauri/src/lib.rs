mod api;
mod auth;
mod config;
mod models;

use api::{load_session, postgrest_get, postgrest_mutate, save_session};
use auth::{load_profile, login_request, validate_profile};
use models::{
    AddExpenseInput, CreateNeedInput, CustodyProject, CustodyTool, DailyReport, Expense,
    NeedRequest, ProfileSummary, Project, ProjectAssignment, ProjectDetail, ProjectFile,
    ProjectItem, ProjectWithAssignment, SaveReportInput, TeamMember, TodayReport, ToolCustody,
    Session,
};
use reqwest::Method;
use serde_json::{json, Value};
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

    let user_id = current.profile.id.clone();
    let user_filter = format!("eq.{user_id}");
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

fn current_session(state: &AppState, app: &AppHandle) -> Result<Session, String> {
    let dir = data_dir(app)?;
    let guard = state
        .session
        .lock()
        .map_err(|_| "تعذر فتح الجلسة".to_owned())?;
    guard
        .clone()
        .or_else(|| load_session(&dir))
        .ok_or_else(|| "SessionExpired".to_owned())
}

fn save_current_session(state: &AppState, app: &AppHandle, session: &Session) -> Result<(), String> {
    save_session(&data_dir(app)?, session)?;
    let mut guard = state
        .session
        .lock()
        .map_err(|_| "تعذر فتح الجلسة".to_owned())?;
    *guard = Some(session.clone());
    Ok(())
}

#[tauri::command]
async fn project_detail(
    state: State<'_, AppState>,
    app: AppHandle,
    project_id: String,
) -> Result<ProjectDetail, String> {
    let mut current = current_session(&state, &app)?;

    let project_filter = format!("eq.{project_id}");
    let project_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_projects",
        &[
            ("select", "id,code,name,location,status,progress,expected_start,expected_end,description".to_owned()),
            ("id", project_filter),
        ],
    )
    .await?;
    let projects: Vec<Project> =
        serde_json::from_value(project_value).map_err(|_| "تعذر قراءة المشروع".to_owned())?;
    let project = projects.into_iter().next().ok_or_else(|| "المشروع غير موجود".to_owned())?;

    let team_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_project_assignments",
        &[
            ("select", "user_id,is_leader,e_profiles(id,full_name)".to_owned()),
            ("project_id", format!("eq.{project_id}")),
            ("order", "created_at.asc".to_owned()),
        ],
    )
    .await?;
    let team_raw: Vec<Value> =
        serde_json::from_value(team_value).map_err(|_| "تعذر قراءة فريق المشروع".to_owned())?;
    let mut team = Vec::new();
    for row in team_raw {
        let user_id = row.get("user_id").and_then(Value::as_str).unwrap_or_default().to_owned();
        let is_leader = row.get("is_leader").and_then(Value::as_bool).unwrap_or(false);
        let profile = row.get("e_profiles").and_then(|value| serde_json::from_value::<ProfileSummary>(value.clone()).ok());
        team.push(TeamMember { user_id, is_leader, profile });
    }

    let items_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_project_items",
        &[
            ("select", "*".to_owned()),
            ("project_id", format!("eq.{project_id}")),
        ],
    )
    .await?;
    let items_raw: Vec<Value> =
        serde_json::from_value(items_value).map_err(|_| "تعذر قراءة مواد المشروع".to_owned())?;
    let items = items_raw
        .into_iter()
        .map(|data| {
            let id = data.get("id").and_then(Value::as_str).map(ToOwned::to_owned);
            let project_id = data
                .get("project_id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            ProjectItem { id, project_id, data }
        })
        .collect();

    let files_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_project_files",
        &[
            ("select", "id,name,kind,created_at".to_owned()),
            ("project_id", format!("eq.{project_id}")),
            ("order", "created_at.desc".to_owned()),
        ],
    )
    .await?;
    let files: Vec<ProjectFile> =
        serde_json::from_value(files_value).map_err(|_| "تعذر قراءة ملفات المشروع".to_owned())?;

    save_current_session(&state, &app, &current)?;
    Ok(ProjectDetail { project, team, items, files })
}

fn parse_daily_report(row: &Value) -> Option<DailyReport> {
    let author_name = row
        .get("e_profiles")
        .and_then(|value| value.get("full_name"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    Some(DailyReport {
        id: row.get("id")?.as_str()?.to_owned(),
        project_id: row.get("project_id")?.as_str()?.to_owned(),
        report_date: row.get("report_date")?.as_str()?.to_owned(),
        author_id: row.get("author_id")?.as_str()?.to_owned(),
        work_done: row.get("work_done")?.as_str()?.to_owned(),
        issues: row.get("issues").and_then(Value::as_str).map(ToOwned::to_owned),
        progress_percent: row.get("progress_percent").and_then(Value::as_i64).map(|value| value as i32),
        author_name,
    })
}

#[tauri::command]
async fn today_report(
    state: State<'_, AppState>,
    app: AppHandle,
    project_id: String,
    report_date: String,
) -> Result<TodayReport, String> {
    let mut current = current_session(&state, &app)?;
    let select = "id,project_id,report_date,author_id,work_done,issues,progress_percent,e_profiles(full_name)";
    let reports_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_daily_reports",
        &[
            ("select", select.to_owned()),
            ("project_id", format!("eq.{project_id}")),
            ("report_date", format!("eq.{report_date}")),
            ("order", "created_at.desc".to_owned()),
        ],
    )
    .await?;
    let rows: Vec<Value> =
        serde_json::from_value(reports_value).map_err(|_| "تعذر قراءة تقارير اليوم".to_owned())?;

    let mut my_report = None;
    let mut teammate_reports = Vec::new();
    for row in &rows {
        if let Some(report) = parse_daily_report(row) {
            if report.author_id == current.profile.id {
                my_report = Some(report);
            } else {
                teammate_reports.push(report);
            }
        }
    }

    save_current_session(&state, &app, &current)?;
    Ok(TodayReport { my_report, teammate_reports })
}

#[tauri::command]
async fn save_report(
    state: State<'_, AppState>,
    app: AppHandle,
    input: SaveReportInput,
) -> Result<DailyReport, String> {
    if input.work_done.trim().is_empty() {
        return Err("ما تم إنجازه مطلوب".to_owned());
    }
    if input.progress_percent < 0 || input.progress_percent > 100 {
        return Err("نسبة الإنجاز يجب أن تكون بين 0 و 100".to_owned());
    }
    let mut current = current_session(&state, &app)?;
    let author_id = current.profile.id.clone();
    let author_name = current.profile.full_name.clone();
    let project_id = input.project_id.clone();
    let report_date = input.report_date.clone();
    let project_filter = format!("eq.{project_id}");
    let report_date_filter = format!("eq.{report_date}");
    let author_filter = format!("eq.{author_id}");
    let existing_value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_daily_reports",
        &[
            ("select", "id".to_owned()),
            ("project_id", project_filter),
            ("report_date", report_date_filter),
            ("author_id", author_filter),
        ],
    )
    .await?;
    let existing_rows: Vec<Value> =
        serde_json::from_value(existing_value).map_err(|_| "تعذر تحميل التقرير".to_owned())?;
    let existing_id = existing_rows
        .first()
        .and_then(|row| row.get("id"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    let body = json!({
        "project_id": project_id,
        "report_date": report_date,
        "author_id": author_id,
        "work_done": input.work_done,
        "issues": input.issues,
        "progress_percent": input.progress_percent
    });
    let value = if let Some(existing_id) = existing_id {
        let id_filter = format!("eq.{existing_id}");
        postgrest_mutate(
            &state.client,
            &mut current,
            Method::PATCH,
            "/rest/v1/e_daily_reports",
            &[("id", id_filter)],
            &body,
        )
        .await?
    } else {
        postgrest_mutate(
            &state.client,
            &mut current,
            Method::POST,
            "/rest/v1/e_daily_reports",
            &[],
            &body,
        )
        .await?
    };
    let rows: Vec<Value> =
        serde_json::from_value(value).map_err(|_| "تعذر حفظ التقرير".to_owned())?;
    let mut saved = rows
        .first()
        .and_then(parse_daily_report)
        .ok_or_else(|| "تعذر حفظ التقرير".to_owned())?;
    saved.author_name = Some(author_name);

    save_current_session(&state, &app, &current)?;
    Ok(saved)
}

#[tauri::command]
async fn create_need(
    state: State<'_, AppState>,
    app: AppHandle,
    input: CreateNeedInput,
) -> Result<NeedRequest, String> {
    if input.details.trim().is_empty() {
        return Err("تفاصيل الطلب مطلوبة".to_owned());
    }
    let mut current = current_session(&state, &app)?;
    let requested_by = current.profile.id.clone();
    let requester_name = current.profile.full_name.clone();
    let project_id = input.project_id.clone();
    let body = json!({
        "project_id": project_id,
        "requested_by": requested_by,
        "details": input.details
    });
    let value = postgrest_mutate(
        &state.client,
        &mut current,
        Method::POST,
        "/rest/v1/e_needs_requests",
        &[],
        &body,
    )
    .await?;
    let rows: Vec<Value> =
        serde_json::from_value(value).map_err(|_| "تعذر إنشاء الطلب".to_owned())?;
    let row = rows.first().ok_or_else(|| "تعذر إنشاء الطلب".to_owned())?;
    let need = NeedRequest {
        id: row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
        project_id: row.get("project_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
        requested_by: row.get("requested_by").and_then(Value::as_str).unwrap_or_default().to_owned(),
        details: row.get("details").and_then(Value::as_str).unwrap_or_default().to_owned(),
        fulfilled_at: row.get("fulfilled_at").and_then(Value::as_str).map(ToOwned::to_owned),
        created_at: row.get("created_at").and_then(Value::as_str).map(ToOwned::to_owned),
        requester_name: Some(requester_name),
    };
    save_current_session(&state, &app, &current)?;
    Ok(need)
}

#[tauri::command]
async fn list_needs(
    state: State<'_, AppState>,
    app: AppHandle,
    project_id: String,
) -> Result<Vec<NeedRequest>, String> {
    let mut current = current_session(&state, &app)?;
    let value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_needs_requests",
        &[
            ("select", "id,project_id,requested_by,details,fulfilled_at,created_at,e_profiles(full_name)".to_owned()),
            ("project_id", format!("eq.{project_id}")),
            ("order", "created_at.desc".to_owned()),
        ],
    )
    .await?;
    let rows: Vec<Value> =
        serde_json::from_value(value).map_err(|_| "تعذر قراءة الطلبات".to_owned())?;
    let mut needs = Vec::new();
    for row in rows {
        let requester_name = row
            .get("e_profiles")
            .and_then(|profile| profile.get("full_name"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        needs.push(NeedRequest {
            id: row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            project_id: row.get("project_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            requested_by: row.get("requested_by").and_then(Value::as_str).unwrap_or_default().to_owned(),
            details: row.get("details").and_then(Value::as_str).unwrap_or_default().to_owned(),
            fulfilled_at: row.get("fulfilled_at").and_then(Value::as_str).map(ToOwned::to_owned),
            created_at: row.get("created_at").and_then(Value::as_str).map(ToOwned::to_owned),
            requester_name,
        });
    }
    save_current_session(&state, &app, &current)?;
    Ok(needs)
}

#[tauri::command]
async fn add_expense(
    state: State<'_, AppState>,
    app: AppHandle,
    input: AddExpenseInput,
) -> Result<Expense, String> {
    if input.amount <= 0.0 {
        return Err("المبلغ يجب أن يكون أكبر من صفر".to_owned());
    }
    let mut current = current_session(&state, &app)?;
    let user_id = current.profile.id.clone();
    let project_id = input.project_id.clone();
    let description = input.description.clone();
    let expense_date = input.expense_date.clone();
    let body = json!({
        "project_id": project_id,
        "user_id": user_id,
        "amount": input.amount,
        "description": description,
        "expense_date": expense_date
    });
    let value = postgrest_mutate(
        &state.client,
        &mut current,
        Method::POST,
        "/rest/v1/e_expenses",
        &[],
        &body,
    )
    .await?;
    let rows: Vec<Value> =
        serde_json::from_value(value).map_err(|_| "تعذر إضافة المصروف".to_owned())?;
    let row = rows.first().ok_or_else(|| "تعذر إضافة المصروف".to_owned())?;
    let expense = Expense {
        id: row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
        project_id: row.get("project_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
        user_id: row.get("user_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
        amount: row.get("amount").cloned().unwrap_or(Value::Null),
        description: row.get("description").and_then(Value::as_str).map(ToOwned::to_owned),
        expense_date: row.get("expense_date").and_then(Value::as_str).unwrap_or_default().to_owned(),
        created_at: row.get("created_at").and_then(Value::as_str).map(ToOwned::to_owned),
    };
    save_current_session(&state, &app, &current)?;
    Ok(expense)
}

#[tauri::command]
async fn my_expenses(
    state: State<'_, AppState>,
    app: AppHandle,
    project_id: String,
) -> Result<Vec<Expense>, String> {
    let mut current = current_session(&state, &app)?;
    let user_id = current.profile.id.clone();
    let project_filter = format!("eq.{project_id}");
    let user_filter = format!("eq.{user_id}");
    let value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_expenses",
        &[
            ("select", "id,project_id,user_id,amount,description,expense_date,created_at".to_owned()),
            ("project_id", project_filter),
            ("user_id", user_filter),
            ("order", "expense_date.desc,created_at.desc".to_owned()),
        ],
    )
    .await?;
    let rows: Vec<Value> =
        serde_json::from_value(value).map_err(|_| "تعذر قراءة المصروفات".to_owned())?;
    let mut expenses = Vec::new();
    for row in rows {
        expenses.push(Expense {
            id: row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            project_id: row.get("project_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            user_id: row.get("user_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            amount: row.get("amount").cloned().unwrap_or(Value::Null),
            description: row.get("description").and_then(Value::as_str).map(ToOwned::to_owned),
            expense_date: row.get("expense_date").and_then(Value::as_str).unwrap_or_default().to_owned(),
            created_at: row.get("created_at").and_then(Value::as_str).map(ToOwned::to_owned),
        });
    }
    save_current_session(&state, &app, &current)?;
    Ok(expenses)
}

#[tauri::command]
async fn my_custody(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<Vec<ToolCustody>, String> {
    let mut current = current_session(&state, &app)?;
    let user_id = current.profile.id.clone();
    let user_filter = format!("eq.{user_id}");
    let value = postgrest_get(
        &state.client,
        &mut current,
        "/rest/v1/e_tool_custody",
        &[
            ("select", "id,tool_id,project_id,issued_at,returned_at,e_tools(id,name,serial_no),e_projects(id,name)".to_owned()),
            ("user_id", user_filter),
            ("returned_at", "is.null".to_owned()),
            ("order", "issued_at.desc".to_owned()),
        ],
    )
    .await?;
    let rows: Vec<Value> =
        serde_json::from_value(value).map_err(|_| "تعذر قراءة العهدة".to_owned())?;
    let mut custody = Vec::new();
    for row in rows {
        let tool_value = row.get("e_tools").cloned().unwrap_or(json!({}));
        let tool: CustodyTool = serde_json::from_value(tool_value)
            .map_err(|_| "تعذر قراءة بيانات العدة".to_owned())?;
        let project = row
            .get("e_projects")
            .and_then(|value| serde_json::from_value::<CustodyProject>(value.clone()).ok());
        custody.push(ToolCustody {
            id: row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            tool_id: row.get("tool_id").and_then(Value::as_str).unwrap_or_default().to_owned(),
            project_id: row.get("project_id").and_then(Value::as_str).map(ToOwned::to_owned),
            issued_at: row.get("issued_at").and_then(Value::as_str).unwrap_or_default().to_owned(),
            returned_at: row.get("returned_at").and_then(Value::as_str).map(ToOwned::to_owned),
            tool,
            project,
        });
    }
    save_current_session(&state, &app, &current)?;
    Ok(custody)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            login,
            logout,
            session,
            my_projects,
            project_detail,
            today_report,
            save_report,
            create_need,
            list_needs,
            add_expense,
            my_expenses,
            my_custody
        ])
        .run(tauri::generate_context!())
        .expect("error while running Maydan");
}
