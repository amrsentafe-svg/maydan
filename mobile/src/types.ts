export interface Profile {
  id: string;
  full_name: string;
  phone?: string | null;
  role: "site";
  active: boolean;
}

export interface Session {
  profile: Profile;
  access_token: string;
  refresh_token: string;
  expires_at: number;
}

export interface Project {
  id: string;
  code?: string | null;
  name: string;
  location?: string | null;
  status: string;
  progress: number;
  expected_start?: string | null;
  expected_end?: string | null;
  description?: string | null;
}

export interface ProjectAssignment {
  project_id: string;
  is_leader: boolean;
}

export interface ProjectWithAssignment {
  project: Project;
  is_leader: boolean;
}

export interface ProfileSummary {
  id?: string;
  full_name?: string;
}

export interface TeamMember {
  user_id: string;
  is_leader: boolean;
  profile?: ProfileSummary | null;
}

export interface ProjectItem {
  id?: string;
  project_id?: string;
  data: Record<string, unknown>;
}

export interface ProjectFile {
  id: string;
  name: string;
  kind?: string | null;
  created_at?: string | null;
}

export interface ProjectDetail {
  project: Project;
  team: TeamMember[];
  items: ProjectItem[];
  files: ProjectFile[];
}

export interface DailyReport {
  id: string;
  project_id: string;
  report_date: string;
  author_id: string;
  work_done: string;
  issues?: string | null;
  progress_percent?: number | null;
  author_name?: string | null;
}

export interface TodayReport {
  my_report?: DailyReport | null;
  teammate_reports: DailyReport[];
}

export interface SaveReportInput {
  project_id: string;
  report_date: string;
  work_done: string;
  issues?: string | null;
  progress_percent: number;
}

export interface NeedRequest {
  id: string;
  project_id: string;
  requested_by: string;
  details: string;
  fulfilled_at?: string | null;
  created_at?: string | null;
  requester_name?: string | null;
}

export interface CreateNeedInput {
  project_id: string;
  details: string;
}

export interface Expense {
  id: string;
  project_id: string;
  user_id: string;
  amount: number | string;
  description?: string | null;
  expense_date: string;
  created_at?: string | null;
}

export interface AddExpenseInput {
  project_id: string;
  amount: number;
  description?: string | null;
  expense_date: string;
}

export interface CustodyTool {
  id: string;
  name: string;
  serial_no?: string | null;
}

export interface CustodyProject {
  id: string;
  name: string;
}

export interface ToolCustody {
  id: string;
  tool_id: string;
  project_id?: string | null;
  issued_at: string;
  returned_at?: string | null;
  tool: CustodyTool;
  project?: CustodyProject | null;
}
