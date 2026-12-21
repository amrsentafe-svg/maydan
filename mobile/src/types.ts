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
}

export interface ProjectAssignment {
  project_id: string;
  is_leader: boolean;
}

export interface ProjectWithAssignment {
  project: Project;
  is_leader: boolean;
}
