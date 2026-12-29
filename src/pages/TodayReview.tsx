import { useEffect, useRef, useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { formatLocator } from "../i18n";
import type {
  DashboardSummary,
  LearningItemDetail,
  SourceRecord,
} from "../types";
import { ProvenanceBadge } from "../components/ProvenanceBadge";
import { AlertIcon, BookIcon, FlagIcon } from "../components/Icons";

interface TodayReviewProps {
  dict: TranslationDict;
  summary: DashboardSummary | null;
  sources: SourceRecord[];
  focusLocked?: boolean;
  onRefresh: () => Promise<void>;
  onGoAdd: () => void;
  onEditItem: (item: LearningItemDetail) => void;
  onOpenSource: (assetId: number, locatorJson: string) => void;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

function renderCloze(prompt: string, revealed: boolean) {
  const regex = /\{\{c\d+::([^}]+)\}\}/g;
  const parts: (string | preact.JSX.Element)[] = [];
  let last = 0;
  let match: RegExpExecArray | null;
  let idx = 0;
  while ((match = regex.exec(prompt)) !== null) {
    if (match.index > last) {
      parts.push(prompt.slice(last, match.index));
    }
    parts.push(
      revealed ? (
        <span key={idx++} class="cloze-revealed">
          {match[1]}
        </span>
      ) : (
        <span key={idx++} class="cloze-blank">
          [...]
        </span>
      ),
    );
    last = match.index + match[0].length;
  }
  if (last < prompt.length) {
    parts.push(prompt.slice(last));
  }
  return parts;
}

export function TodayReview({
  dict,
  summary,
  sources,
  focusLocked,
  onRefresh,
  onGoAdd,
  onEditItem,
  onOpenSource,
  notify,
}: TodayReviewProps) {
  const [domainFilter, setDomainFilter] = useState("all");
  const [sourceFilter, setSourceFilter] = useState<number | undefined>(undefined);
  const [queue, setQueue] = useState<LearningItemDetail[]>([]);
  const [loading, setLoading] = useState(true);
  const [revealed, setRevealed] = useState(false);
  const [showRef, setShowRef] = useState(false);
  const [flagOpen, setFlagOpen] = useState(false);
  const [flagReason, setFlagReason] = useState("");
  const [busy, setBusy] = useState(false);
  const shownAtRef = useRef<number>(Date.now());

  const current = queue[0] ?? null;

  async function loadQueue(domain = domainFilter, sid = sourceFilter) {
    setLoading(true);
    try {
      const data = await api.getDueQueue(domain, sid);
      setQueue(data);
      setRevealed(false);
      setShowRef(false);
      setFlagOpen(false);
      setFlagReason("");
      shownAtRef.current = Date.now();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadQueue(domainFilter, sourceFilter);
  }, [domainFilter, sourceFilter]);

  async function handleRate(rating: number) {
    if (!current || busy) return;
    setBusy(true);
    try {
      const elapsed = Math.max(0, Date.now() - shownAtRef.current);
      const res = await api.submitReview(current.id, rating, elapsed);
      notify(
        res.is_leech ? "warn" : "success",
        `${dict.review.reviewSaved} ${res.interval_label}.`,
      );
      await onRefresh();
      await loadQueue(domainFilter, sourceFilter);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleFlag() {
    if (!current || !flagReason.trim() || busy) return;
    setBusy(true);
    try {
      await api.flagItem(current.id, flagReason.trim());
      notify("warn", dict.review.flagSuccess);
      await onRefresh();
      await loadQueue(domainFilter, sourceFilter);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setBusy(false);
    }
  }

  async function handleLoadStarter() {
    if (busy) return;
    setBusy(true);
    try {
      const added = await api.seedCybersecStarter();
      notify(
        "success",
        added > 0 ? dict.review.starterLoaded : dict.review.starterAlreadyLoaded,
      );
      await onRefresh();
      await loadQueue(domainFilter, sourceFilter);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      if (!current || flagOpen) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      if (e.code === "Space" && !revealed) {
        e.preventDefault();
        setRevealed(true);
      } else if (revealed && ["1", "2", "3", "4"].includes(e.key)) {
        e.preventDefault();
        void handleRate(Number(e.key));
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [current, revealed, flagOpen, busy]);

  const domains = [
    { key: "all", label: dict.domains.all },
    { key: "cybersecurity", label: dict.domains.cybersecurity },
    { key: "stem", label: dict.domains.stem },
    { key: "language", label: dict.domains.language },
  ];

  const ratingButtons = [
    { rating: 1, cls: "again", label: dict.review.ratingAgain },
    { rating: 2, cls: "hard", label: dict.review.ratingHard },
    { rating: 3, cls: "good", label: dict.review.ratingGood },
    { rating: 4, cls: "easy", label: dict.review.ratingEasy },
  ];

  return (
    <div class="stack-md">
      <div class="page-header">
        <div class="page-title-block">
          <h1 class="page-title">{dict.review.heading}</h1>
        </div>
        {summary && (
          <div class="stat-strip">
            <span class="stat-pair">
              <span class="stat-value accent">{summary.due_total}</span>
              <span>{dict.review.dueStat}</span>
            </span>
            <span class="stat-pair">
              <span class="stat-value">{summary.due_new}</span>
              <span>{dict.review.newStat}</span>
            </span>
            <span class="stat-pair">
              <span class="stat-value">{summary.reviewed_today}</span>
              <span>{dict.review.doneStat}</span>
            </span>
            {summary.leech_count > 0 && (
              <span class="stat-pair">
                <span class="stat-value warn">{summary.leech_count}</span>
                <span>{dict.review.leechStat}</span>
              </span>
            )}
            {summary.flagged_count > 0 && (
              <span class="stat-pair">
                <span class="stat-value danger">{summary.flagged_count}</span>
                <span>{dict.review.flaggedStat}</span>
              </span>
            )}
          </div>
        )}
      </div>

      <div class="filter-bar">
        <div class="pill-group" role="tablist" aria-label="Domain filter">
          {domains.map((d) => (
            <button
              key={d.key}
              type="button"
              role="tab"
              aria-selected={domainFilter === d.key}
              class={`pill ${domainFilter === d.key ? "active" : ""}`}
              onClick={() => {
                setDomainFilter(d.key);
                setSourceFilter(undefined);
              }}
            >
              {d.label}
            </button>
          ))}
        </div>
        <select
          class="select"
          style={{ width: "auto", maxWidth: "280px" }}
          aria-label={dict.review.allSources}
          value={sourceFilter ?? ""}
          onChange={(e) => {
            const val = (e.target as HTMLSelectElement).value;
            setSourceFilter(val ? Number(val) : undefined);
          }}
        >
          <option value="">{dict.review.allSources}</option>
          {sources.map((s) => (
            <option key={s.id} value={s.id}>
              {s.name}
            </option>
          ))}
        </select>
      </div>

      {loading ? (
        <div class="sheet">{dict.common.loading}</div>
      ) : !current ? (
        <div class="sheet">
          <div class="empty-state">
            <h2 class="empty-title">
              {summary && summary.total_items === 0
                ? dict.review.firstRunTitle
                : dict.review.emptyQueueTitle}
            </h2>
            <p class="empty-desc">
              {summary && summary.total_items === 0
                ? dict.review.firstRunDesc
                : dict.review.emptyQueueDesc}
            </p>
            <div class="row-wrap">
              {summary && summary.total_items === 0 && (
                <button
                  type="button"
                  class="btn btn-primary"
                  disabled={busy}
                  onClick={handleLoadStarter}
                >
                  {dict.review.loadStarterBtn}
                </button>
              )}
              {!focusLocked && (
                <button
                  type="button"
                  class={`btn ${summary && summary.total_items === 0 ? "" : "btn-primary"}`}
                  onClick={onGoAdd}
                >
                  {dict.review.addFirstCardBtn}
                </button>
              )}
            </div>
          </div>
        </div>
      ) : (
        <div class="review-wrap">
          {current.is_leech && (
            <div class="alert-box">
              <div class="row-wrap">
                <AlertIcon size={16} />
                <span>{dict.review.leechBanner}</span>
              </div>
              {!focusLocked && (
                <button
                  type="button"
                  class="btn btn-sm"
                  onClick={() => onEditItem(current)}
                >
                  {dict.review.editItemAction}
                </button>
              )}
            </div>
          )}

          <div class="sheet">
            <div class="study-meta-top">
              <div class="stack-sm study-meta-left">
                <ProvenanceBadge
                  dict={dict}
                  verifierOrg={current.verifier_org}
                  trustTier={current.trust_tier}
                  license={current.license}
                  domainTag={current.domain_tag}
                  locatorJson={current.locator_json}
                />
                <span class="field-help">
                  {current.source_name} — {current.collection_title} —{" "}
                  {current.asset_title}
                </span>
              </div>
              <div class="row-wrap study-meta-actions">
                <span class="badge">
                  {dict.states[current.state] ?? dict.states[0]}
                </span>
                {!focusLocked && (
                  <button
                    type="button"
                    class="btn btn-sm"
                    onClick={() => onOpenSource(current.asset_id, current.locator_json)}
                  >
                    <BookIcon size={14} />
                    {dict.review.openSource}
                  </button>
                )}
                <button
                  type="button"
                  class="btn btn-sm btn-ghost"
                  onClick={() => setShowRef((v) => !v)}
                >
                  {showRef ? dict.review.closeRef : dict.review.inspectRef}
                </button>
              </div>
            </div>

            {showRef && (
              <div class="ref-panel" style={{ marginTop: "14px" }}>
                <div>
                  <strong>{dict.review.locatorLabel}:</strong>{" "}
                  <span class="mono">{formatLocator(current.locator_json)}</span>
                </div>
                <div>
                  <strong>{dict.review.sourcePathLabel}:</strong>{" "}
                  <span class="mono">{current.asset_rel_path}</span>
                </div>
                {current.origin_url && (
                  <div>
                    <strong>{dict.review.originUrlLabel}:</strong>{" "}
                    <a
                      href={current.origin_url}
                      target="_blank"
                      rel="noreferrer"
                    >
                      {current.origin_url}
                    </a>
                  </div>
                )}
              </div>
            )}

            <p class="study-prompt">
              {current.item_type === "cloze"
                ? renderCloze(current.prompt, revealed)
                : current.prompt}
            </p>

            {!revealed ? (
              <div class="row-wrap" style={{ marginTop: "12px" }}>
                <button
                  type="button"
                  class="btn btn-primary"
                  onClick={() => setRevealed(true)}
                >
                  {dict.review.revealAnswer}{" "}
                  <span class="kbd" style={{ background: "rgba(255,255,255,0.16)", borderColor: "transparent", color: "inherit" }}>
                    {dict.review.revealHint}
                  </span>
                </button>
              </div>
            ) : (
              <div class="answer-section">
                <div>
                  <p class="section-label">{dict.review.answerHeading}</p>
                  <p class="answer-text">{current.answer}</p>
                </div>

                <div class="quote-box">
                  <p class="section-label">{dict.review.verbatimHeading}</p>
                  <p class="quote-text">“{current.verbatim_quote}”</p>
                </div>

                <div class="rating-row">
                  {ratingButtons.map((rb) => {
                    const preview = current.previews.find(
                      (p) => p.rating === rb.rating,
                    );
                    return (
                      <button
                        key={rb.rating}
                        type="button"
                        disabled={busy}
                        class={`rate-btn ${rb.cls}`}
                        onClick={() => void handleRate(rb.rating)}
                      >
                        <span class="rate-btn-label">
                          {rb.label} <span class="kbd">{rb.rating}</span>
                        </span>
                        <span class="rate-btn-interval">
                          {preview?.label ?? "—"}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}

            <div class="study-actions-footer" style={{ marginTop: "20px" }}>
              <span class="tabular">
                {dict.review.keyboardTip} · S{" "}
                {current.stability.toFixed(1)}d · D{" "}
                {current.difficulty.toFixed(1)} · Reps {current.reps}
              </span>
              <button
                type="button"
                class="btn btn-sm btn-ghost"
                onClick={() => setFlagOpen((v) => !v)}
              >
                <FlagIcon size={14} />
                {dict.review.flagAction}
              </button>
            </div>

            {flagOpen && (
              <div class="flag-drawer" style={{ marginTop: "14px" }}>
                <textarea
                  class="textarea"
                  placeholder={dict.review.flagReasonPlaceholder}
                  value={flagReason}
                  onInput={(e) =>
                    setFlagReason((e.target as HTMLTextAreaElement).value)
                  }
                />
                <div class="row-wrap">
                  <button
                    type="button"
                    class="btn btn-danger btn-sm"
                    disabled={busy || !flagReason.trim()}
                    onClick={() => void handleFlag()}
                  >
                    {dict.review.flagConfirm}
                  </button>
                  <button
                    type="button"
                    class="btn btn-sm"
                    onClick={() => {
                      setFlagOpen(false);
                      setFlagReason("");
                    }}
                  >
                    {dict.review.flagCancel}
                  </button>
                </div>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
