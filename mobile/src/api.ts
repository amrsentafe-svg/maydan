import { invoke } from "@tauri-apps/api/core";
import type {
  AddExpenseInput,
  CreateNeedInput,
  Expense,
  ProjectDetail,
  ProjectWithAssignment,
  SaveReportInput,
  Session,
  TodayReport,
  ToolCustody,
  NeedRequest,
  DailyReport,
} from "./types";

export async function login(email: string, password: string): Promise<Session> {
  return invoke("login", { email, password });
}

export async function logout(): Promise<void> {
  return invoke("logout");
}

export async function session(): Promise<Session | null> {
  return invoke("session");
}

export async function myProjects(): Promise<ProjectWithAssignment[]> {
  return invoke("my_projects");
}

export async function projectDetail(projectId: string): Promise<ProjectDetail> {
  return invoke("project_detail", { projectId });
}

export async function todayReport(projectId: string, reportDate: string): Promise<TodayReport> {
  return invoke("today_report", { projectId, reportDate });
}

export async function saveReport(input: SaveReportInput): Promise<DailyReport> {
  return invoke("save_report", { input });
}

export async function createNeed(input: CreateNeedInput): Promise<NeedRequest> {
  return invoke("create_need", { input });
}

export async function listNeeds(projectId: string): Promise<NeedRequest[]> {
  return invoke("list_needs", { projectId });
}

export async function addExpense(input: AddExpenseInput): Promise<Expense> {
  return invoke("add_expense", { input });
}

export async function myExpenses(projectId: string): Promise<Expense[]> {
  return invoke("my_expenses", { projectId });
}

export async function myCustody(): Promise<ToolCustody[]> {
  return invoke("my_custody");
}
