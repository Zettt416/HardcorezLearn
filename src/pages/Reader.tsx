import { useEffect, useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { formatCardsCount } from "../i18n";
import type { AssetDetail, AssetRecord, ItemType, Language, ReaderJumpTarget } from "../types";
import { ProvenanceBadge } from "../components/ProvenanceBadge";
import {
  extractTranslatableSentences,
  MarkdownView,
} from "../components/reader/MarkdownView";
import { PdfViewer } from "../components/reader/PdfViewer";
import { MediaPlayer } from "../components/reader/MediaPlayer";
import { ArrowLeftIcon, BookmarkIcon, CheckIcon } from "../components/Icons";

interface ReaderFocusLock {
  singleAssetOnly: boolean;
  sessionStartedAt: string;
  minActiveMet: boolean;
  remainingMinActiveSecs: number;
}

interface ReaderProps {
  dict: TranslationDict;
  lang: Language;
  aiEnabled: boolean;
  target: ReaderJumpTarget;
  cameFromReview: boolean;
  focusLock?: ReaderFocusLock;
  onBack: () => void;
  onSelectAsset: (assetId: number) => void;
  onCardCreated: () => Promise<void>;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

function parseLocator(raw?: string): {
  section?: string;
  page?: number;
  start_ms?: number;
} {
  if (!raw) return {};
  try {
    const obj = JSON.parse(raw) as Record<string, unknown>;
    return {
      section:
        typeof obj.section === "string"
          ? obj.section
          : typeof obj.heading === "string"
            ? obj.heading
            : undefined,
      page:
        typeof obj.page === "number"
          ? obj.page
          : typeof obj.page === "string" && Number(obj.page) > 0
            ? Number(obj.page)
            : undefined,
      start_ms:
        typeof obj.start_ms === "number" ? obj.start_ms : undefined,
    };
  } catch {
    return {};
  }
}

export function Reader({
  dict,
  lang,
  aiEnabled,
  target,
  cameFromReview,
  focusLock,
  onBack,
  onSelectAsset,
  onCardCreated,
  notify,
}: ReaderProps) {
  const [asset, setAsset] = useState<AssetDetail | null>(null);
  const [siblings, setSiblings] = useState<AssetRecord[]>([]);
  const [textContent, setTextContent] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [panelOpen, setPanelOpen] = useState(true);
  const [itemType, setItemType] = useState<ItemType>("flashcard");
  const [locatorJson, setLocatorJson] = useState("{}");
  const [quote, setQuote] = useState("");
  const [prompt, setPrompt] = useState("");
  const [answer, setAnswer] = useState("");
  const [saving, setSaving] = useState(false);
  const [aiBusy, setAiBusy] = useState(false);
  const [togglingComplete, setTogglingComplete] = useState(false);

  const [readingLang, setReadingLang] = useState<string>("original");
  const [cachedLangs, setCachedLangs] = useState<string[]>([]);
  const [translationPairs, setTranslationPairs] = useState<Record<string, string> | null>(null);
  const [translationProvider, setTranslationProvider] = useState<string | null>(null);
  const [translating, setTranslating] = useState(false);
  const [bilingualStacked, setBilingualStacked] = useState(false);
  const [refreshingFormat, setRefreshingFormat] = useState(false);

  const parsedTarget = parseLocator(target.locatorJson);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    setTextContent("");
    setLocatorJson(target.locatorJson ?? "{}");
    setReadingLang("original");
    setTranslationPairs(null);
    setTranslationProvider(null);
    setCachedLangs([]);

    void (async () => {
      try {
        const detail = await api.getAssetDetail(target.assetId);
        if (cancelled) return;
        setAsset(detail);
        const [colAssets, trLangs] = await Promise.all([
          api.listAssets(detail.collection_id),
          api.listAssetTranslationLangs(detail.id).catch(() => [] as string[]),
        ]);
        if (!cancelled) {
          setSiblings(
            [...colAssets].sort((a, b) =>
              a.rel_path.toLowerCase().localeCompare(b.rel_path.toLowerCase()),
            ),
          );
          setCachedLangs(trLangs);
        }
        if (detail.asset_type === "markdown" || detail.asset_type === "html") {
          const text = await api.readAssetText(detail.id);
          if (!cancelled) setTextContent(text);
        }
      } catch (e) {
        if (!cancelled) setError(String(e));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [target.assetId, target.locatorJson]);

  function applyHighlight(
    nextQuote: string,
    nextLocator: Record<string, string | number>,
    suggestedType?: ItemType,
  ) {
    setQuote(nextQuote);
    setLocatorJson(JSON.stringify(nextLocator));
    if (suggestedType) setItemType(suggestedType);
    setPanelOpen(true);
    notify("success", dict.reader.highlightReady);
  }

  async function handleSaveCard() {
    if (!asset) return;
    if (!prompt.trim()) {
      notify("error", dict.add.missingPrompt);
      return;
    }
    if (!answer.trim()) {
      notify("error", dict.add.missingAnswer);
      return;
    }
    if (!quote.trim()) {
      notify("error", dict.add.missingQuote);
      return;
    }
    setSaving(true);
    try {
      await api.createLearningItem({
        asset_id: asset.id,
        item_type: itemType,
        prompt: prompt.trim(),
        answer: answer.trim(),
        locator_json: locatorJson.trim() || "{}",
        verbatim_quote: quote.trim(),
        origin: "human",
        verify_status: "verified",
      });
      setPrompt("");
      setAnswer("");
      setQuote("");
      notify("success", dict.add.savedMsg);
      await onCardCreated();
      const updated = await api.getAssetDetail(asset.id);
      setAsset(updated);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setSaving(false);
    }
  }

  async function handleSelectReadingLang(nextLang: string) {
    setReadingLang(nextLang);
    if (!asset || nextLang === "original") {
      setTranslationPairs(null);
      setTranslationProvider(null);
      return;
    }
    try {
      const cached = await api.getCachedTranslation(asset.id, nextLang);
      if (cached && Object.keys(cached.pairs).length > 0) {
        setTranslationPairs(cached.pairs);
        setTranslationProvider(cached.provider);
        return;
      }
      setTranslationPairs(null);
      setTranslationProvider(null);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleTranslateNow(targetLang = readingLang) {
    if (!asset || targetLang === "original" || translating) return;
    const rawMd =
      asset.asset_type === "html"
        ? textContent.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ")
        : textContent;
    const sentences = extractTranslatableSentences(rawMd);
    if (sentences.length === 0) return;
    setTranslating(true);
    try {
      const sourceLang = targetLang.startsWith("en") ? "id" : "en";
      const res = await api.translateAssetSentences(
        asset.id,
        sourceLang,
        targetLang,
        sentences,
      );
      setTranslationPairs(res.pairs);
      setTranslationProvider(res.provider);
      setCachedLangs((prev) =>
        prev.includes(res.target_lang) ? prev : [...prev, res.target_lang].sort(),
      );
      if (res.warning) {
        notify("warn", res.warning);
      } else {
        notify(
          "success",
          `${dict.reader.cachedOfflineBadge} (${res.translated_count + res.cached_count}/${res.total_requested})`,
        );
      }
    } catch (e) {
      notify("error", String(e));
    } finally {
      setTranslating(false);
    }
  }

  if (loading) {
    return <div class="sheet">{dict.common.loading}</div>;
  }

  if (error || !asset) {
    return (
      <div class="sheet stack-sm">
        <div class="empty-state">
          <h2 class="empty-title">{dict.reader.heading}</h2>
          <p class="empty-desc">{error ?? dict.reader.missingFileDesc}</p>
          <button type="button" class="btn" onClick={onBack}>
            <ArrowLeftIcon size={14} />
            {cameFromReview ? dict.reader.backToReview : dict.reader.backToLibrary}
          </button>
        </div>
      </div>
    );
  }

  return (
    <div class="stack-md">
      <div class="page-header">
        <div class="stack-sm" style={{ flex: 1, minWidth: "240px" }}>
          <div class="row-wrap">
            {!focusLock && (
              <button type="button" class="btn btn-sm" onClick={onBack}>
                <ArrowLeftIcon size={14} />
                {cameFromReview
                  ? dict.reader.backToReview
                  : dict.reader.backToLibrary}
              </button>
            )}
            <span class="badge mono">{asset.asset_type.toUpperCase()}</span>
            <span class="badge tabular">
              {formatCardsCount(lang, asset.item_count)}
            </span>
          </div>
          <h1 class="page-title">{asset.title}</h1>
          <ProvenanceBadge
            dict={dict}
            verifierOrg={asset.verifier_org}
            trustTier={asset.trust_tier}
            license={asset.license}
            domainTag={asset.domain_tag}
          />
        </div>
        <button
          type="button"
          class={`btn ${panelOpen ? "" : "btn-primary"}`}
          onClick={() => setPanelOpen((v) => !v)}
        >
          <BookmarkIcon size={14} />
          {panelOpen ? dict.reader.hideCardPanel : dict.reader.toggleCardPanel}
        </button>
      </div>

      <div class={`reader-layout ${panelOpen ? "with-panel" : ""}`}>
        <div class="sheet reader-content">
          {(() => {
            const idx = siblings.findIndex((s) => s.id === asset.id);
            const prev = idx > 0 ? siblings[idx - 1] : null;
            const next = idx >= 0 && idx < siblings.length - 1 ? siblings[idx + 1] : null;
            const isCompleted = Boolean(asset.completed_at);
            const completedThisSession = Boolean(
              focusLock &&
                asset.completed_at &&
                asset.completed_at >= focusLock.sessionStartedAt,
            );
            const showChapterNav = siblings.length > 1 && !focusLock?.singleAssetOnly;
            return (
              <div class="reader-nav-strip">
                {showChapterNav ? (
                  <>
                    <button
                      type="button"
                      class="btn btn-sm"
                      disabled={!prev}
                      onClick={() => prev && onSelectAsset(prev.id)}
                    >
                      {dict.reader.prevChapter}
                    </button>
                    <select
                      class="select reader-chapter-select"
                      value={asset.id}
                      onChange={(e) =>
                        onSelectAsset(Number((e.target as HTMLSelectElement).value))
                      }
                    >
                      {siblings.map((s, i) => (
                        <option key={s.id} value={s.id}>
                          {i + 1}/{siblings.length} — {s.title}
                        </option>
                      ))}
                    </select>
                    <button
                      type="button"
                      class="btn btn-sm"
                      disabled={!next}
                      onClick={() => next && onSelectAsset(next.id)}
                    >
                      {dict.reader.nextChapter}
                    </button>
                  </>
                ) : (
                  <span class="field-help">
                    {focusLock && !focusLock.minActiveMet
                      ? `${dict.focus.readerSessionMinWait} ${Math.ceil(focusLock.remainingMinActiveSecs / 60)}m`
                      : dict.reader.selectionHint}
                  </span>
                )}
                <button
                  type="button"
                  class={`btn btn-sm ${
                    focusLock ? (completedThisSession ? "btn-complete-done" : "btn-primary") : isCompleted ? "btn-complete-done" : ""
                  }`}
                  disabled={togglingComplete}
                  onClick={() => {
                    const nextVal = focusLock ? true : !isCompleted;
                    setTogglingComplete(true);
                    void api
                      .setAssetCompleted(asset.id, nextVal)
                      .then(() => {
                        setAsset({
                          ...asset,
                          completed_at: nextVal ? new Date().toISOString() : null,
                        });
                        notify(
                          "success",
                          focusLock
                            ? dict.focus.readerSessionDone
                            : nextVal
                              ? dict.reader.completedBadge
                              : dict.reader.markComplete,
                        );
                      })
                      .catch((e) => notify("error", String(e)))
                      .finally(() => setTogglingComplete(false));
                  }}
                >
                  <CheckIcon size={13} />
                  {focusLock
                    ? completedThisSession
                      ? dict.focus.statusCompleted
                      : dict.focus.readerSessionConfirmBtn
                    : isCompleted
                      ? dict.reader.completedBadge
                      : dict.reader.markComplete}
                </button>
              </div>
            );
          })()}

          {(asset.asset_type === "markdown" || asset.asset_type === "html") && (
            <div class="reader-lang-bar">
              <div class="row-wrap" style={{ gap: "8px" }}>
                <span class="field-help" style={{ fontWeight: 600 }}>
                  {dict.reader.readingLangLabel}:
                </span>
                <select
                  class="select"
                  style={{ width: "auto", padding: "4px 32px 4px 10px", fontSize: "12.5px" }}
                  value={readingLang}
                  onChange={(e) =>
                    void handleSelectReadingLang((e.target as HTMLSelectElement).value)
                  }
                >
                  <option value="original">{dict.reader.langOriginal}</option>
                  {[
                    { code: "id", label: "Bahasa Indonesia (id)" },
                    { code: "en", label: "English (en)" },
                    { code: "ja", label: "日本語 (ja)" },
                    { code: "es", label: "Español (es)" },
                    { code: "fr", label: "Français (fr)" },
                    { code: "de", label: "Deutsch (de)" },
                    { code: "zh-CN", label: "中文 (zh-CN)" },
                    { code: "ko", label: "한국어 (ko)" },
                    { code: "ar", label: "العربية (ar)" },
                  ].map((opt) => (
                    <option key={opt.code} value={opt.code}>
                      {opt.label}
                      {cachedLangs.includes(opt.code) ? " ✓" : ""}
                    </option>
                  ))}
                </select>
                {readingLang !== "original" && (
                  <button
                    type="button"
                    class="btn btn-primary btn-sm"
                    disabled={translating}
                    onClick={() => void handleTranslateNow(readingLang)}
                  >
                    {translating
                      ? dict.reader.translatingBtn
                      : dict.reader.translateNowBtn}
                  </button>
                )}
                {asset.asset_type === "markdown" &&
                  textContent.includes("*Source: Wikimedia (") && (
                    <button
                      type="button"
                      class="btn btn-sm"
                      disabled={refreshingFormat}
                      onClick={() => {
                        setRefreshingFormat(true);
                        void api
                          .refreshWikimediaAsset(asset.id)
                          .then((fresh) => {
                            setTextContent(fresh);
                            setTranslationPairs(null);
                            setTranslationProvider(null);
                            setReadingLang("original");
                            notify("success", dict.reader.refreshFormatDone);
                          })
                          .catch((e) => notify("error", String(e)))
                          .finally(() => setRefreshingFormat(false));
                      }}
                    >
                      {refreshingFormat
                        ? dict.reader.refreshingFormatBtn
                        : dict.reader.refreshFormatBtn}
                    </button>
                  )}
              </div>

              {readingLang !== "original" && translationPairs && (
                <div class="row-wrap" style={{ gap: "6px" }}>
                  <button
                    type="button"
                    class={`pill-mini ${!bilingualStacked ? "active" : ""}`}
                    onClick={() => setBilingualStacked(false)}
                  >
                    {dict.reader.modeHoverOriginal}
                  </button>
                  <button
                    type="button"
                    class={`pill-mini ${bilingualStacked ? "active" : ""}`}
                    onClick={() => setBilingualStacked(true)}
                  >
                    {dict.reader.modeBilingualStacked}
                  </button>
                  <span class="badge badge-tier1">
                    {dict.reader.cachedOfflineBadge}
                    {translationProvider ? ` · ${translationProvider}` : ""}
                  </span>
                </div>
              )}
              {readingLang !== "original" && translationPairs && (
                <span class="field-help" style={{ width: "100%" }}>
                  {dict.reader.hoverTip}
                </span>
              )}
            </div>
          )}

          {asset.asset_type === "markdown" && (
            <MarkdownView
              dict={dict}
              content={textContent}
              initialSection={parsedTarget.section}
              translationPairs={readingLang !== "original" ? translationPairs : null}
              readingLang={readingLang}
              bilingualStacked={bilingualStacked}
              onHighlight={({ quote: q, locator }) => applyHighlight(q, locator)}
            />
          )}

          {asset.asset_type === "html" && (
            <MarkdownView
              dict={dict}
              content={textContent.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ")}
              translationPairs={readingLang !== "original" ? translationPairs : null}
              readingLang={readingLang}
              bilingualStacked={bilingualStacked}
              onHighlight={({ quote: q, locator }) => applyHighlight(q, locator)}
            />
          )}

          {asset.asset_type === "pdf" && (
            <PdfViewer
              dict={dict}
              assetId={asset.id}
              initialPage={parsedTarget.page}
              onHighlight={({ quote: q, locator }) => applyHighlight(q, locator)}
            />
          )}

          {(asset.asset_type === "audio" || asset.asset_type === "video") && (
            <MediaPlayer
              dict={dict}
              assetId={asset.id}
              assetType={asset.asset_type}
              title={asset.title}
              initialStartMs={parsedTarget.start_ms}
              onBookmark={({ quote: q, locator, itemType: t }) =>
                applyHighlight(q, locator, t)
              }
            />
          )}

          {!["markdown", "html", "pdf", "audio", "video"].includes(
            asset.asset_type,
          ) && <p class="empty-desc">{dict.reader.unsupportedFormat}</p>}
        </div>

        {panelOpen && (
          <div
            class="sheet stack-sm reader-card-panel"
            onKeyDown={(e) => {
              if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
                e.preventDefault();
                void handleSaveCard();
              }
            }}
          >
            <h2 class="empty-title" style={{ fontSize: "15.5px" }}>
              {dict.reader.cardPanelTitle}
            </h2>

            <div class="field">
              <label class="field-label">{dict.add.itemTypeLabel}</label>
              <select
                class="select"
                value={itemType}
                onChange={(e) =>
                  setItemType(
                    (e.target as HTMLSelectElement).value as ItemType,
                  )
                }
              >
                <option value="flashcard">{dict.itemTypes.flashcard}</option>
                <option value="cloze">{dict.itemTypes.cloze}</option>
                <option value="listening">{dict.itemTypes.listening}</option>
                <option value="coding">{dict.itemTypes.coding}</option>
              </select>
            </div>

            <div class="field">
              <label class="field-label">{dict.review.locatorLabel} (JSON)</label>
              <input
                class="input mono"
                value={locatorJson}
                onInput={(e) =>
                  setLocatorJson((e.target as HTMLInputElement).value)
                }
              />
            </div>

            <div class="field">
              <label class="field-label">{dict.add.quoteLabel}</label>
              <textarea
                class="textarea"
                style={{ minHeight: "72px" }}
                placeholder={dict.add.quotePlaceholder}
                value={quote}
                onInput={(e) =>
                  setQuote((e.target as HTMLTextAreaElement).value)
                }
              />
            </div>

            <div class="field">
              <label class="field-label">{dict.add.promptLabel}</label>
              <div class="row-wrap" style={{ gap: "6px" }}>
                <span class="field-help">{dict.reader.scenarioTemplatesLabel}:</span>
                {[
                  {
                    label: dict.reader.tplVulnFix,
                    text: "Given this risk/pattern, what fails and how do you fix it safely?",
                  },
                  {
                    label: dict.reader.tplWhenApply,
                    text: "In a real-world case, when should this control/method be applied instead of the naive default?",
                  },
                  {
                    label: dict.reader.tplMisconception,
                    text: "What common mistake breaks this concept in practice, and how do you verify it won't happen?",
                  },
                ].map((tpl) => (
                  <button
                    key={tpl.label}
                    type="button"
                    class="pill-mini"
                    onClick={() => setPrompt(tpl.text)}
                  >
                    {tpl.label}
                  </button>
                ))}
              </div>
              <textarea
                class="textarea"
                style={{ minHeight: "72px" }}
                placeholder={dict.add.promptPlaceholder}
                value={prompt}
                onInput={(e) =>
                  setPrompt((e.target as HTMLTextAreaElement).value)
                }
              />
            </div>

            <div class="field">
              <label class="field-label">{dict.add.answerLabel}</label>
              <textarea
                class="textarea"
                style={{ minHeight: "72px" }}
                placeholder={dict.add.answerPlaceholder}
                value={answer}
                onInput={(e) =>
                  setAnswer((e.target as HTMLTextAreaElement).value)
                }
              />
            </div>

            <button
              type="button"
              class="btn btn-primary"
              disabled={saving}
              onClick={() => void handleSaveCard()}
            >
              {dict.reader.saveCardBtn}{" "}
              <span
                class="kbd"
                style={{
                  background: "rgba(255,255,255,0.16)",
                  borderColor: "transparent",
                  color: "inherit",
                }}
              >
                {dict.add.submitHint}
              </span>
            </button>

            {aiEnabled &&
              (asset.asset_type === "markdown" ||
                asset.asset_type === "html") && (
                <button
                  type="button"
                  class="btn btn-sm"
                  disabled={aiBusy}
                  onClick={() => {
                    setAiBusy(true);
                    void api
                      .generateAiDrafts(asset.id)
                      .then(async (rep) => {
                        notify(
                          "success",
                          `${dict.reader.aiDraftResult}: ${rep.created_drafts} (${rep.rejected_ungrounded} ${dict.reader.aiRejectedLabel})`,
                        );
                        await onCardCreated();
                      })
                      .catch((e) => notify("error", String(e)))
                      .finally(() => setAiBusy(false));
                  }}
                >
                  {aiBusy ? dict.reader.aiDrafting : dict.reader.aiDraftBtn}
                </button>
              )}
          </div>
        )}
      </div>
    </div>
  );
}
