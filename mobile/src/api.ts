import { invoke } from "@tauri-apps/api/core";
import type { ProjectWithAssignment, Session } from "./types";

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
