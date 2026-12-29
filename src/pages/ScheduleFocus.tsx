import { useEffect, useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import type {
  ActiveFocusSession,
  AssetDetail,
  CodingTaskRecord,
  CollectionRecord,
  FocusSessionHistoryRecord,
  FocusTargetKind,
  FocusUnlockMode,
  ScheduleRecurrence,
  StudyScheduleRecord,
} from "../types";
import { CalendarClockIcon, LockIcon } from "../components/Icons";

interface ScheduleFocusProps {
  dict: TranslationDict;
  onSessionStarted: (session: ActiveFocusSession) => void;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

const DAY_BITS = [1, 2, 4, 8, 16, 32, 64];

function formatDuration(secs: number): string {
  const s = Math.max(0, Math.floor(secs));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rem = s % 60;
  if (h > 0) return `${h}h ${String(m).padStart(2, "0")}m`;
  if (m > 0) return `${m}m ${String(rem).padStart(2, "0")}s`;
  return `${rem}s`;
}

function todayIso(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

function formatDaysMask(dict: TranslationDict, mask: number): string {
  const names = dict.focus.daysShort;
  return DAY_BITS.filter((bit) => (mask & bit) !== 0)
    .map((bit) => names[DAY_BITS.indexOf(bit)])
    .join(", ");
}

function unlockLabel(dict: TranslationDict, mode: FocusUnlockMode): string {
  if (mode === "both") return dict.focus.unlockBoth;
  if (mode === "goal") return dict.focus.unlockGoal;
  return dict.focus.unlockTime;
}

function targetKindLabel(dict: TranslationDict, kind: FocusTargetKind): string {
  switch (kind) {
    case "asset":
      return dict.focus.kindAsset;
    case "collection":
      return dict.focus.kindCollection;
    case "review":
      return dict.focus.kindReview;
    case "coding":
      return dict.focus.kindCoding;
    default:
      return dict.focus.kindAnyStudy;
  }
}

export function ScheduleFocus({ dict, onSessionStarted, notify }: ScheduleFocusProps) {
  const [schedules, setSchedules] = useState<StudyScheduleRecord[]>([]);
  const [history, setHistory] = useState<FocusSessionHistoryRecord[]>([]);
  const [assets, setAssets] = useState<AssetDetail[]>([]);
  const [collections, setCollections] = useState<CollectionRecord[]>([]);
  const [codingTasks, setCodingTasks] = useState<CodingTaskRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [confirmDeleteId, setConfirmDeleteId] = useState<number | null>(null);

  // Quick lock state
  const [qTitle, setQTitle] = useState("Focused Study Block");
  const [qKind, setQKind] = useState<FocusTargetKind>("review");
  const [qTargetId, setQTargetId] = useState<number | null>(null);
  const [qCount, setQCount] = useState(10);
  const [qUnlock, setQUnlock] = useState<FocusUnlockMode>("both");
  const [qDuration, setQDuration] = useState(30);
  const [qMinActive, setQMinActive] = useState(10);
  const [starting, setStarting] = useState(false);

  // Schedule form state
  const [formOpen, setFormOpen] = useState(false);
  const [sTitle, setSTitle] = useState("");
  const [sRecurrence, setSRecurrence] = useState<ScheduleRecurrence>("weekly");
  const [sDaysMask, setSDaysMask] = useState(31); // Mon-Fri
  const [sDate, setSDate] = useState(todayIso());
  const [sStart, setSStart] = useState("07:00");
  const [sEnd, setSEnd] = useState("08:00");
  const [sKind, setSKind] = useState<FocusTargetKind>("asset");
  const [sTargetId, setSTargetId] = useState<number | null>(null);
  const [sCount, setSCount] = useState(1);
  const [sUnlock, setSUnlock] = useState<FocusUnlockMode>("both");
  const [sMinActive, setSMinActive] = useState(15);
  const [saving, setSaving] = useState(false);

  async function loadAll() {
    setLoading(true);
    try {
      const [scheds, hist, asts, cols, tasks] = await Promise.all([
        api.listStudySchedules(),
        api.listFocusHistory(25),
        api.listAssetsDetailed(),
        api.listCollections(),
        api.listCodingTasks(),
      ]);
      setSchedules(scheds);
      setHistory(hist);
      setAssets(asts);
      setCollections(cols);
      setCodingTasks(tasks);
      if (asts.length > 0 && sTargetId === null) setSTargetId(asts[0].id);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadAll();
  }, []);

  function defaultTargetIdFor(kind: FocusTargetKind): number | null {
    if (kind === "asset") return assets[0]?.id ?? null;
    if (kind === "collection") return collections[0]?.id ?? null;
    return null;
  }

  async function handleQuickStart(e: Event) {
    e.preventDefault();
    if (starting) return;
    setStarting(true);
    try {
      const sess = await api.startAdhocFocusSession({
        title: qTitle.trim() || "Focused Study Block",
        target_kind: qKind,
        target_id:
          qKind === "asset" || qKind === "collection" || qKind === "coding"
            ? qTargetId
            : null,
        target_count: qKind === "asset" ? 1 : Math.max(1, qCount),
        unlock_mode: qUnlock,
        duration_minutes: Math.max(1, qDuration),
        min_active_minutes: qUnlock === "time" ? 0 : Math.max(1, qMinActive),
      });
      onSessionStarted(sess);
    } catch (err) {
      notify("error", String(err));
    } finally {
      setStarting(false);
    }
  }

  async function handleSaveSchedule(e: Event) {
    e.preventDefault();
    if (saving) return;
    setSaving(true);
    try {
      await api.createStudySchedule({
        title: sTitle.trim(),
        recurrence: sRecurrence,
        days_mask: sRecurrence === "weekly" ? sDaysMask : 0,
        one_time_date: sRecurrence === "once" ? sDate : null,
        start_time: sStart,
        end_time: sEnd,
        target_kind: sKind,
        target_id:
          sKind === "asset" || sKind === "collection" || sKind === "coding"
            ? sTargetId
            : null,
        target_count: sKind === "asset" ? 1 : Math.max(1, sCount),
        unlock_mode: sUnlock,
        min_active_minutes: sUnlock === "time" ? 0 : Math.max(1, sMinActive),
      });
      setSTitle("");
      setFormOpen(false);
      notify("success", dict.focus.scheduleCreated);
      await loadAll();
    } catch (err) {
      notify("error", String(err));
    } finally {
      setSaving(false);
    }
  }

  function renderTargetPicker(
    kind: FocusTargetKind,
    targetId: number | null,
    setTargetId: (id: number | null) => void,
    count: number,
    setCount: (n: number) => void,
  ) {
    return (
      <>
        {kind === "asset" && (
          <label class="field">
            <span class="field-label">{dict.focus.targetItemLabel}</span>
            <select
              class="select"
              value={targetId ?? ""}
              onChange={(e) => {
                const v = (e.target as HTMLSelectElement).value;
                setTargetId(v ? Number(v) : null);
              }}
            >
              {assets.length === 0 && <option value="">—</option>}
              {assets.map((a) => (
                <option key={a.id} value={a.id}>
                  {a.title} — {a.collection_title}
                </option>
              ))}
            </select>
          </label>
        )}

        {kind === "collection" && (
          <div class="form-grid-2">
            <label class="field">
              <span class="field-label">{dict.focus.targetItemLabel}</span>
              <select
                class="select"
                value={targetId ?? ""}
                onChange={(e) => {
                  const v = (e.target as HTMLSelectElement).value;
                  setTargetId(v ? Number(v) : null);
                }}
              >
                {collections.length === 0 && <option value="">—</option>}
                {collections.map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.title} ({c.asset_count})
                  </option>
                ))}
              </select>
            </label>
            <label class="field">
              <span class="field-label">{dict.focus.targetCountLabel}</span>
              <input
                type="number"
                class="input tabular"
                min={1}
                max={200}
                value={count}
                onInput={(e) =>
                  setCount(Math.max(1, Number((e.target as HTMLInputElement).value) || 1))
                }
              />
            </label>
          </div>
        )}

        {kind === "review" && (
          <label class="field">
            <span class="field-label">{dict.focus.targetCountLabel}</span>
            <input
              type="number"
              class="input tabular"
              min={1}
              max={500}
              value={count}
              onInput={(e) =>
                setCount(Math.max(1, Number((e.target as HTMLInputElement).value) || 1))
              }
            />
          </label>
        )}

        {kind === "coding" && (
          <div class="form-grid-2">
            <label class="field">
              <span class="field-label">{dict.focus.targetItemLabel}</span>
              <select
                class="select"
                value={targetId ?? ""}
                onChange={(e) => {
                  const v = (e.target as HTMLSelectElement).value;
                  setTargetId(v ? Number(v) : null);
                }}
              >
                <option value="">{dict.focus.anyLabOption}</option>
                {codingTasks.map((t) => (
                  <option key={t.id} value={t.id}>
                    {t.title} ({t.language})
                  </option>
                ))}
              </select>
            </label>
            {targetId === null && (
              <label class="field">
                <span class="field-label">{dict.focus.targetCountLabel}</span>
                <input
                  type="number"
                  class="input tabular"
                  min={1}
                  max={50}
                  value={count}
                  onInput={(e) =>
                    setCount(Math.max(1, Number((e.target as HTMLInputElement).value) || 1))
                  }
                />
              </label>
            )}
          </div>
        )}
      </>
    );
  }

  return (
    <div class="stack-md">
      <div class="page-header">
        <div class="page-title-block">
          <h1 class="page-title">{dict.focus.heading}</h1>
          <p class="page-subtitle">{dict.focus.subtitle}</p>
        </div>
      </div>

      <div class="quote-box stack-sm">
        <p class="field-help" style={{ margin: 0, color: "var(--text-secondary)" }}>
          {dict.focus.runtimeNote}
        </p>
        <p class="field-help" style={{ margin: 0 }}>
          {dict.focus.osLimitNote}
        </p>
      </div>

      <form class="sheet stack-md" onSubmit={handleQuickStart}>
        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
          <h2 class="empty-title" style={{ margin: 0, display: "inline-flex", alignItems: "center", gap: "8px" }}>
            <LockIcon size={15} />
            {dict.focus.quickStartHeading}
          </h2>
          <button type="submit" class="btn btn-primary" disabled={starting}>
            <LockIcon size={14} />
            {dict.focus.startNowBtn}
          </button>
        </div>

        <div class="form-grid-2">
          <label class="field">
            <span class="field-label">{dict.focus.titleLabel}</span>
            <input
              class="input"
              value={qTitle}
              placeholder={dict.focus.titlePlaceholder}
              onInput={(e) => setQTitle((e.target as HTMLInputElement).value)}
            />
          </label>
          <label class="field">
            <span class="field-label">{dict.focus.targetKindLabel}</span>
            <select
              class="select"
              value={qKind}
              onChange={(e) => {
                const next = (e.target as HTMLSelectElement).value as FocusTargetKind;
                setQKind(next);
                setQTargetId(defaultTargetIdFor(next));
                setQCount(next === "review" ? 10 : 1);
              }}
            >
              <option value="review">{dict.focus.kindReview}</option>
              <option value="asset">{dict.focus.kindAsset}</option>
              <option value="collection">{dict.focus.kindCollection}</option>
              <option value="coding">{dict.focus.kindCoding}</option>
              <option value="any_study">{dict.focus.kindAnyStudy}</option>
            </select>
          </label>
        </div>

        {renderTargetPicker(qKind, qTargetId, setQTargetId, qCount, setQCount)}

        <div class="form-grid-3">
          <label class="field">
            <span class="field-label">{dict.focus.unlockModeLabel}</span>
            <select
              class="select"
              value={qUnlock}
              onChange={(e) => setQUnlock((e.target as HTMLSelectElement).value as FocusUnlockMode)}
            >
              <option value="both">{dict.focus.unlockBoth}</option>
              <option value="goal">{dict.focus.unlockGoal}</option>
              <option value="time">{dict.focus.unlockTime}</option>
            </select>
          </label>
          <label class="field">
            <span class="field-label">{dict.focus.durationLabel}</span>
            <input
              type="number"
              class="input tabular"
              min={1}
              max={360}
              disabled={qUnlock === "goal"}
              value={qDuration}
              onInput={(e) =>
                setQDuration(Math.max(1, Number((e.target as HTMLInputElement).value) || 1))
              }
            />
          </label>
          <label class="field">
            <span class="field-label">{dict.focus.minActiveLabel}</span>
            <input
              type="number"
              class="input tabular"
              min={1}
              max={240}
              disabled={qUnlock === "time"}
              value={qMinActive}
              onInput={(e) =>
                setQMinActive(Math.max(1, Number((e.target as HTMLInputElement).value) || 1))
              }
            />
          </label>
        </div>
        {qUnlock !== "time" && (
          <p class="field-help" style={{ margin: 0 }}>{dict.focus.minActiveHelp}</p>
        )}
      </form>

      <section class="sheet stack-md">
        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
          <h2 class="empty-title" style={{ margin: 0, display: "inline-flex", alignItems: "center", gap: "8px" }}>
            <CalendarClockIcon size={16} />
            {dict.focus.schedulesHeading}
          </h2>
          <button
            type="button"
            class="btn btn-sm"
            onClick={() => setFormOpen((v) => !v)}
          >
            {formOpen ? dict.focus.cancelFormBtn : dict.focus.newScheduleBtn}
          </button>
        </div>

        {formOpen && (
          <form class="quote-box stack-md" onSubmit={handleSaveSchedule}>
            <div class="form-grid-2">
              <label class="field">
                <span class="field-label">{dict.focus.titleLabel}</span>
                <input
                  class="input"
                  required
                  value={sTitle}
                  placeholder={dict.focus.titlePlaceholder}
                  onInput={(e) => setSTitle((e.target as HTMLInputElement).value)}
                />
              </label>
              <label class="field">
                <span class="field-label">{dict.focus.recurrenceLabel}</span>
                <select
                  class="select"
                  value={sRecurrence}
                  onChange={(e) =>
                    setSRecurrence((e.target as HTMLSelectElement).value as ScheduleRecurrence)
                  }
                >
                  <option value="weekly">{dict.focus.recurrenceWeekly}</option>
                  <option value="once">{dict.focus.recurrenceOnce}</option>
                </select>
              </label>
            </div>

            {sRecurrence === "weekly" ? (
              <div class="field">
                <span class="field-label">{dict.focus.daysLabel}</span>
                <div class="day-chips">
                  {DAY_BITS.map((bit, idx) => {
                    const active = (sDaysMask & bit) !== 0;
                    return (
                      <button
                        key={bit}
                        type="button"
                        class={`day-chip ${active ? "active" : ""}`}
                        onClick={() => setSDaysMask((m) => m ^ bit)}
                      >
                        {dict.focus.daysShort[idx]}
                      </button>
                    );
                  })}
                </div>
              </div>
            ) : (
              <label class="field" style={{ maxWidth: "240px" }}>
                <span class="field-label">{dict.focus.dateLabel}</span>
                <input
                  type="date"
                  class="input tabular"
                  value={sDate}
                  onInput={(e) => setSDate((e.target as HTMLInputElement).value)}
                />
              </label>
            )}

            <div class="form-grid-3">
              <label class="field">
                <span class="field-label">{dict.focus.startTimeLabel}</span>
                <input
                  type="time"
                  class="input tabular"
                  value={sStart}
                  onInput={(e) => setSStart((e.target as HTMLInputElement).value)}
                />
              </label>
              <label class="field">
                <span class="field-label">{dict.focus.endTimeLabel}</span>
                <input
                  type="time"
                  class="input tabular"
                  value={sEnd}
                  onInput={(e) => setSEnd((e.target as HTMLInputElement).value)}
                />
              </label>
              <label class="field">
                <span class="field-label">{dict.focus.targetKindLabel}</span>
                <select
                  class="select"
                  value={sKind}
                  onChange={(e) => {
                    const next = (e.target as HTMLSelectElement).value as FocusTargetKind;
                    setSKind(next);
                    setSTargetId(defaultTargetIdFor(next));
                    setSCount(next === "review" ? 10 : 1);
                  }}
                >
                  <option value="asset">{dict.focus.kindAsset}</option>
                  <option value="collection">{dict.focus.kindCollection}</option>
                  <option value="review">{dict.focus.kindReview}</option>
                  <option value="coding">{dict.focus.kindCoding}</option>
                  <option value="any_study">{dict.focus.kindAnyStudy}</option>
                </select>
              </label>
            </div>

            {renderTargetPicker(sKind, sTargetId, setSTargetId, sCount, setSCount)}

            <div class="form-grid-2">
              <label class="field">
                <span class="field-label">{dict.focus.unlockModeLabel}</span>
                <select
                  class="select"
                  value={sUnlock}
                  onChange={(e) =>
                    setSUnlock((e.target as HTMLSelectElement).value as FocusUnlockMode)
                  }
                >
                  <option value="both">{dict.focus.unlockBoth}</option>
                  <option value="goal">{dict.focus.unlockGoal}</option>
                  <option value="time">{dict.focus.unlockTime}</option>
                </select>
              </label>
              <label class="field">
                <span class="field-label">{dict.focus.minActiveLabel}</span>
                <input
                  type="number"
                  class="input tabular"
                  min={1}
                  max={240}
                  disabled={sUnlock === "time"}
                  value={sMinActive}
                  onInput={(e) =>
                    setSMinActive(Math.max(1, Number((e.target as HTMLInputElement).value) || 1))
                  }
                />
              </label>
            </div>

            <div class="row-wrap">
              <button type="submit" class="btn btn-primary btn-sm" disabled={saving}>
                {dict.focus.saveScheduleBtn}
              </button>
              <button
                type="button"
                class="btn btn-sm"
                onClick={() => setFormOpen(false)}
              >
                {dict.focus.cancelFormBtn}
              </button>
            </div>
          </form>
        )}

        {loading ? (
          <p class="field-help">{dict.common.loading}</p>
        ) : schedules.length === 0 ? (
          <p class="empty-desc" style={{ margin: 0 }}>{dict.focus.noSchedules}</p>
        ) : (
          <div class="skill-list">
            {schedules.map((s) => (
              <div key={s.id} class="schedule-row">
                <div class="stack-sm" style={{ flex: 1, minWidth: "220px", gap: "6px" }}>
                  <div class="row-wrap" style={{ gap: "8px" }}>
                    <strong style={{ fontSize: "14px" }}>{s.title}</strong>
                    <span class={`badge ${s.enabled ? "badge-tier1" : ""}`}>
                      {s.enabled ? dict.focus.enableLabel : dict.focus.disableLabel}
                    </span>
                    <span class="badge tabular">
                      {s.start_time}–{s.end_time}
                    </span>
                    <span class="badge">
                      {s.recurrence === "weekly"
                        ? formatDaysMask(dict, s.days_mask)
                        : s.one_time_date}
                    </span>
                  </div>
                  <div class="provenance-row">
                    <span>{targetKindLabel(dict, s.target_kind)}: {s.target_label}</span>
                    <span>·</span>
                    <span>{unlockLabel(dict, s.unlock_mode)}</span>
                    {s.unlock_mode !== "time" && (
                      <>
                        <span>·</span>
                        <span class="tabular">min {s.min_active_minutes}m</span>
                      </>
                    )}
                  </div>
                </div>

                <div class="row-wrap" style={{ gap: "6px" }}>
                  <button
                    type="button"
                    class="btn btn-primary btn-sm"
                    onClick={() => {
                      void api
                        .startScheduleFocusSession(s.id)
                        .then(onSessionStarted)
                        .catch((err) => notify("error", String(err)));
                    }}
                  >
                    <LockIcon size={12} />
                    {dict.focus.startNowBtn}
                  </button>
                  <button
                    type="button"
                    class="btn btn-sm"
                    onClick={() => {
                      void api
                        .toggleStudySchedule(s.id, !s.enabled)
                        .then(loadAll)
                        .catch((err) => notify("error", String(err)));
                    }}
                  >
                    {s.enabled ? dict.focus.disableLabel : dict.focus.enableLabel}
                  </button>
                  {confirmDeleteId === s.id ? (
                    <button
                      type="button"
                      class="btn btn-danger btn-sm"
                      onClick={() => {
                        void api
                          .deleteStudySchedule(s.id)
                          .then(() => {
                            setConfirmDeleteId(null);
                            notify("success", dict.focus.scheduleDeleted);
                            return loadAll();
                          })
                          .catch((err) => notify("error", String(err)));
                      }}
                    >
                      {dict.focus.confirmDeleteBtn}
                    </button>
                  ) : (
                    <button
                      type="button"
                      class="btn btn-sm btn-ghost"
                      onClick={() => setConfirmDeleteId(s.id)}
                    >
                      {dict.focus.deleteBtn}
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      <section class="sheet stack-sm">
        <h2 class="empty-title" style={{ margin: 0 }}>{dict.focus.historyHeading}</h2>
        {history.length === 0 ? (
          <p class="empty-desc" style={{ margin: 0 }}>{dict.focus.noHistory}</p>
        ) : (
          <div class="skill-list">
            {history.map((h) => (
              <div key={h.id} class="history-row">
                <div class="stack-sm" style={{ flex: 1, minWidth: "200px", gap: "4px" }}>
                  <div class="row-wrap" style={{ gap: "8px" }}>
                    <strong style={{ fontSize: "13.5px" }}>{h.title}</strong>
                    <span
                      class={`badge ${h.status === "completed" ? "badge-tier1" : "badge-danger"}`}
                    >
                      {h.status === "completed"
                        ? dict.focus.statusCompleted
                        : dict.focus.statusBroken}
                    </span>
                  </div>
                  <span class="field-help">
                    {h.target_label} · {h.started_at.slice(0, 16).replace("T", " ")}
                  </span>
                  {h.break_reason && (
                    <span class="field-help" style={{ color: "var(--danger)" }}>
                      {dict.focus.colNotes}: {h.break_reason}
                    </span>
                  )}
                </div>
                <div class="row-wrap tabular" style={{ gap: "10px", fontSize: "12.5px" }}>
                  <span>
                    {dict.focus.colActive}: <strong>{formatDuration(h.active_secs)}</strong>
                  </span>
                  <span>
                    {dict.focus.colEscapes}: <strong>{h.escape_attempts}</strong>
                  </span>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
