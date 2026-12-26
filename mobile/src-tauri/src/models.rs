use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub role: String,
    pub active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub profile: Profile,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub code: Option<String>,
    pub name: String,
    pub location: Option<String>,
    pub status: String,
    pub progress: i32,
    pub expected_start: Option<String>,
    pub expected_end: Option<String>,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectAssignment {
    pub project_id: String,
    pub is_leader: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectWithAssignment {
    pub project: Project,
    pub is_leader: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub id: Option<String>,
    pub full_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeamMember {
    pub user_id: String,
    pub is_leader: bool,
    pub profile: Option<ProfileSummary>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectItem {
    pub id: Option<String>,
    pub project_id: Option<String>,
    pub data: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectFile {
    pub id: String,
    pub name: String,
    pub kind: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectDetail {
    pub project: Project,
    pub team: Vec<TeamMember>,
    pub items: Vec<ProjectItem>,
    pub files: Vec<ProjectFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DailyReport {
    pub id: String,
    pub project_id: String,
    pub report_date: String,
    pub author_id: String,
    pub work_done: String,
    pub issues: Option<String>,
    pub progress_percent: Option<i32>,
    pub author_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TodayReport {
    pub my_report: Option<DailyReport>,
    pub teammate_reports: Vec<DailyReport>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveReportInput {
    pub project_id: String,
    pub report_date: String,
    pub work_done: String,
    pub issues: Option<String>,
    pub progress_percent: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NeedRequest {
    pub id: String,
    pub project_id: String,
    pub requested_by: String,
    pub details: String,
    pub fulfilled_at: Option<String>,
    pub created_at: Option<String>,
    pub requester_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateNeedInput {
    pub project_id: String,
    pub details: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Expense {
    pub id: String,
    pub project_id: String,
    pub user_id: String,
    pub amount: Value,
    pub description: Option<String>,
    pub expense_date: String,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AddExpenseInput {
    pub project_id: String,
    pub amount: f64,
    pub description: Option<String>,
    pub expense_date: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustodyTool {
    pub id: String,
    pub name: String,
    pub serial_no: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustodyProject {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolCustody {
    pub id: String,
    pub tool_id: String,
    pub project_id: Option<String>,
    pub issued_at: String,
    pub returned_at: Option<String>,
    pub tool: CustodyTool,
    pub project: Option<CustodyProject>,
}
