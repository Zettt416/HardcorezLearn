import { useEffect, useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { formatLocator } from "../i18n";
import type { FtsSearchHit, ItemType, LearningItemDetail } from "../types";
import { ProvenanceBadge } from "../components/ProvenanceBadge";
import { SearchIcon } from "../components/Icons";

interface ItemsTriageProps {
  dict: TranslationDict;
  focusItemId: number | null;
  onClearFocus: () => void;
  onOpenSource: (assetId: number, locatorJson: string) => void;
  onChanged: () => Promise<void>;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

export function ItemsTriage({
  dict,
  focusItemId,
  onClearFocus,
  onOpenSource,
  onChanged,
  notify,
}: ItemsTriageProps) {
  const [statusFilter, setStatusFilter] = useState("all");
  const [search, setSearch] = useState("");
  const [items, setItems] = useState<LearningItemDetail[]>([]);
  const [loading, setLoading] = useState(true);

  const [editingId, setEditingId] = useState<number | null>(null);
  const [editPrompt, setEditPrompt] = useState("");
  const [editAnswer, setEditAnswer] = useState("");
  const [editQuote, setEditQuote] = useState("");
  const [editLocator, setEditLocator] = useState("{}");
  const [editType, setEditType] = useState<ItemType>("flashcard");
  const [clearLeech, setClearLeech] = useState(false);

  const [confirmDeleteId, setConfirmDeleteId] = useState<number | null>(null);

  const [ftsQuery, setFtsQuery] = useState("");
  const [ftsHits, setFtsHits] = useState<FtsSearchHit[] | null>(null);

  async function loadItems(status = statusFilter, q = search) {
    setLoading(true);
    try {
      const list = await api.listItems({ statusFilter: status, search: q });
      setItems(list);
      if (focusItemId) {
        const hit = list.find((i) => i.id === focusItemId);
        if (hit) {
          startEdit(hit);
          onClearFocus();
        }
      }
    } catch (e) {
      notify("error", String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadItems(statusFilter, search);
  }, [statusFilter]);

  function startEdit(item: LearningItemDetail) {
    setEditingId(item.id);
    setEditPrompt(item.prompt);
    setEditAnswer(item.answer);
    setEditQuote(item.verbatim_quote);
    setEditLocator(item.locator_json);
    setEditType(item.item_type);
    setClearLeech(item.is_leech);
  }

  async function handleSaveEdit(item: LearningItemDetail) {
    try {
      await api.updateLearningItem({
        id: item.id,
        item_type: editType,
        prompt: editPrompt,
        answer: editAnswer,
        locator_json: editLocator,
        verbatim_quote: editQuote,
        verify_status: "verified",
        clear_leech: clearLeech,
      });
      setEditingId(null);
      notify("success", dict.items.updateSuccess);
      await onChanged();
      await loadItems(statusFilter, search);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleUnflag(itemId: number) {
    try {
      await api.unflagItem(itemId);
      notify("success", dict.items.updateSuccess);
      await onChanged();
      await loadItems(statusFilter, search);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleDelete(itemId: number) {
    try {
      await api.deleteLearningItem(itemId);
      setConfirmDeleteId(null);
      notify("success", dict.items.deleteSuccess);
      await onChanged();
      await loadItems(statusFilter, search);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleFtsSearch() {
    if (!ftsQuery.trim()) {
      setFtsHits(null);
      return;
    }
    try {
      const hits = await api.searchFts(ftsQuery.trim(), 15);
      setFtsHits(hits);
    } catch (e) {
      notify("error", String(e));
    }
  }

  const tabs = [
    { key: "all", label: dict.items.filterAll },
    { key: "verified", label: dict.items.filterVerified },
    { key: "draft", label: dict.items.filterDraft },
    { key: "leech", label: dict.items.filterLeech },
    { key: "flagged", label: dict.items.filterFlagged },
  ];

  return (
    <div class="stack-md">
      <div class="page-title-block">
        <h1 class="page-title">{dict.items.heading}</h1>
        <p class="page-subtitle">{dict.items.subtitle}</p>
      </div>

      <div class="filter-bar">
        <div class="pill-group">
          {tabs.map((t) => (
            <button
              key={t.key}
              type="button"
              class={`pill ${statusFilter === t.key ? "active" : ""}`}
              onClick={() => setStatusFilter(t.key)}
            >
              {t.label}
            </button>
          ))}
        </div>
        <div class="row-wrap" style={{ flex: 1, minWidth: "240px" }}>
          <input
            class="input"
            placeholder={dict.items.searchPlaceholder}
            value={search}
            onInput={(e) => setSearch((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void loadItems(statusFilter, search);
            }}
          />
          <button
            type="button"
            class="btn"
            onClick={() => void loadItems(statusFilter, search)}
          >
            <SearchIcon size={14} />
            {dict.items.ftsSearchBtn}
          </button>
        </div>
      </div>

      {loading ? (
        <div class="sheet">{dict.common.loading}</div>
      ) : items.length === 0 ? (
        <div class="sheet">
          <div class="empty-state">
            <h2 class="empty-title">{dict.items.emptyTitle}</h2>
            <p class="empty-desc">{dict.items.emptyDesc}</p>
          </div>
        </div>
      ) : (
        <div class="stack-sm">
          {items.map((item) => {
            const isEditing = editingId === item.id;
            return (
              <div key={item.id} class="item-row">
                <div class="item-row-top">
                  <div class="stack-sm" style={{ flex: 1, minWidth: "220px" }}>
                    <ProvenanceBadge
                      dict={dict}
                      verifierOrg={item.verifier_org}
                      trustTier={item.trust_tier}
                      license={item.license}
                      domainTag={item.domain_tag}
                      locatorJson={item.locator_json}
                    />
                    <p class="item-row-prompt">{item.prompt}</p>
                    {item.verify_status === "flagged" && item.flag_reason && (
                      <div class="badge badge-danger" style={{ alignSelf: "flex-start" }}>
                        {dict.items.flagReasonPrefix} {item.flag_reason}
                      </div>
                    )}
                  </div>
                  <div class="row-wrap">
                    {item.is_leech && (
                      <span class="badge badge-warn">{dict.items.leechBadge}</span>
                    )}
                    {item.verify_status === "flagged" && (
                      <span class="badge badge-danger">
                        {dict.items.flaggedBadge}
                      </span>
                    )}
                    {item.verify_status === "draft" && (
                      <span class="badge">{dict.items.draftBadge}</span>
                    )}
                  </div>
                </div>

                {!isEditing ? (
                  <>
                    <div class="item-row-metrics">
                      <span>
                        {dict.items.colState}:{" "}
                        <strong>{dict.states[item.state] ?? "New"}</strong>
                      </span>
                      <span>
                        {dict.items.colStability}:{" "}
                        <strong>
                          {item.stability.toFixed(1)}
                          {dict.common.daysSuffix}
                        </strong>
                      </span>
                      <span>
                        {dict.items.colDifficulty}:{" "}
                        <strong>{item.difficulty.toFixed(1)}</strong>
                      </span>
                      <span>
                        {dict.items.colReps}: <strong>{item.reps}</strong>
                      </span>
                      <span>
                        {dict.items.colLapses}: <strong>{item.lapses}</strong>
                      </span>
                      <span>
                        {dict.items.colDue}:{" "}
                        <strong>{item.due_at.slice(0, 10)}</strong>
                      </span>
                    </div>
                    <div class="item-row-actions">
                      <button
                        type="button"
                        class="btn btn-sm"
                        onClick={() => startEdit(item)}
                      >
                        {dict.items.editBtn}
                      </button>
                      {(item.verify_status === "flagged" ||
                        item.verify_status === "draft") && (
                        <button
                          type="button"
                          class="btn btn-primary btn-sm"
                          onClick={() => void handleUnflag(item.id)}
                        >
                          {item.verify_status === "draft"
                            ? dict.items.approveBtn
                            : dict.items.unflagBtn}
                        </button>
                      )}
                      {confirmDeleteId === item.id ? (
                        <>
                          <button
                            type="button"
                            class="btn btn-danger btn-sm"
                            onClick={() => void handleDelete(item.id)}
                          >
                            {dict.items.confirmDeleteBtn}
                          </button>
                          <button
                            type="button"
                            class="btn btn-sm"
                            onClick={() => setConfirmDeleteId(null)}
                          >
                            {dict.items.cancelDeleteBtn}
                          </button>
                        </>
                      ) : (
                        <button
                          type="button"
                          class="btn btn-ghost btn-sm"
                          onClick={() => setConfirmDeleteId(item.id)}
                        >
                          {dict.items.deleteBtn}
                        </button>
                      )}
                    </div>
                  </>
                ) : (
                  <div class="inline-add-box stack-sm">
                    <div class="form-grid-2">
                      <div class="field">
                        <label class="field-label">{dict.add.itemTypeLabel}</label>
                        <select
                          class="select"
                          value={editType}
                          onChange={(e) =>
                            setEditType(
                              (e.target as HTMLSelectElement).value as ItemType,
                            )
                          }
                        >
                          <option value="flashcard">
                            {dict.itemTypes.flashcard}
                          </option>
                          <option value="cloze">{dict.itemTypes.cloze}</option>
                          <option value="listening">
                            {dict.itemTypes.listening}
                          </option>
                          <option value="coding">{dict.itemTypes.coding}</option>
                        </select>
                      </div>
                      <div class="field">
                        <label class="field-label">
                          {dict.review.locatorLabel} (JSON)
                        </label>
                        <input
                          class="input mono"
                          value={editLocator}
                          onInput={(e) =>
                            setEditLocator((e.target as HTMLInputElement).value)
                          }
                        />
                      </div>
                    </div>
                    <div class="field">
                      <label class="field-label">{dict.add.promptLabel}</label>
                      <textarea
                        class="textarea"
                        value={editPrompt}
                        onInput={(e) =>
                          setEditPrompt((e.target as HTMLTextAreaElement).value)
                        }
                      />
                    </div>
                    <div class="field">
                      <label class="field-label">{dict.add.answerLabel}</label>
                      <textarea
                        class="textarea"
                        value={editAnswer}
                        onInput={(e) =>
                          setEditAnswer((e.target as HTMLTextAreaElement).value)
                        }
                      />
                    </div>
                    <div class="field">
                      <label class="field-label">{dict.add.quoteLabel}</label>
                      <textarea
                        class="textarea"
                        value={editQuote}
                        onInput={(e) =>
                          setEditQuote((e.target as HTMLTextAreaElement).value)
                        }
                      />
                    </div>
                    {item.is_leech && (
                      <label class="row-wrap" style={{ fontSize: "13px" }}>
                        <input
                          type="checkbox"
                          checked={clearLeech}
                          onChange={(e) =>
                            setClearLeech(
                              (e.target as HTMLInputElement).checked,
                            )
                          }
                        />
                        {dict.items.clearLeechLabel}
                      </label>
                    )}
                    <div class="row-wrap">
                      <button
                        type="button"
                        class="btn btn-primary btn-sm"
                        onClick={() => void handleSaveEdit(item)}
                      >
                        {dict.items.saveChangesBtn}
                      </button>
                      <button
                        type="button"
                        class="btn btn-sm"
                        onClick={() => setEditingId(null)}
                      >
                        {dict.common.cancel}
                      </button>
                    </div>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}

      <div class="sheet stack-sm">
        <p class="section-label">{dict.items.ftsHeading}</p>
        <div class="row-wrap">
          <input
            class="input"
            style={{ flex: 1, minWidth: "220px" }}
            placeholder={dict.items.ftsPlaceholder}
            value={ftsQuery}
            onInput={(e) => setFtsQuery((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleFtsSearch();
            }}
          />
          <button
            type="button"
            class="btn"
            onClick={() => void handleFtsSearch()}
          >
            <SearchIcon size={14} />
            {dict.items.ftsSearchBtn}
          </button>
        </div>
        {ftsHits && (
          <div class="stack-sm" style={{ marginTop: "6px" }}>
            {ftsHits.length === 0 ? (
              <span class="field-help">{dict.items.ftsNoHits}</span>
            ) : (
              ftsHits.map((hit, i) => (
                <div key={`${hit.asset_id}-${i}`} class="quote-box stack-sm">
                  <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                    <div class="row-wrap">
                      <strong>{hit.title}</strong>
                      <span class="badge mono">{formatLocator(hit.locator)}</span>
                    </div>
                    <button
                      type="button"
                      class="btn btn-sm"
                      onClick={() => onOpenSource(hit.asset_id, hit.locator)}
                    >
                      {dict.library.ftsJumpBtn}
                    </button>
                  </div>
                  <p class="quote-text">{hit.snippet}</p>
                </div>
              ))
            )}
          </div>
        )}
      </div>
    </div>
  );
}
