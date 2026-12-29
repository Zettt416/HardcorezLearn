import { useEffect, useState } from "preact/hooks";
import { api } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import type {
  AssetRecord,
  CollectionRecord,
  ItemType,
  SourceRecord,
} from "../types";
import { ProvenanceBadge } from "../components/ProvenanceBadge";

interface AddCardProps {
  dict: TranslationDict;
  sources: SourceRecord[];
  onCreated: () => Promise<void>;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

export function AddCard({ dict, sources, onCreated, notify }: AddCardProps) {
  const [sourceId, setSourceId] = useState<number>(
    () => sources.find((s) => s.collection_count > 0)?.id ?? sources[0]?.id ?? 0,
  );
  const [collections, setCollections] = useState<CollectionRecord[]>([]);
  const [collectionId, setCollectionId] = useState<number>(0);
  const [assets, setAssets] = useState<AssetRecord[]>([]);
  const [assetId, setAssetId] = useState<number>(0);

  const [showNewCol, setShowNewCol] = useState(false);
  const [newColTitle, setNewColTitle] = useState("");
  const [newColVersion, setNewColVersion] = useState("");

  const [showNewAsset, setShowNewAsset] = useState(false);
  const [newAssetTitle, setNewAssetTitle] = useState("");
  const [newAssetPath, setNewAssetPath] = useState("");
  const [newAssetType, setNewAssetType] = useState("markdown");

  const [itemType, setItemType] = useState<ItemType>("flashcard");
  const [locatorSection, setLocatorSection] = useState("");
  const [locatorPage, setLocatorPage] = useState("");
  const [prompt, setPrompt] = useState("");
  const [answer, setAnswer] = useState("");
  const [quote, setQuote] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (sources.length === 0) return;
    const stillValid = sourceId && sources.some((s) => s.id === sourceId);
    if (!stillValid) {
      setSourceId(sources.find((s) => s.collection_count > 0)?.id ?? sources[0].id);
    }
  }, [sources]);

  useEffect(() => {
    if (!sourceId) return;
    void api.listCollections(sourceId).then((cols) => {
      setCollections(cols);
      setCollectionId(cols[0]?.id ?? 0);
    });
  }, [sourceId]);

  useEffect(() => {
    if (!collectionId) {
      setAssets([]);
      setAssetId(0);
      return;
    }
    void api.listAssets(collectionId).then((list) => {
      setAssets(list);
      setAssetId(list[0]?.id ?? 0);
    });
  }, [collectionId]);

  const selectedSource = sources.find((s) => s.id === sourceId) ?? null;

  function buildLocatorJson(): string {
    const obj: Record<string, string | number> = {};
    if (locatorSection.trim()) obj.section = locatorSection.trim();
    if (locatorPage.trim()) {
      const p = Number(locatorPage.trim());
      obj.page = Number.isFinite(p) && p > 0 ? p : locatorPage.trim();
    }
    return JSON.stringify(obj);
  }

  async function handleCreateCollection() {
    if (!sourceId || !newColTitle.trim()) return;
    try {
      const id = await api.createCollection({
        source_id: sourceId,
        title: newColTitle.trim(),
        external_id: null,
        version_label: newColVersion.trim() || null,
        local_root_path: null,
      });
      const cols = await api.listCollections(sourceId);
      setCollections(cols);
      setCollectionId(id);
      setNewColTitle("");
      setNewColVersion("");
      setShowNewCol(false);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleCreateAsset() {
    if (!collectionId || !newAssetTitle.trim() || !newAssetPath.trim()) return;
    try {
      const id = await api.createAsset({
        collection_id: collectionId,
        title: newAssetTitle.trim(),
        asset_type: newAssetType,
        rel_path: newAssetPath.trim(),
        checksum_sha256: null,
        meta_json: null,
        index_body: null,
        index_locator: null,
      });
      const list = await api.listAssets(collectionId);
      setAssets(list);
      setAssetId(id);
      setNewAssetTitle("");
      setNewAssetPath("");
      setShowNewAsset(false);
    } catch (e) {
      notify("error", String(e));
    }
  }

  async function handleSubmit() {
    if (!assetId) {
      notify("error", dict.add.missingAsset);
      return;
    }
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
    setBusy(true);
    try {
      await api.createLearningItem({
        asset_id: assetId,
        item_type: itemType,
        prompt: prompt.trim(),
        answer: answer.trim(),
        locator_json: buildLocatorJson(),
        verbatim_quote: quote.trim(),
        origin: "human",
        verify_status: "verified",
      });
      setPrompt("");
      setAnswer("");
      setQuote("");
      setLocatorSection("");
      setLocatorPage("");
      notify("success", dict.add.savedMsg);
      await onCreated();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div class="stack-md">
      <div class="page-title-block">
        <h1 class="page-title">{dict.add.heading}</h1>
        <p class="page-subtitle">{dict.add.subtitle}</p>
      </div>

      <div class="composer-layout">
        <div
          class="sheet stack-md"
          onKeyDown={(e) => {
            if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
              e.preventDefault();
              void handleSubmit();
            }
          }}
        >
          <div class="field">
            <label class="field-label" for="add-source">
              {dict.add.sourceLabel}
            </label>
            <select
              id="add-source"
              class="select"
              value={sourceId}
              onChange={(e) =>
                setSourceId(Number((e.target as HTMLSelectElement).value))
              }
            >
              {sources.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name} — {s.verifier_org}
                </option>
              ))}
            </select>
          </div>

          <div class="form-grid-2">
            <div class="field">
              <div class="field-header">
                <label class="field-label" for="add-col">
                  {dict.add.collectionLabel}
                </label>
                <button
                  type="button"
                  class="link-action"
                  onClick={() => setShowNewCol((v) => !v)}
                >
                  {dict.add.quickAddCollection}
                </button>
              </div>
              <select
                id="add-col"
                class="select"
                value={collectionId}
                onChange={(e) =>
                  setCollectionId(Number((e.target as HTMLSelectElement).value))
                }
              >
                {collections.length === 0 ? (
                  <option value={0}>{dict.add.noCollections}</option>
                ) : (
                  collections.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.title}
                    </option>
                  ))
                )}
              </select>
              {showNewCol && (
                <div class="inline-add-box">
                  <input
                    class="input"
                    placeholder={dict.add.collectionTitlePlaceholder}
                    value={newColTitle}
                    onInput={(e) =>
                      setNewColTitle((e.target as HTMLInputElement).value)
                    }
                  />
                  <input
                    class="input"
                    placeholder={dict.add.collectionVersionPlaceholder}
                    value={newColVersion}
                    onInput={(e) =>
                      setNewColVersion((e.target as HTMLInputElement).value)
                    }
                  />
                  <div class="row-wrap">
                    <button
                      type="button"
                      class="btn btn-primary btn-sm"
                      onClick={() => void handleCreateCollection()}
                    >
                      {dict.add.saveInline}
                    </button>
                    <button
                      type="button"
                      class="btn btn-sm"
                      onClick={() => setShowNewCol(false)}
                    >
                      {dict.add.cancelInline}
                    </button>
                  </div>
                </div>
              )}
            </div>

            <div class="field">
              <div class="field-header">
                <label class="field-label" for="add-asset">
                  {dict.add.assetLabel}
                </label>
                <button
                  type="button"
                  class="link-action"
                  disabled={!collectionId}
                  onClick={() => setShowNewAsset((v) => !v)}
                >
                  {dict.add.quickAddAsset}
                </button>
              </div>
              <select
                id="add-asset"
                class="select"
                value={assetId}
                onChange={(e) =>
                  setAssetId(Number((e.target as HTMLSelectElement).value))
                }
              >
                {assets.length === 0 ? (
                  <option value={0}>{dict.add.noAssets}</option>
                ) : (
                  assets.map((a) => (
                    <option key={a.id} value={a.id}>
                      {a.title}
                    </option>
                  ))
                )}
              </select>
              {showNewAsset && (
                <div class="inline-add-box">
                  <input
                    class="input"
                    placeholder={dict.add.assetTitlePlaceholder}
                    value={newAssetTitle}
                    onInput={(e) =>
                      setNewAssetTitle((e.target as HTMLInputElement).value)
                    }
                  />
                  <input
                    class="input mono"
                    placeholder={dict.add.assetPathPlaceholder}
                    value={newAssetPath}
                    onInput={(e) =>
                      setNewAssetPath((e.target as HTMLInputElement).value)
                    }
                  />
                  <select
                    class="select"
                    value={newAssetType}
                    onChange={(e) =>
                      setNewAssetType((e.target as HTMLSelectElement).value)
                    }
                  >
                    <option value="markdown">Markdown</option>
                    <option value="pdf">PDF</option>
                    <option value="html">HTML</option>
                    <option value="audio">Audio</option>
                    <option value="video">Video</option>
                    <option value="coding_task">Coding Task</option>
                  </select>
                  <div class="row-wrap">
                    <button
                      type="button"
                      class="btn btn-primary btn-sm"
                      onClick={() => void handleCreateAsset()}
                    >
                      {dict.add.saveInline}
                    </button>
                    <button
                      type="button"
                      class="btn btn-sm"
                      onClick={() => setShowNewAsset(false)}
                    >
                      {dict.add.cancelInline}
                    </button>
                  </div>
                </div>
              )}
            </div>
          </div>

          <div class="form-grid-3">
            <div class="field">
              <label class="field-label" for="add-type">
                {dict.add.itemTypeLabel}
              </label>
              <select
                id="add-type"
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
              <label class="field-label" for="add-section">
                {dict.add.locatorSectionLabel}
              </label>
              <input
                id="add-section"
                class="input"
                placeholder="e.g., Section 2.1"
                value={locatorSection}
                onInput={(e) =>
                  setLocatorSection((e.target as HTMLInputElement).value)
                }
              />
            </div>
            <div class="field">
              <label class="field-label" for="add-page">
                {dict.add.locatorPageLabel}
              </label>
              <input
                id="add-page"
                class="input tabular"
                placeholder="e.g., 14"
                value={locatorPage}
                onInput={(e) =>
                  setLocatorPage((e.target as HTMLInputElement).value)
                }
              />
            </div>
          </div>

          <div class="field">
            <label class="field-label" for="add-prompt">
              {dict.add.promptLabel}
            </label>
            <textarea
              id="add-prompt"
              class="textarea"
              placeholder={dict.add.promptPlaceholder}
              value={prompt}
              onInput={(e) =>
                setPrompt((e.target as HTMLTextAreaElement).value)
              }
            />
          </div>

          <div class="field">
            <label class="field-label" for="add-answer">
              {dict.add.answerLabel}
            </label>
            <textarea
              id="add-answer"
              class="textarea"
              placeholder={dict.add.answerPlaceholder}
              value={answer}
              onInput={(e) =>
                setAnswer((e.target as HTMLTextAreaElement).value)
              }
            />
          </div>

          <div class="field">
            <label class="field-label" for="add-quote">
              {dict.add.quoteLabel}
            </label>
            <textarea
              id="add-quote"
              class="textarea"
              placeholder={dict.add.quotePlaceholder}
              value={quote}
              onInput={(e) =>
                setQuote((e.target as HTMLTextAreaElement).value)
              }
            />
          </div>

          <div class="row-wrap">
            <button
              type="button"
              class="btn btn-primary"
              disabled={busy}
              onClick={() => void handleSubmit()}
            >
              {dict.add.submitBtn}{" "}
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
          </div>
        </div>

        <div class="sheet stack-md composer-preview">
          <p class="section-label">{dict.add.previewHeading}</p>
          {selectedSource && (
            <ProvenanceBadge
              dict={dict}
              verifierOrg={selectedSource.verifier_org}
              trustTier={selectedSource.trust_tier}
              license={selectedSource.license}
              domainTag={selectedSource.domain_tag}
              locatorJson={buildLocatorJson()}
            />
          )}
          <div class="stack-sm">
            <p class={`preview-prompt ${prompt.trim() ? "" : "preview-placeholder"}`}>
              {prompt.trim() || dict.add.previewPromptEmpty}
            </p>
            <p class="section-label" style={{ marginTop: "10px" }}>
              {dict.review.answerHeading}
            </p>
            <p class={`answer-text ${answer.trim() ? "" : "preview-placeholder"}`} style={{ fontSize: "14px" }}>
              {answer.trim() || dict.add.previewAnswerEmpty}
            </p>
          </div>
          <div class="quote-box">
            <p class="section-label">{dict.review.verbatimHeading}</p>
            <p class={`quote-text ${quote.trim() ? "" : "preview-placeholder"}`}>
              {quote.trim() ? `“${quote.trim()}”` : dict.add.previewQuoteEmpty}
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
