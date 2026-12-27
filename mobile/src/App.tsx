import { useCallback, useEffect, useState } from "react";
import {
  ArrowRight,
  CalendarDays,
  CircleUserRound,
  FolderKanban,
  LogOut,
  PackageCheck,
  RefreshCw,
  ShieldCheck,
  Wrench,
} from "lucide-react";
import { brand, brandLogo } from "./brand";
import {
  addExpense,
  createNeed,
  login,
  listNeeds,
  logout,
  myCustody,
  myExpenses,
  myProjects,
  projectDetail,
  saveReport,
  session,
  todayReport,
} from "./api";
import type {
  DailyReport,
  Expense,
  NeedRequest,
  ProjectDetail,
  ProjectItem,
  ProjectWithAssignment,
  Session,
  ToolCustody,
} from "./types";

type Tab = "today" | "projects" | "custody" | "account";

const statusLabels: Record<string, string> = {
  inspection_requested: "بانتظار المعاينة",
  inspected: "تمت المعاينة",
  in_progress: "قيد التنفيذ",
  testing: "الاختبار والتشغيل",
  delivered: "تم التسليم",
  suspended: "معلق",
  cancelled: "ملغي",
};

function statusClass(status: string) {
  if (status === "delivered") return "badge success";
  if (status === "suspended" || status === "cancelled") return "badge warn";
  if (status === "in_progress") return "badge info";
  return "badge neutral";
}

function cairoDate(): string {
  const parts = new Intl.DateTimeFormat("en-CA", {
    timeZone: "Africa/Cairo",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).formatToParts(new Date());
  const values = Object.fromEntries(parts.map((part) => [part.type, part.value]));
  return `${values.year}-${values.month}-${values.day}`;
}

function LoginScreen({ onLogin }: { onLogin: (session: Session) => void }) {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  async function submitForm(event: React.FormEvent) {
    event.preventDefault();
    setError("");
    setLoading(true);
    try {
      onLogin(await login(email.trim(), password));
    } catch (message) {
      setError(typeof message === "string" ? message : "تعذر تسجيل الدخول");
    } finally {
      setLoading(false);
    }
  }

  return (
    <main className="login-shell">
      <section className="login-card" aria-label="تسجيل الدخول">
        <img className="brand-logo" src={brandLogo} alt="" />
        <h1>{brand.appNameAr}</h1>
        <p className="tagline">{brand.tagline}</p>
        <form onSubmit={submitForm}>
          <label>
            البريد الإلكتروني
            <input type="email" inputMode="email" autoComplete="email" value={email}
              onChange={(event) => setEmail(event.target.value)} required />
          </label>
          <label>
            كلمة المرور
            <input type="password" autoComplete="current-password" value={password}
              onChange={(event) => setPassword(event.target.value)} required />
          </label>
          {error && <div className="error-toast" role="alert">{error}</div>}
          <button className="primary-button" type="submit" disabled={loading}>
            {loading ? "جاري الدخول..." : "دخول"}
          </button>
        </form>
      </section>
    </main>
  );
}

function ProgressRing({ value }: { value: number }) {
  const safe = Math.max(0, Math.min(100, value));
  return (
    <div className="progress-ring" style={{ "--progress": `${safe * 3.6}deg` } as React.CSSProperties}>
      <div><strong>{safe}%</strong><span>التقدم</span></div>
    </div>
  );
}

function ProjectCard({
  item,
  sent,
  onOpen,
}: {
  item: ProjectWithAssignment;
  sent?: boolean;
  onOpen: () => void;
}) {
  return (
    <article className="project-card clickable" onClick={onOpen} role="button" tabIndex={0}
      onKeyDown={(event) => { if (event.key === "Enter") onOpen(); }}>
      <div className="project-card-head">
        <div>
          {item.is_leader && <span className="leader-badge"><ShieldCheck size={14} /> مسؤول الموقع</span>}
          <h3>{item.project.name}</h3>
        </div>
        <span className={statusClass(item.project.status)}>{statusLabels[item.project.status] ?? item.project.status}</span>
      </div>
      {item.project.location && <p className="location">{item.project.location}</p>}
      {sent !== undefined && (
        <div className={`report-status ${sent ? "sent" : "missing"}`}>
          {sent ? "تم الإرسال ✓" : "لم يُرسل"}
        </div>
      )}
      <div className="progress-row"><span>التقدم</span><strong>{item.project.progress}%</strong></div>
      <div className="progress-track" aria-label={`التقدم ${item.project.progress}%`}>
        <div className="progress-fill" style={{ width: `${item.project.progress}%` }} />
      </div>
    </article>
  );
}

function itemLabel(item: ProjectItem): string {
  const excluded = new Set(["id", "project_id", "created_at", "updated_at"]);
  const preferredKeys = ["name", "item_name", "goods_name", "title", "description"];
  for (const key of preferredKeys) {
    const value = item.data[key];
    if (typeof value === "string" && value.trim()) return value;
  }
  for (const [key, value] of Object.entries(item.data)) {
    if (!excluded.has(key) && typeof value === "string" && value.trim()) return value;
  }
  return "بند مشروع";
}

function itemMeta(item: ProjectItem): string {
  const candidates: unknown[] = [];
  for (const [key, value] of Object.entries(item.data)) {
    if (/(quantity|qty|count|amount|unit|quantity|status)/i.test(key) && typeof value !== "object") {
      candidates.push(value);
    }
  }
  return candidates.filter((value) => value !== null && value !== undefined).join(" · ");
}

function ProjectPage({
  projectId,
  onBack,
}: {
  projectId: string;
  onBack: () => void;
}) {
  const reportDate = cairoDate();
  const [detail, setDetail] = useState<ProjectDetail | null>(null);
  const [today, setToday] = useState<{ my_report?: DailyReport | null; teammate_reports: DailyReport[] } | null>(null);
  const [needs, setNeeds] = useState<NeedRequest[]>([]);
  const [expenses, setExpenses] = useState<Expense[]>([]);
  const [workDone, setWorkDone] = useState("");
  const [issues, setIssues] = useState("");
  const [progress, setProgress] = useState(0);
  const [needText, setNeedText] = useState("");
  const [expenseAmount, setExpenseAmount] = useState("");
  const [expenseDescription, setExpenseDescription] = useState("");
  const [expenseDate, setExpenseDate] = useState(reportDate);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const [detailValue, todayValue, needsValue, expensesValue] = await Promise.all([
        projectDetail(projectId),
        todayReport(projectId, reportDate),
        listNeeds(projectId),
        myExpenses(projectId),
      ]);
      setDetail(detailValue);
      setToday(todayValue);
      setNeeds(needsValue);
      setExpenses(expensesValue);
      if (todayValue.my_report) {
        setWorkDone(todayValue.my_report.work_done);
        setIssues(todayValue.my_report.issues ?? "");
        setProgress(todayValue.my_report.progress_percent ?? 0);
      }
    } catch (message) {
      setError(typeof message === "string" ? message : "تعذر تحميل صفحة المشروع");
    } finally {
      setLoading(false);
    }
  }, [projectId, reportDate]);

  useEffect(() => { void load(); }, [load]);

  async function submitReport(event: React.FormEvent) {
    event.preventDefault();
    setSaving(true);
    setError("");
    try {
      await saveReport({
        project_id: projectId,
        report_date: reportDate,
        work_done: workDone,
        issues: issues.trim() ? issues : null,
        progress_percent: progress,
      });
      setSaved(true);
      window.setTimeout(() => setSaved(false), 1800);
      await load();
    } catch (message) {
      setError(typeof message === "string" ? message : "تعذر حفظ التقرير");
    } finally {
      setSaving(false);
    }
  }

  async function submitNeed(event: React.FormEvent) {
    event.preventDefault();
    setError("");
    try {
      await createNeed({ project_id: projectId, details: needText });
      setNeedText("");
      setNeeds(await listNeeds(projectId));
    } catch (message) {
      setError(typeof message === "string" ? message : "تعذر إرسال الطلب");
    }
  }

  async function submitExpenseForm(event: React.FormEvent) {
    event.preventDefault();
    setError("");
    const amount = Number(expenseAmount);
    if (!Number.isFinite(amount) || amount <= 0) {
      setError("يرجى إدخال مبلغ صحيح");
      return;
    }
    try {
      await addExpense({
        project_id: projectId,
        amount,
        description: expenseDescription.trim() ? expenseDescription : null,
        expense_date: expenseDate,
      });
      setExpenseAmount("");
      setExpenseDescription("");
      setExpenseDate(reportDate);
      setExpenses(await myExpenses(projectId));
    } catch (message) {
      setError(typeof message === "string" ? message : "تعذر إضافة المصروف");
    }
  }

  if (loading) return <main className="app-shell"><div className="content page-content"><div className="skeleton card" /></div></main>;
  if (!detail) return <main className="app-shell"><div className="content page-content"><button className="back-button" onClick={onBack}><ArrowRight size={20} /> رجوع</button><div className="error-toast">{error}</div></div></main>;

  const project = detail.project;
  const expenseTotal = expenses.reduce((sum, expense) => {
    const amount = typeof expense.amount === "string" ? Number(expense.amount) : expense.amount;
    return sum + (Number.isFinite(amount) ? amount : 0);
  }, 0);

  return (
    <main className="app-shell page-shell">
      <header className="project-header">
        <button className="icon-button" type="button" onClick={onBack} aria-label="رجوع"><ArrowRight size={22} /></button>
        <span className={statusClass(project.status)}>{statusLabels[project.status] ?? project.status}</span>
      </header>
      <div className="content page-content">
        <section className="project-summary">
          <div><h1>{project.name}</h1>{project.location && <p className="location">{project.location}</p>}</div>
          <ProgressRing value={project.progress} />
        </section>
        {(project.expected_start || project.expected_end) && (
          <div className="date-grid">
            {project.expected_start && <div><span>البداية المتوقعة</span><strong>{project.expected_start}</strong></div>}
            {project.expected_end && <div><span>النهاية المتوقعة</span><strong>{project.expected_end}</strong></div>}
          </div>
        )}
        {project.description && <p className="description">{project.description}</p>}

        <section className="detail-card">
          <h2>فريق الموقع</h2>
          {detail.team.map((member) => (
            <div className="team-row" key={member.user_id}>
              <span>{member.profile?.full_name ?? "عضو فريق"}</span>
              {member.is_leader && <span className="leader-badge"><ShieldCheck size={14} /> مسؤول الموقع</span>}
            </div>
          ))}
        </section>

        <section className="detail-card">
          <h2>البضائع والمواد</h2>
          {detail.items.length === 0 ? <p className="muted">لا توجد عناصر مسجلة</p> : detail.items.map((item) => (
            <div className="list-row" key={item.id ?? itemLabel(item)}>
              <PackageCheck size={18} />
              <div><strong>{itemLabel(item)}</strong>{itemMeta(item) && <small>{itemMeta(item)}</small>}</div>
            </div>
          ))}
        </section>

        <section className="detail-card">
          <h2>الملفات</h2>
          {detail.files.length === 0 ? <p className="muted">لا توجد ملفات</p> : detail.files.map((file) => (
            <div className="list-row" key={file.id}><FolderKanban size={18} /><strong>{file.name}</strong></div>
          ))}
        </section>

        <section className="detail-card report-form">
          <h2>تقرير اليوم</h2>
          {saved && <div className="success-animation" role="status">✓ تم الحفظ</div>}
          <form onSubmit={submitReport}>
            <label>ما تم إنجازه *<textarea value={workDone} onChange={(event) => setWorkDone(event.target.value)} required /></label>
            <label>المعوقات<textarea value={issues} onChange={(event) => setIssues(event.target.value)} /></label>
            <label className="slider-label">نسبة الإنجاز <strong>{progress}%</strong>
              <input type="range" min="0" max="100" value={progress} onChange={(event) => setProgress(Number(event.target.value))} />
            </label>
            <button className="primary-button" type="submit" disabled={saving}>{saving ? "جاري الحفظ..." : today?.my_report ? "تحديث التقرير" : "حفظ التقرير"}</button>
          </form>
          <h3>تقارير زملائي اليوم</h3>
          {today?.teammate_reports.length === 0 && <p className="muted">لا توجد تقارير أخرى اليوم</p>}
          {today?.teammate_reports.map((report) => (
            <div className="report-row" key={report.id}>
              <strong>{report.author_name ?? "زميل"}</strong>
              <p>{report.work_done}</p>
              {report.issues && <small>المعوقات: {report.issues}</small>}
              {report.progress_percent !== null && report.progress_percent !== undefined && <span>{report.progress_percent}%</span>}
            </div>
          ))}
        </section>

        <section className="detail-card">
          <h2>طلب أدوات/مواد</h2>
          <form onSubmit={submitNeed}>
            <label>تفاصيل الطلب<textarea value={needText} onChange={(event) => setNeedText(event.target.value)} required /></label>
            <button className="secondary-button" type="submit">إرسال الطلب</button>
          </form>
          {needs.map((need) => (
            <div className="need-row" key={need.id}>
              <div><strong>{need.requester_name ?? "عضو فريق"}</strong><p>{need.details}</p></div>
              <span className={need.fulfilled_at ? "badge success" : "badge warn"}>{need.fulfilled_at ? "تم التوفير" : "مفتوح"}</span>
            </div>
          ))}
        </section>

        <section className="detail-card">
          <h2>إضافة مصروف</h2>
          <form onSubmit={submitExpenseForm}>
            <label>المبلغ<input type="number" min="0.01" step="0.01" value={expenseAmount} onChange={(event) => setExpenseAmount(event.target.value)} required /></label>
            <label>الوصف<textarea value={expenseDescription} onChange={(event) => setExpenseDescription(event.target.value)} /></label>
            <label>التاريخ<input type="date" value={expenseDate} onChange={(event) => setExpenseDate(event.target.value)} required /></label>
            <button className="secondary-button" type="submit">إضافة المصروف</button>
          </form>
          <div className="expense-total"><span>إجمالي مصروفاتي</span><strong>{expenseTotal.toFixed(2)}</strong></div>
          {expenses.map((expense) => (
            <div className="expense-row" key={expense.id}>
              <div><strong>{expense.description ?? "مصروف"}</strong><small>{expense.expense_date}</small></div>
              <strong>{typeof expense.amount === "string" ? expense.amount : expense.amount.toFixed(2)}</strong>
            </div>
          ))}
        </section>
        {error && <div className="error-toast" role="alert">{error}</div>}
      </div>
    </main>
  );
}

function App() {
  const [currentSession, setCurrentSession] = useState<Session | null>(null);
  const [checkingSession, setCheckingSession] = useState(true);
  const [tab, setTab] = useState<Tab>("today");
  const [projects, setProjects] = useState<ProjectWithAssignment[]>([]);
  const [todayStatus, setTodayStatus] = useState<Record<string, boolean>>({});
  const [custody, setCustody] = useState<ToolCustody[]>([]);
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [online, setOnline] = useState(navigator.onLine);

  const loadProjects = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const projectValues = await myProjects();
      setProjects(projectValues);
      const reportDate = cairoDate();
      const statusEntries = await Promise.all(
        projectValues.map(async (item) => {
          try {
            const report = await todayReport(item.project.id, reportDate);
            return [item.project.id, Boolean(report.my_report)] as const;
          } catch {
            return [item.project.id, false] as const;
          }
        }),
      );
      setTodayStatus(Object.fromEntries(statusEntries));
    } catch (message) {
      if (message === "SessionExpired") {
        setCurrentSession(null);
        return;
      }
      setError(typeof message === "string" ? message : "تعذر تحميل المشاريع");
    } finally {
      setLoading(false);
    }
  }, []);

  const loadCustody = useCallback(async () => {
    try {
      setCustody(await myCustody());
    } catch (message) {
      setError(typeof message === "string" ? message : "تعذر تحميل العهدة");
    }
  }, []);

  useEffect(() => {
    session()
      .then((value) => {
        setCurrentSession(value);
        if (value) void loadProjects();
      })
      .catch(() => setCurrentSession(null))
      .finally(() => setCheckingSession(false));
  }, [loadProjects]);

  useEffect(() => {
    const update = () => setOnline(navigator.onLine);
    window.addEventListener("online", update);
    window.addEventListener("offline", update);
    return () => {
      window.removeEventListener("online", update);
      window.removeEventListener("offline", update);
    };
  }, []);

  useEffect(() => {
    if (tab === "custody" && currentSession) void loadCustody();
  }, [tab, currentSession, loadCustody]);

  async function signOut() {
    await logout();
    setCurrentSession(null);
  }

  if (checkingSession) {
    return (
      <main className="app-shell">
        <div className="skeleton wide" />
        <div className="skeleton card" />
        <div className="skeleton card" />
      </main>
    );
  }

  if (!currentSession) return <LoginScreen onLogin={setCurrentSession} />;

  if (selectedProjectId) {
    return (
      <>
        <ProjectPage projectId={selectedProjectId} onBack={() => {
          setSelectedProjectId(null);
          void loadProjects();
        }} />
        <nav className="tab-bar" aria-label="التنقل الرئيسي">
          <button className={tab === "today" ? "active" : ""} onClick={() => { setSelectedProjectId(null); setTab("today"); }}>
            <CalendarDays size={22} /><span>اليوم</span>
          </button>
          <button className={tab === "projects" ? "active" : ""} onClick={() => { setSelectedProjectId(null); setTab("projects"); }}>
            <FolderKanban size={22} /><span>مشاريعي</span>
          </button>
          <button className={tab === "custody" ? "active" : ""} onClick={() => { setSelectedProjectId(null); setTab("custody"); }}>
            <Wrench size={22} /><span>العهدة</span>
          </button>
          <button className={tab === "account" ? "active" : ""} onClick={() => { setSelectedProjectId(null); setTab("account"); }}>
            <CircleUserRound size={22} /><span>حسابي</span>
          </button>
        </nav>
      </>
    );
  }

  return (
    <main className="app-shell">
      {!online && <div className="offline-banner">لا يوجد اتصال بالإنترنت</div>}
      <header className="app-header">
        <div>
          <p>اليوم</p>
          <h1>مرحبًا، {currentSession.profile.full_name}</h1>
        </div>
        <button className="icon-button" type="button" onClick={() => { if (tab === "custody") void loadCustody(); else void loadProjects(); }} aria-label="تحديث">
          <RefreshCw size={22} className={loading ? "spin" : ""} />
        </button>
      </header>

      <div className="content">
        {tab === "today" && (
          <section>
            <h2>تركيز اليوم</h2>
            {loading ? (
              <><div className="skeleton card" /><div className="skeleton card" /></>
            ) : projects.length === 0 ? (
              <div className="empty-state">
                <FolderKanban size={48} />
                <h3>لا توجد مشاريع مكلفة لك</h3>
                <p>عندما يُضاف مشروع إلى تكليفك، سيظهر هنا.</p>
              </div>
            ) : projects.map((item) => (
              <div key={item.project.id}>
                <ProjectCard item={item} sent={todayStatus[item.project.id]} onOpen={() => setSelectedProjectId(item.project.id)} />
                {!todayStatus[item.project.id] && (
                  <button className="report-cta" type="button" onClick={() => setSelectedProjectId(item.project.id)}>
                    اكتب تقرير اليوم
                  </button>
                )}
              </div>
            ))}
          </section>
        )}
        {tab === "projects" && (
          <section>
            <div className="section-heading"><h2>مشاريعي</h2><span>{projects.length}</span></div>
            {loading ? (
              <><div className="skeleton card" /><div className="skeleton card" /></>
            ) : projects.map((item) => (
              <ProjectCard key={item.project.id} item={item} onOpen={() => setSelectedProjectId(item.project.id)} />
            ))}
          </section>
        )}
        {tab === "custody" && (
          <section>
            <h2>العهدة المفتوحة</h2>
            {custody.length === 0 ? (
              <div className="empty-state"><Wrench size={48} /><h3>لا توجد عهدة مفتوحة</h3></div>
            ) : custody.map((item) => (
              <article className="detail-card custody-row" key={item.id}>
                <Wrench size={24} />
                <div>
                  <strong>{item.tool.name}</strong>
                  {item.tool.serial_no && <p>الرقم التسلسلي: {item.tool.serial_no}</p>}
                  {item.project && <small>{item.project.name}</small>}
                </div>
              </article>
            ))}
          </section>
        )}
        {tab === "account" && (
          <section className="account-card">
            <CircleUserRound size={64} />
            <h2>{currentSession.profile.full_name}</h2>
            <p>عضو فريق الموقع</p>
            <button className="secondary-button" type="button" onClick={signOut}>
              <LogOut size={20} /> تسجيل الخروج
            </button>
          </section>
        )}
        {error && <div className="error-toast" role="alert">{error}</div>}
      </div>

      <nav className="tab-bar" aria-label="التنقل الرئيسي">
        <button className={tab === "today" ? "active" : ""} onClick={() => setTab("today")}>
          <CalendarDays size={22} /><span>اليوم</span>
        </button>
        <button className={tab === "projects" ? "active" : ""} onClick={() => setTab("projects")}>
          <FolderKanban size={22} /><span>مشاريعي</span>
        </button>
        <button className={tab === "custody" ? "active" : ""} onClick={() => setTab("custody")}>
          <Wrench size={22} /><span>العهدة</span>
        </button>
        <button className={tab === "account" ? "active" : ""} onClick={() => setTab("account")}>
          <CircleUserRound size={22} /><span>حسابي</span>
        </button>
      </nav>
    </main>
  );
}

export default App;
