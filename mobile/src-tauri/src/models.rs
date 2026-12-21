use serde::{Deserialize, Serialize};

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
