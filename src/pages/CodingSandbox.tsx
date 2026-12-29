import { useEffect, useState } from "preact/hooks";
import { api, isTauriRuntime } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { domainLabel } from "../i18n";
import type {
  CodingTaskRecord,
  RunOutcome,
  RuntimeStatus,
  Theme,
} from "../types";
import { MarkdownView } from "../components/reader/MarkdownView";
import { CheckIcon, CodeIcon, UploadIcon } from "../components/Icons";
import { CodeEditor } from "../components/coding/CodeEditor";

interface CodingSandboxProps {
  dict: TranslationDict;
  theme: Theme;
  initialTaskId?: number | null;
  lockedTaskId?: number | null;
  onClearInitialTask?: () => void;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

export function CodingSandbox({
  dict,
  theme,
  initialTaskId,
  lockedTaskId,
  onClearInitialTask,
  notify,
}: CodingSandboxProps) {
  const [runtimes, setRuntimes] = useState<RuntimeStatus | null>(null);
  const [tasks, setTasks] = useState<CodingTaskRecord[]>([]);
  const [domainFilter, setDomainFilter] = useState("all");
  const [langFilter, setLangFilter] = useState("all");
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [codeByTask, setCodeByTask] = useState<Record<number, string>>({});
  const [running, setRunning] = useState(false);
  const [outcome, setOutcome] = useState<RunOutcome | null>(null);
  const [importLang, setImportLang] = useState<"python" | "javascript">("python");
  const [loading, setLoading] = useState(true);

  async function loadTasks(domain = domainFilter, lang = langFilter) {
    setLoading(true);
    try {
      const list = await api.listCodingTasks(domain, lang);
      setTasks(list);
      if (list.length > 0 && !list.some((t) => t.id === selectedId)) {
        setSelectedId(list[0].id);
      }
    } catch (e) {
      notify("error", String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void api.detectCodingRuntimes().then(setRuntimes).catch(() => {});
  }, []);

  useEffect(() => {
    void loadTasks(domainFilter, langFilter);
  }, [domainFilter, langFilter]);

  useEffect(() => {
    if (lockedTaskId && tasks.some((t) => t.id === lockedTaskId)) {
      setSelectedId(lockedTaskId);
      setOutcome(null);
      return;
    }
    if (initialTaskId && tasks.some((t) => t.id === initialTaskId)) {
      setSelectedId(initialTaskId);
      setOutcome(null);
      onClearInitialTask?.();
    }
  }, [lockedTaskId, initialTaskId, tasks]);

  const activeTask = tasks.find((t) => t.id === selectedId) ?? null;
  const activeCode = activeTask
    ? (codeByTask[activeTask.id] ?? activeTask.starter_code)
    : "";

  async function handleSeedLabs() {
    try {
      const added = await api.seedCodingLabs();
      notify(
        "success",
        added > 0 ? dict.coding.labsLoaded : dict.coding.labsAlreadyLoaded,
      );
      await loadTasks();
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleImportExercism() {
    if (!isTauriRuntime) {
      notify("warn", dict.library.browserImportDisabled);
      return;
    }
    try {
      const file = await api.pickJsonFile();
      if (!file) return;
      const newTaskId = await api.importExercismJsonFile(file, importLang);
      notify("success", dict.coding.exercismImported);
      await loadTasks();
      setSelectedId(newTaskId);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleRun() {
    if (!activeTask || running) return;
    setRunning(true);
    setOutcome(null);
    try {
      const res = await api.runCodingTask(activeTask.id, activeCode);
      setOutcome(res);
      await loadTasks();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setRunning(false);
    }
  }

  return (
    <div class="stack-md">
      <div class="page-header">
        <div class="page-title-block">
          <h1 class="page-title">{dict.coding.heading}</h1>
          <p class="page-subtitle">{dict.coding.subtitle}</p>
        </div>
        <div class="row-wrap">
          {runtimes && (
            <>
              <span class={`badge ${runtimes.python ? "badge-tier1" : ""}`}>
                Python {runtimes.python ? "✓" : "—"}
              </span>
              <span class={`badge ${runtimes.node ? "badge-tier1" : ""}`}>
                Node {runtimes.node ? "✓" : "—"}
              </span>
              <span class={`badge ${runtimes.rustc ? "badge-tier1" : ""}`}>
                Rust {runtimes.rustc ? "✓" : "—"}
              </span>
            </>
          )}
        </div>
      </div>

      {!lockedTaskId && (
        <div class="filter-bar">
        <div class="pill-group">
          {[
            { key: "all", label: dict.domains.all },
            { key: "cybersecurity", label: dict.domains.cybersecurity },
            { key: "stem", label: dict.domains.stem },
          ].map((d) => (
            <button
              key={d.key}
              type="button"
              class={`pill ${domainFilter === d.key ? "active" : ""}`}
              onClick={() => setDomainFilter(d.key)}
            >
              {d.label}
            </button>
          ))}
        </div>

        <select
          class="select"
          style={{ width: "auto" }}
          value={langFilter}
          onChange={(e) => setLangFilter((e.target as HTMLSelectElement).value)}
        >
          <option value="all">{dict.coding.allLanguages}</option>
          <option value="python">Python</option>
          <option value="javascript">JavaScript</option>
          <option value="rust">Rust</option>
        </select>

        <div class="row-wrap" style={{ marginLeft: "auto" }}>
          <select
            class="select"
            style={{ width: "auto" }}
            value={importLang}
            onChange={(e) =>
              setImportLang(
                (e.target as HTMLSelectElement).value as "python" | "javascript",
              )
            }
          >
            <option value="python">Python</option>
            <option value="javascript">JavaScript</option>
          </select>
          <button
            type="button"
            class="btn btn-sm"
            onClick={() => void handleImportExercism()}
          >
            <UploadIcon size={13} />
            {dict.coding.importExercismBtn}
          </button>
          <button
            type="button"
            class="btn btn-primary btn-sm"
            onClick={() => void handleSeedLabs()}
          >
            <CodeIcon size={13} />
            {dict.coding.loadLabsBtn}
          </button>
        </div>
      </div>
      )}

      {loading ? (
        <div class="sheet">{dict.common.loading}</div>
      ) : tasks.length === 0 ? (
        <div class="sheet">
          <div class="empty-state">
            <h2 class="empty-title">{dict.coding.emptyTitle}</h2>
            <p class="empty-desc">{dict.coding.emptyDesc}</p>
            <button
              type="button"
              class="btn btn-primary"
              onClick={() => void handleSeedLabs()}
            >
              {dict.coding.loadLabsBtn}
            </button>
          </div>
        </div>
      ) : (
        <div class="coding-layout">
          <div class="stack-md">
            {!lockedTaskId && (
              <div class="sheet stack-sm" style={{ padding: "14px" }}>
              {tasks.map((task) => {
                const isSelected = task.id === selectedId;
                return (
                  <button
                    key={task.id}
                    type="button"
                    class={`coding-task-item ${isSelected ? "active" : ""}`}
                    onClick={() => {
                      setSelectedId(task.id);
                      setOutcome(null);
                    }}
                  >
                    <div class="row-wrap" style={{ justifyContent: "space-between", width: "100%" }}>
                      <strong style={{ fontSize: "13.5px", textAlign: "left" }}>
                        {task.title}
                      </strong>
                      {task.last_passed && (
                        <span class="badge badge-tier1">
                          <CheckIcon size={12} />
                          {dict.coding.passedBadge}
                        </span>
                      )}
                    </div>
                    <div class="provenance-row">
                      <span class="badge mono">{task.language}</span>
                      <span class="badge">{domainLabel(dict, task.domain_tag)}</span>
                      <span class="badge">{task.difficulty}</span>
                      <span class="field-help tabular">
                        {task.passed_count}/{task.attempts_count}
                      </span>
                    </div>
                  </button>
                );
              })}
              </div>
            )}

            {activeTask && (
              <div class="sheet stack-sm">
                <div class="provenance-row">
                  <span class="badge badge-tier1">{dict.tiers.tier1}</span>
                  <span class="badge">{activeTask.reference_source}</span>
                  <span class="badge">{activeTask.license}</span>
                </div>
                <MarkdownView
                  dict={dict}
                  content={activeTask.prompt_md}
                  hideToolbar
                  onHighlight={() => {}}
                />
              </div>
            )}
          </div>

          {activeTask && (
            <div class="sheet stack-md coding-editor-pane">
              <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                <div class="row-wrap">
                  <span class="badge mono">{activeTask.language.toUpperCase()}</span>
                  <span class="field-help">{dict.coding.timeoutNotice}</span>
                </div>
                <div class="row-wrap">
                  <button
                    type="button"
                    class="btn btn-sm"
                    onClick={() => {
                      setCodeByTask((prev) => ({
                        ...prev,
                        [activeTask.id]: activeTask.starter_code,
                      }));
                      setOutcome(null);
                    }}
                  >
                    {dict.coding.resetBtn}
                  </button>
                  <button
                    type="button"
                    class="btn btn-primary btn-sm"
                    disabled={running}
                    onClick={() => void handleRun()}
                  >
                    {running ? dict.coding.runningBtn : dict.coding.runBtn}{" "}
                    <span
                      class="kbd"
                      style={{
                        background: "rgba(255,255,255,0.16)",
                        borderColor: "transparent",
                        color: "inherit",
                      }}
                    >
                      Ctrl+Enter
                    </span>
                  </button>
                </div>
              </div>

              <CodeEditor
                value={activeCode}
                language={activeTask.language}
                theme={theme}
                onChange={(next) =>
                  setCodeByTask((prev) => ({ ...prev, [activeTask.id]: next }))
                }
                onRunShortcut={() => void handleRun()}
              />

              {outcome && (
                <div class="quote-box stack-sm">
                  <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                    <div class="row-wrap">
                      <span
                        class={`badge ${
                          outcome.timed_out
                            ? "badge-warn"
                            : outcome.passed
                              ? "badge-tier1"
                              : "badge-danger"
                        }`}
                      >
                        {outcome.timed_out
                          ? dict.coding.timedOutLabel
                          : outcome.passed
                            ? dict.coding.passedBadge
                            : dict.coding.failedBadge}
                      </span>
                      <span class="field-help tabular">
                        {outcome.duration_ms} ms · exit{" "}
                        {outcome.exit_code ?? "killed"}
                      </span>
                    </div>
                  </div>
                  {outcome.stdout && (
                    <pre class="md-code-block" style={{ margin: 0 }}>
                      <code>{outcome.stdout}</code>
                    </pre>
                  )}
                  {outcome.stderr && (
                    <pre
                      class="md-code-block"
                      style={{
                        margin: 0,
                        borderColor: "var(--danger-border)",
                        color: "var(--danger)",
                      }}
                    >
                      <code>{outcome.stderr}</code>
                    </pre>
                  )}
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
