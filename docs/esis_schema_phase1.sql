-- ESIS: قاعدة بيانات المرحلة 1 (تركيبات) + أساس المراحل 2 و 3
-- شغّله في Supabase SQL Editor (أو كـ migration)

-- ============ الأنواع ============
create type user_role as enum ('admin', 'sales', 'site', 'client');
create type project_status as enum (
  'inspection_requested',  -- طلب المعاينة
  'inspected',             -- تمت المعاينة
  'in_progress',           -- قيد التنفيذ
  'testing',               -- الاختبار والتشغيل
  'delivered',             -- التسليم النهائي
  'suspended',             -- معلق
  'cancelled'
);

-- ============ العملاء والمستخدمين ============
create table e_clients (
  id uuid primary key default gen_random_uuid(),
  name text not null,
  phone text,
  created_at timestamptz not null default now()
);

create table e_profiles (
  id uuid primary key references auth.users(id) on delete cascade,
  full_name text not null,
  phone text,
  role user_role not null default 'site',
  client_id uuid references e_clients(id),   -- يُملأ فقط لمستخدمي العملاء
  active boolean not null default true,
  created_at timestamptz not null default now(),
  constraint client_role_has_client check ((role = 'client') = (client_id is not null))
);

-- ============ المشاريع ============
create table e_projects (
  id uuid primary key default gen_random_uuid(),
  code text unique,
  name text not null,
  client_id uuid not null references e_clients(id),
  location text,
  system_required text,           -- النظام المطلوب
  description text,
  status project_status not null default 'inspection_requested',
  progress int not null default 0 check (progress between 0 and 100),
  expected_start date,
  expected_end date,
  created_by uuid references e_profiles(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- التكليفات: المدير يكلّف مهندسين وفنيين، وواحد منهم قائد الفريق
create table e_project_assignments (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  user_id uuid not null references e_profiles(id),
  is_leader boolean not null default false,
  start_date date,
  end_date date,
  created_at timestamptz not null default now(),
  unique (project_id, user_id)
);
create unique index one_leader_per_project
  on e_project_assignments(project_id) where is_leader;

-- ============ العمل الميداني ============
create table e_inspections (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  inspector_id uuid references e_profiles(id),
  scheduled_at timestamptz,
  done_at timestamptz,
  notes text,
  created_at timestamptz not null default now()
);

-- تقرير واحد للمشروع في اليوم، يكتبه القائد، يظهر مباشرة بدون اعتماد
create table e_daily_reports (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  report_date date not null default current_date,
  author_id uuid not null references e_profiles(id),
  work_done text not null,        -- ما تم إنجازه
  issues text,                    -- المعوقات والمشكلات
  progress_percent int check (progress_percent between 0 and 100),
  created_at timestamptz not null default now(),
  unique (project_id, report_date)
);

-- طلبات الأدوات والاحتياجات (بدون موافقات)
create table e_needs_requests (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  requested_by uuid not null references e_profiles(id),
  details text not null,
  fulfilled_at timestamptz,       -- يعلّمها الأدمن عند التوفير
  created_at timestamptz not null default now()
);

create table e_tools (
  id uuid primary key default gen_random_uuid(),
  name text not null,
  serial_no text,
  created_at timestamptz not null default now()
);

create table e_tool_custody (       -- العهد
  id uuid primary key default gen_random_uuid(),
  tool_id uuid not null references e_tools(id),
  user_id uuid not null references e_profiles(id),
  project_id uuid references e_projects(id),
  issued_at timestamptz not null default now(),
  returned_at timestamptz
);

create table e_expenses (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  user_id uuid not null references e_profiles(id),
  amount numeric(12,2) not null check (amount > 0),
  description text,
  expense_date date not null default current_date,
  created_at timestamptz not null default now()
);

-- ============ الملفات والمحادثة (مشتركة مع بوابة العميل) ============
create table e_project_files (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  kind text not null,             -- photo | pdf | dwg | other
  name text not null,
  storage_path text not null,     -- في bucket اسمه project-files: <project_id>/<file>
  visible_to_client boolean not null default false,
  uploaded_by uuid not null references e_profiles(id),
  created_at timestamptz not null default now()
);

create table e_project_notes (      -- الملاحظات والاستفسارات بين العميل والشركة
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references e_projects(id) on delete cascade,
  author_id uuid not null references e_profiles(id),
  body text not null,
  created_at timestamptz not null default now()
);

create index on e_project_assignments(user_id);
create index on e_daily_reports(project_id, report_date desc);
create index on e_project_files(project_id);
create index on e_project_notes(project_id, created_at);

-- ============ دوال الصلاحيات ============
create function auth_role() returns user_role
language sql stable security definer set search_path = public as $$
  select role from e_profiles where id = auth.uid() and active
$$;

create function is_admin() returns boolean
language sql stable security definer set search_path = public as $$
  select coalesce(auth_role() = 'admin', false)
$$;

create function is_project_member(pid uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select exists (select 1 from e_project_assignments
                 where project_id = pid and user_id = auth.uid())
         and coalesce(auth_role() = 'site', false)
$$;

create function is_project_leader(pid uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select exists (select 1 from e_project_assignments
                 where project_id = pid and user_id = auth.uid() and is_leader)
         and coalesce(auth_role() = 'site', false)
$$;

create function is_project_client(pid uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select exists (select 1 from e_projects p
                 join e_profiles pr on pr.client_id = p.client_id
                 where p.id = pid and pr.id = auth.uid() and pr.active)
$$;

create function is_project_sales(pid uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select exists (select 1 from e_projects
                 where id = pid and created_by = auth.uid())
         and coalesce(auth_role() = 'sales', false)
$$;

-- تحديث نسبة إنجاز المشروع تلقائياً من تقرير القائد
create function sync_project_progress() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  if new.progress_percent is not null then
    update e_projects set progress = new.progress_percent, updated_at = now()
    where id = new.project_id;
  end if;
  return new;
end $$;

create trigger trg_sync_progress
after insert or update on e_daily_reports
for each row execute function sync_project_progress();

-- ============ RLS ============
alter table e_clients enable row level security;
alter table e_profiles enable row level security;
alter table e_projects enable row level security;
alter table e_project_assignments enable row level security;
alter table e_inspections enable row level security;
alter table e_daily_reports enable row level security;
alter table e_needs_requests enable row level security;
alter table e_tools enable row level security;
alter table e_tool_custody enable row level security;
alter table e_expenses enable row level security;
alter table e_project_files enable row level security;
alter table e_project_notes enable row level security;

-- e_profiles: كل واحد يشوف نفسه، والأدمن يدير الكل (تغيير الدور للأدمن فقط)
create policy profiles_self on e_profiles for select using (id = auth.uid());
create policy profiles_admin on e_profiles for all using (is_admin()) with check (is_admin());
create policy profiles_team on e_profiles for select using (
  exists (select 1 from e_project_assignments a1
          join e_project_assignments a2 on a1.project_id = a2.project_id
          where a1.user_id = auth.uid() and a2.user_id = e_profiles.id)
);

-- e_clients
create policy clients_admin on e_clients for all using (is_admin()) with check (is_admin());
create policy clients_sales on e_clients for select using (auth_role() = 'sales');
create policy clients_sales_ins on e_clients for insert with check (auth_role() = 'sales');
create policy clients_own on e_clients for select using (
  id = (select client_id from e_profiles where id = auth.uid())
);

-- e_projects
create policy projects_admin on e_projects for all using (is_admin()) with check (is_admin());
create policy projects_sales_sel on e_projects for select using (is_project_sales(id));
create policy projects_sales_ins on e_projects for insert with check (
  auth_role() = 'sales' and created_by = auth.uid()
);
create policy projects_member on e_projects for select using (is_project_member(id));
create policy projects_client on e_projects for select using (is_project_client(id));

-- assignments
create policy assign_admin on e_project_assignments for all using (is_admin()) with check (is_admin());
create policy assign_member on e_project_assignments for select using (is_project_member(project_id));

-- e_inspections
create policy insp_admin on e_inspections for all using (is_admin()) with check (is_admin());
create policy insp_member on e_inspections for all
  using (is_project_member(project_id)) with check (is_project_member(project_id));

-- e_daily_reports: القائد يكتب، الفريق والأدمن يقرؤون، العميل لا يرى التقارير اليومية
create policy rep_admin on e_daily_reports for all using (is_admin()) with check (is_admin());
create policy rep_member_sel on e_daily_reports for select using (is_project_member(project_id));
create policy rep_leader_ins on e_daily_reports for insert with check (
  is_project_leader(project_id) and author_id = auth.uid()
);
create policy rep_leader_upd on e_daily_reports for update
  using (is_project_leader(project_id)) with check (is_project_leader(project_id));

-- e_needs_requests
create policy need_admin on e_needs_requests for all using (is_admin()) with check (is_admin());
create policy need_member_sel on e_needs_requests for select using (is_project_member(project_id));
create policy need_leader_ins on e_needs_requests for insert with check (
  is_project_leader(project_id) and requested_by = auth.uid()
);

-- e_tools / custody
create policy tools_admin on e_tools for all using (is_admin()) with check (is_admin());
create policy custody_admin on e_tool_custody for all using (is_admin()) with check (is_admin());
create policy custody_own on e_tool_custody for select using (user_id = auth.uid());
create policy tools_own on e_tools for select using (
  exists (select 1 from e_tool_custody c where c.tool_id = e_tools.id and c.user_id = auth.uid())
);

-- e_expenses
create policy exp_admin on e_expenses for all using (is_admin()) with check (is_admin());
create policy exp_own_sel on e_expenses for select using (user_id = auth.uid());
create policy exp_member_ins on e_expenses for insert with check (
  user_id = auth.uid() and is_project_member(project_id)
);

-- e_project_files
create policy files_admin on e_project_files for all using (is_admin()) with check (is_admin());
create policy files_member_sel on e_project_files for select using (is_project_member(project_id));
create policy files_member_ins on e_project_files for insert with check (
  is_project_member(project_id) and uploaded_by = auth.uid()
);
create policy files_sales on e_project_files for all
  using (is_project_sales(project_id))
  with check (is_project_sales(project_id) and uploaded_by = auth.uid());
create policy files_client_sel on e_project_files for select using (
  is_project_client(project_id) and visible_to_client
);
create policy files_client_ins on e_project_files for insert with check (
  is_project_client(project_id) and uploaded_by = auth.uid() and visible_to_client
);

-- e_project_notes: بين العميل والشركة (الأدمن والسيلز)، فريق الموقع لا يراها
create policy notes_admin on e_project_notes for all using (is_admin()) with check (is_admin());
create policy notes_sales_sel on e_project_notes for select using (is_project_sales(project_id));
create policy notes_client_sel on e_project_notes for select using (is_project_client(project_id));
create policy notes_client_ins on e_project_notes for insert with check (
  is_project_client(project_id) and author_id = auth.uid()
);

-- ============ Storage ============
-- أنشئ bucket خاص اسمه project-files من لوحة Supabase.
-- رفع وتنزيل الأدمن والفريق يتم بسياسات على storage.objects حسب أول مجلد (project_id)،
-- وملفات العميل تُنزَّل عبر روابط موقّعة (signed URLs) يولّدها الـ Backend بعد فحص الصلاحية.

-- ملاحظة: إنشاء المستخدمين (وربط auth.users بـ e_profiles) يتم من الـ Backend
-- بصلاحية service_role فقط، ولا يوجد تسجيل ذاتي.
