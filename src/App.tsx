import { useEffect, useRef, useState } from "preact/hooks";
import { api, isTauriRuntime } from "./api/client";
import { getDict } from "./i18n";
import type {
  ActiveFocusSession,
  AppSettings,
  DashboardSummary,
  Language,
  LearningItemDetail,
  NavPage,
  ReaderJumpTarget,
  SourceRecord,
  Theme,
  UpcomingScheduleAlert,
} from "./types";
import {
  BookIcon,
  BrandShieldIcon,
  CalendarClockIcon,
  CodeIcon,
  GlobeIcon,
  LibraryIcon,
  ListIcon,
  LockIcon,
  MasteryIcon,
  MoonIcon,
  PlusIcon,
  QueueIcon,
  SettingsIcon,
  SunIcon,
} from "./components/Icons";
import { TodayReview } from "./pages/TodayReview";
import { Library } from "./pages/Library";
import { Reader } from "./pages/Reader";
import { CodingSandbox } from "./pages/CodingSandbox";
import { MasteryMap } from "./pages/MasteryMap";
import { ScheduleFocus } from "./pages/ScheduleFocus";
import { AddCard } from "./pages/AddCard";
import { ItemsTriage } from "./pages/ItemsTriage";
import { SettingsSources } from "./pages/SettingsSources";

interface ToastState {
  kind: "success" | "error" | "warn";
  msg: string;
}

const DEFAULT_SETTINGS: AppSettings = {
  library_dir: "D:\\HardcorezLearnData",
  language: "en",
  theme: "light",
  daily_new_limit: 20,
  daily_review_limit: 100,
  leech_threshold: 5,
  desired_retention: 0.9,
  ai_enabled: false,
  ai_ollama_url: "http://127.0.0.1:11434",
  ai_model: "llama3.2:3b",
};

function applyThemeAndLang(theme: Theme, lang: Language) {
  document.documentElement.setAttribute("data-theme", theme);
  document.documentElement.setAttribute("lang", lang);
  try {
    localStorage.setItem("hcl_theme", theme);
    localStorage.setItem("hcl_lang", lang);
  } catch {
    // ignore storage errors
  }
}

function formatClock(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rem = s % 60;
  if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
  return `${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
}

export function App() {
  const [page, setPage] = useState<NavPage>("today");
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [sources, setSources] = useState<SourceRecord[]>([]);
  const [focusItemId, setFocusItemId] = useState<number | null>(null);
  const [readerTarget, setReaderTarget] = useState<ReaderJumpTarget | null>(null);
  const [readerFromReview, setReaderFromReview] = useState(false);
  const [libraryTab, setLibraryTab] = useState<"library" | "download" | "import">("library");
  const [codingTaskId, setCodingTaskId] = useState<number | null>(null);
  const [toast, setToast] = useState<ToastState | null>(null);
  const [activeFocus, setActiveFocus] = useState<ActiveFocusSession | null>(null);
  const [upcomingAlert, setUpcomingAlert] = useState<UpcomingScheduleAlert | null>(null);
  const [emergencyOpen, setEmergencyOpen] = useState(false);
  const [emergencyWait, setEmergencyWait] = useState(15);
  const [emergencyReason, setEmergencyReason] = useState("");
  const [emergencyBusy, setEmergencyBusy] = useState(false);
  const pageRef = useRef<NavPage>(page);
  pageRef.current = page;

  const dict = getDict(settings.language);

  function notify(kind: ToastState["kind"], msg: string) {
    setToast({ kind, msg });
  }

  function routeForActiveFocus(sess: ActiveFocusSession, currentPage: NavPage) {
    if (sess.target_kind === "asset" && sess.target_id) {
      setReaderTarget({ assetId: sess.target_id, locatorJson: undefined });
      setReaderFromReview(false);
      setPage("reader");
    } else if (sess.target_kind === "collection" && sess.initial_asset_id) {
      setReaderTarget((prev) =>
        prev?.assetId && currentPage === "reader"
          ? prev
          : { assetId: sess.initial_asset_id!, locatorJson: undefined },
      );
      setReaderFromReview(false);
      setPage("reader");
    } else if (sess.target_kind === "review") {
      setPage("today");
    } else if (sess.target_kind === "coding") {
      if (sess.target_id) setCodingTaskId(sess.target_id);
      setPage("coding");
    } else if (
      currentPage === "schedule" ||
      currentPage === "settings" ||
      currentPage === "items" ||
      currentPage === "add"
    ) {
      setPage("today");
    }
  }

  useEffect(() => {
    if (!toast) return;
    const t = window.setTimeout(() => setToast(null), 4200);
    return () => window.clearTimeout(t);
  }, [toast]);

  async function refreshAll() {
    const [sum, srcs] = await Promise.all([
      api.getDashboardSummary(),
      api.listSources(),
    ]);
    setSummary(sum);
    setSources(srcs);
  }

  useEffect(() => {
    void (async () => {
      try {
        const s = await api.getSettings();
        setSettings(s);
        applyThemeAndLang(s.theme, s.language);
        await refreshAll();
      } catch (e) {
        notify("error", String(e));
      }
    })();
  }, []);

  useEffect(() => {
    let cancelled = false;
    const poll = () => {
      void api
        .tickFocusScheduler()
        .then((res) => {
          if (cancelled) return;
          if (res.auto_unlocked) {
            setActiveFocus(null);
            setEmergencyOpen(false);
            notify("success", dict.focus.unlockedToast);
            void refreshAll();
            return;
          }
          setUpcomingAlert(res.upcoming_alert);
          setActiveFocus((prev) => {
            if (res.active_session && (!prev || prev.id !== res.active_session.id || res.auto_started)) {
              routeForActiveFocus(res.active_session, pageRef.current);
            }
            return res.active_session;
          });
        })
        .catch(() => {});
    };
    poll();
    const timer = window.setInterval(poll, 2000);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [dict.focus.unlockedToast]);

  useEffect(() => {
    if (!emergencyOpen || emergencyWait <= 0) return;
    const t = window.setInterval(() => {
      setEmergencyWait((w) => Math.max(0, w - 1));
    }, 1000);
    return () => window.clearInterval(t);
  }, [emergencyOpen, emergencyWait > 0]);

  function handleFocusSessionStarted(sess: ActiveFocusSession) {
    setActiveFocus(sess);
    setUpcomingAlert(null);
    setEmergencyOpen(false);
    setEmergencyReason("");
    routeForActiveFocus(sess, page);
  }

  function handleOpenEmergency() {
    setEmergencyOpen(true);
    setEmergencyWait(15);
    setEmergencyReason("");
  }

  async function handleConfirmEmergencyUnlock() {
    if (emergencyBusy || emergencyWait > 0 || emergencyReason.trim().length < 15) return;
    setEmergencyBusy(true);
    try {
      await api.emergencyUnlockFocusSession(emergencyReason.trim());
      setActiveFocus(null);
      setEmergencyOpen(false);
      setEmergencyReason("");
      notify("warn", dict.focus.emergencyBrokenToast);
      void refreshAll();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setEmergencyBusy(false);
    }
  }

  async function saveSettings(next: AppSettings) {
    const saved = await api.updateSettings(next);
    setSettings(saved);
    applyThemeAndLang(saved.theme, saved.language);
    await refreshAll();
  }

  function handleQuickTheme() {
    const nextTheme: Theme = settings.theme === "light" ? "dark" : "light";
    void saveSettings({ ...settings, theme: nextTheme });
  }

  function handleQuickLang() {
    const nextLang: Language = settings.language === "en" ? "id" : "en";
    void saveSettings({ ...settings, language: nextLang });
  }

  function handleEditItemFromReview(item: LearningItemDetail) {
    setFocusItemId(item.id);
    setPage("items");
  }

  function handleOpenSource(
    assetId: number,
    locatorJson?: string,
    fromReview = false,
  ) {
    setReaderTarget({ assetId, locatorJson });
    setReaderFromReview(fromReview);
    setPage("reader");
  }

  const attentionCount =
    (summary?.leech_count ?? 0) +
    (summary?.flagged_count ?? 0) +
    (summary?.draft_count ?? 0);

  return (
    <div class={`app-shell ${activeFocus ? "focus-locked" : ""}`}>
      {!activeFocus && (
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-mark">
            <BrandShieldIcon size={19} />
          </div>
          <div class="brand-text">
            <span class="brand-name">{dict.app.name}</span>
            <span class="brand-subtitle">{dict.app.subtitle}</span>
          </div>
        </div>

        <nav class="nav-list" aria-label="Main navigation">
          <div class="nav-group-label">{dict.nav.groupStudy}</div>
          <button
            type="button"
            class={`nav-item ${page === "today" ? "active" : ""}`}
            onClick={() => setPage("today")}
          >
            <QueueIcon size={16} />
            <span class="nav-item-label">{dict.nav.today}</span>
            {summary && (
              <span class="nav-count">{summary.due_total}</span>
            )}
          </button>

          <button
            type="button"
            class={`nav-item ${page === "library" ? "active" : ""}`}
            onClick={() => {
              setLibraryTab("library");
              setPage("library");
            }}
          >
            <LibraryIcon size={16} />
            <span class="nav-item-label">{dict.nav.library}</span>
            {summary && summary.asset_count > 0 && (
              <span class="nav-count">{summary.asset_count}</span>
            )}
          </button>

          {readerTarget && (
            <button
              type="button"
              class={`nav-item ${page === "reader" ? "active" : ""}`}
              onClick={() => setPage("reader")}
            >
              <BookIcon size={16} />
              <span class="nav-item-label">{dict.nav.reader}</span>
            </button>
          )}

          <div class="nav-group-label">{dict.nav.groupPractice}</div>
          <button
            type="button"
            class={`nav-item ${page === "coding" ? "active" : ""}`}
            onClick={() => setPage("coding")}
          >
            <CodeIcon size={16} />
            <span class="nav-item-label">{dict.nav.coding}</span>
          </button>

          <button
            type="button"
            class={`nav-item ${page === "mastery" ? "active" : ""}`}
            onClick={() => setPage("mastery")}
          >
            <MasteryIcon size={16} />
            <span class="nav-item-label">{dict.nav.mastery}</span>
          </button>

          <button
            type="button"
            class={`nav-item ${page === "schedule" ? "active" : ""}`}
            onClick={() => setPage("schedule")}
          >
            <CalendarClockIcon size={16} />
            <span class="nav-item-label">{dict.nav.schedule}</span>
          </button>

          <div class="nav-group-label">{dict.nav.groupManage}</div>
          <button
            type="button"
            class={`nav-item ${page === "add" ? "active" : ""}`}
            onClick={() => setPage("add")}
          >
            <PlusIcon size={16} />
            <span class="nav-item-label">{dict.nav.add}</span>
          </button>

          <button
            type="button"
            class={`nav-item ${page === "items" ? "active" : ""}`}
            onClick={() => setPage("items")}
          >
            <ListIcon size={16} />
            <span class="nav-item-label">{dict.nav.items}</span>
            {attentionCount > 0 && (
              <span class="nav-count">{attentionCount}</span>
            )}
          </button>

          <button
            type="button"
            class={`nav-item ${page === "settings" ? "active" : ""}`}
            onClick={() => setPage("settings")}
          >
            <SettingsIcon size={16} />
            <span class="nav-item-label">{dict.nav.settings}</span>
          </button>
        </nav>

        <div class="sidebar-footer">
          <div class="sidebar-controls">
            <button
              type="button"
              class="control-chip"
              onClick={handleQuickLang}
              aria-label={dict.nav.languageLabel}
            >
              <GlobeIcon size={13} />
              <span>{settings.language.toUpperCase()}</span>
            </button>
            <button
              type="button"
              class="control-chip"
              onClick={handleQuickTheme}
              aria-label="Toggle theme"
            >
              {settings.theme === "light" ? (
                <>
                  <MoonIcon size={13} />
                  <span>{dict.nav.switchThemeDark}</span>
                </>
              ) : (
                <>
                  <SunIcon size={13} />
                  <span>{dict.nav.switchThemeLight}</span>
                </>
              )}
            </button>
          </div>
          <div class="storage-meta">
            <span class="storage-label">{dict.nav.offlineLabel}</span>
            <span class="storage-path">{settings.library_dir}</span>
          </div>
        </div>
      </aside>
      )}

      <main class="main-area">
        {!isTauriRuntime && (
          <div class="preview-banner">{dict.app.browserPreviewNotice}</div>
        )}

        {!activeFocus && upcomingAlert && (
          <div class="prelock-banner" role="alert">
            <div class="row-wrap" style={{ gap: "8px" }}>
              <CalendarClockIcon size={15} />
              <span>
                <strong>{dict.focus.prelockPrefix}</strong> {upcomingAlert.title} ({upcomingAlert.start_time}–{upcomingAlert.end_time}) ·{" "}
                <span class="tabular">{dict.focus.prelockStartsIn} {upcomingAlert.starts_in_secs}s</span>. {dict.focus.prelockSuffix}
              </span>
            </div>
            <button
              type="button"
              class="btn btn-primary btn-sm"
              onClick={() => {
                void api
                  .startScheduleFocusSession(upcomingAlert.schedule_id)
                  .then(handleFocusSessionStarted)
                  .catch((e) => notify("error", String(e)));
              }}
            >
              <LockIcon size={12} />
              {dict.focus.startNowBtn}
            </button>
          </div>
        )}

        {activeFocus && (
          <div class="stack-sm" style={{ marginBottom: "16px" }}>
            <div class="focus-lock-bar" role="status">
              <div class="row-wrap" style={{ gap: "8px" }}>
                <span class="badge badge-tier1">
                  <LockIcon size={12} />
                  {dict.focus.activeLockLabel}
                </span>
                <strong style={{ fontSize: "14px" }}>{activeFocus.title}</strong>
                <span class="field-help">{activeFocus.target_label}</span>
              </div>

              <div class="focus-metrics tabular">
                {activeFocus.unlock_mode !== "goal" && (
                  <span>
                    {dict.focus.timeLeftLabel}: <strong>{formatClock(activeFocus.progress.remaining_secs)}</strong>
                  </span>
                )}
                {activeFocus.unlock_mode !== "time" && (
                  <span>
                    {dict.focus.activeTimeLabel}: <strong>{formatClock(activeFocus.progress.active_secs)} / {formatClock(activeFocus.progress.min_active_secs)}</strong>
                  </span>
                )}
                {activeFocus.target_kind !== "any_study" && activeFocus.unlock_mode !== "time" && (
                  <span>
                    {dict.focus.targetLabel}: <strong>{activeFocus.progress.current_units}/{activeFocus.progress.required_units}</strong>
                  </span>
                )}
                {activeFocus.escape_attempts > 0 && (
                  <span class="badge badge-warn">
                    {dict.focus.escapesLabel}: {activeFocus.escape_attempts}
                  </span>
                )}
              </div>

              <div class="row-wrap" style={{ gap: "6px" }}>
                {activeFocus.target_kind === "any_study" && (
                  <select
                    class="select"
                    style={{ width: "auto", minHeight: "32px", padding: "4px 32px 4px 10px", fontSize: "12.5px" }}
                    aria-label={dict.focus.switchViewLabel}
                    value={page}
                    onChange={(e) => setPage((e.target as HTMLSelectElement).value as NavPage)}
                  >
                    <option value="today">{dict.nav.today}</option>
                    <option value="library">{dict.nav.library}</option>
                    {readerTarget && <option value="reader">{dict.nav.reader}</option>}
                    <option value="coding">{dict.nav.coding}</option>
                  </select>
                )}
                <button
                  type="button"
                  class="btn btn-sm"
                  onClick={() => (emergencyOpen ? setEmergencyOpen(false) : handleOpenEmergency())}
                >
                  {dict.focus.emergencyBtn}
                </button>
              </div>
            </div>

            {emergencyOpen && (
              <div class="emergency-panel stack-sm">
                <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                  <strong style={{ fontSize: "13.5px", color: "var(--danger)" }}>
                    {dict.focus.emergencyTitle}
                  </strong>
                  {emergencyWait > 0 && (
                    <span class="badge badge-danger tabular">
                      {dict.focus.emergencyWaitPrefix} {emergencyWait}s
                    </span>
                  )}
                </div>
                <p class="field-help" style={{ margin: 0 }}>{dict.focus.emergencyDesc}</p>
                <textarea
                  class="textarea"
                  placeholder={dict.focus.emergencyReasonPlaceholder}
                  value={emergencyReason}
                  onInput={(e) => setEmergencyReason((e.target as HTMLTextAreaElement).value)}
                />
                <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                  <span class="field-help tabular">
                    {emergencyReason.trim().length}/15
                  </span>
                  <div class="row-wrap" style={{ gap: "8px" }}>
                    <button
                      type="button"
                      class="btn btn-sm"
                      onClick={() => setEmergencyOpen(false)}
                    >
                      {dict.common.cancel}
                    </button>
                    <button
                      type="button"
                      class="btn btn-danger btn-sm"
                      disabled={
                        emergencyBusy ||
                        emergencyWait > 0 ||
                        emergencyReason.trim().length < 15
                      }
                      onClick={() => void handleConfirmEmergencyUnlock()}
                    >
                      {dict.focus.emergencyConfirmBtn}
                    </button>
                  </div>
                </div>
              </div>
            )}
          </div>
        )}

        {toast && (
          <div class={`toast ${toast.kind}`} role="status">
            <span>{toast.msg}</span>
            <button
              type="button"
              class="btn btn-sm btn-ghost"
              onClick={() => setToast(null)}
            >
              {dict.common.close}
            </button>
          </div>
        )}

        {page === "today" && (
          <TodayReview
            dict={dict}
            summary={summary}
            sources={sources}
            focusLocked={Boolean(activeFocus)}
            onRefresh={refreshAll}
            onGoAdd={() => setPage("add")}
            onEditItem={handleEditItemFromReview}
            onOpenSource={(assetId, locatorJson) =>
              handleOpenSource(assetId, locatorJson, true)
            }
            notify={notify}
          />
        )}

        {page === "library" && (
          <Library
            dict={dict}
            lang={settings.language}
            sources={sources}
            initialTab={libraryTab}
            onOpenAsset={(assetId, locatorJson) =>
              handleOpenSource(assetId, locatorJson, false)
            }
            onRefresh={refreshAll}
            notify={notify}
          />
        )}

        {page === "reader" && readerTarget && (
          <Reader
            dict={dict}
            lang={settings.language}
            aiEnabled={settings.ai_enabled}
            target={readerTarget}
            cameFromReview={readerFromReview}
            focusLock={
              activeFocus &&
              (activeFocus.target_kind === "asset" ||
                activeFocus.target_kind === "collection")
                ? {
                    singleAssetOnly: activeFocus.target_kind === "asset",
                    sessionStartedAt: activeFocus.started_at,
                    minActiveMet: activeFocus.progress.min_active_met,
                    remainingMinActiveSecs: Math.max(
                      0,
                      activeFocus.progress.min_active_secs - activeFocus.progress.active_secs,
                    ),
                  }
                : undefined
            }
            onBack={() => setPage(readerFromReview ? "today" : "library")}
            onSelectAsset={(assetId) =>
              setReaderTarget({ assetId, locatorJson: undefined })
            }
            onCardCreated={refreshAll}
            notify={notify}
          />
        )}

        {page === "coding" && (
          <CodingSandbox
            dict={dict}
            theme={settings.theme}
            initialTaskId={codingTaskId}
            lockedTaskId={
              activeFocus?.target_kind === "coding" ? activeFocus.target_id : null
            }
            onClearInitialTask={() => setCodingTaskId(null)}
            notify={notify}
          />
        )}

        {page === "schedule" && (
          <ScheduleFocus
            dict={dict}
            onSessionStarted={handleFocusSessionStarted}
            notify={notify}
          />
        )}

        {page === "mastery" && (
          <MasteryMap
            dict={dict}
            lang={settings.language}
            onGoReview={() => setPage("today")}
            onGoCoding={() => setPage("coding")}
            onOpenAsset={(assetId, locatorJson) =>
              handleOpenSource(assetId, locatorJson, false)
            }
            onOpenCodingTask={(taskId) => {
              setCodingTaskId(taskId);
              setPage("coding");
            }}
            onOpenCatalog={() => {
              setLibraryTab("download");
              setPage("library");
            }}
            notify={notify}
          />
        )}

        {page === "add" && (
          <AddCard
            dict={dict}
            sources={sources}
            onCreated={async () => {
              await refreshAll();
            }}
            notify={notify}
          />
        )}

        {page === "items" && (
          <ItemsTriage
            dict={dict}
            focusItemId={focusItemId}
            onClearFocus={() => setFocusItemId(null)}
            onOpenSource={(assetId, locatorJson) =>
              handleOpenSource(assetId, locatorJson, false)
            }
            onChanged={refreshAll}
            notify={notify}
          />
        )}

        {page === "settings" && (
          <SettingsSources
            dict={dict}
            settings={settings}
            sources={sources}
            onSaveSettings={saveSettings}
            onRefreshSources={refreshAll}
            notify={notify}
          />
        )}
      </main>
    </div>
  );
}
