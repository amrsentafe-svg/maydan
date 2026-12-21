import { useCallback, useEffect, useState } from "react";
import { CalendarDays, CircleUserRound, FolderKanban, LogOut, RefreshCw, ShieldCheck } from "lucide-react";
import { brand, brandLogo } from "./brand";
import { login, logout, myProjects, session } from "./api";
import type { ProjectWithAssignment, Session } from "./types";

type Tab = "today" | "projects" | "account";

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

function LoginScreen({ onLogin }: { onLogin: (session: Session) => void }) {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  async function submit(event: React.FormEvent) {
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
        <form onSubmit={submit}>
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

function ProjectCard({ item }: { item: ProjectWithAssignment }) {
  return (
    <article className="project-card">
      <div className="project-card-head">
        <div>
          {item.is_leader && <span className="leader-badge"><ShieldCheck size={14} /> قائد الفريق</span>}
          <h3>{item.project.name}</h3>
        </div>
        <span className={statusClass(item.project.status)}>{statusLabels[item.project.status] ?? item.project.status}</span>
      </div>
      {item.project.location && <p className="location">{item.project.location}</p>}
      <div className="progress-row">
        <span>التقدم</span>
        <strong>{item.project.progress}%</strong>
      </div>
      <div className="progress-track" aria-label={`التقدم ${item.project.progress}%`}>
        <div className="progress-fill" style={{ width: `${item.project.progress}%` }} />
      </div>
    </article>
  );
}

function App() {
  const [currentSession, setCurrentSession] = useState<Session | null>(null);
  const [checkingSession, setCheckingSession] = useState(true);
  const [tab, setTab] = useState<Tab>("today");
  const [projects, setProjects] = useState<ProjectWithAssignment[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [online, setOnline] = useState(navigator.onLine);

  const loadProjects = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      setProjects(await myProjects());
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

  return (
    <main className="app-shell">
      {!online && <div className="offline-banner">لا يوجد اتصال بالإنترنت</div>}
      <header className="app-header">
        <div>
          <p>اليوم</p>
          <h1>مرحبًا، {currentSession.profile.full_name}</h1>
        </div>
        <button className="icon-button" type="button" onClick={loadProjects} aria-label="تحديث">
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
              <ProjectCard key={item.project.id} item={item} />
            ))}
          </section>
        )}
        {tab === "projects" && (
          <section>
            <div className="section-heading"><h2>مشاريعي</h2><span>{projects.length}</span></div>
            {loading ? (
              <><div className="skeleton card" /><div className="skeleton card" /></>
            ) : projects.map((item) => <ProjectCard key={item.project.id} item={item} />)}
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
        <button className={tab === "account" ? "active" : ""} onClick={() => setTab("account")}>
          <CircleUserRound size={22} /><span>حسابي</span>
        </button>
      </nav>
    </main>
  );
}

export default App;
