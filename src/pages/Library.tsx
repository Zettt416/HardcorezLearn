import { useEffect, useState } from "preact/hooks";
import { api, isTauriRuntime } from "../api/client";
import type { TranslationDict } from "../i18n/en";
import { domainLabel, formatCardsCount, formatLocator } from "../i18n";
import type {
  AssetDetail,
  CatalogChannel,
  CatalogDownloadProgress,
  CatalogEntry,
  CollectionRecord,
  CustomRepoPreview,
  FtsSearchHit,
  ImportReport,
  KolibriChannelSummary,
  Language,
  OerBookSummary,
  SourceRecord,
  WikimediaPreview,
  WikimediaSearchHit,
} from "../types";
import { ProvenanceBadge } from "../components/ProvenanceBadge";
import { MarkdownView } from "../components/reader/MarkdownView";
import {
  ArrowUpRightIcon,
  CheckIcon,
  FolderIcon,
  SearchIcon,
  UploadIcon,
} from "../components/Icons";

interface LibraryProps {
  dict: TranslationDict;
  lang: Language;
  sources: SourceRecord[];
  initialTab?: LibraryTab;
  onOpenAsset: (assetId: number, locatorJson?: string) => void;
  onRefresh: () => Promise<void>;
  notify: (kind: "success" | "error" | "warn", msg: string) => void;
}

type LibraryTab = "library" | "download" | "import";

function formatSize(bytes?: number | null): string | null {
  if (!bytes || !Number.isFinite(bytes)) return null;
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function sizeFromMeta(metaJson: string | null): string | null {
  if (!metaJson) return null;
  try {
    const obj = JSON.parse(metaJson) as { size_bytes?: number };
    return formatSize(obj.size_bytes);
  } catch {
    return null;
  }
}

export function Library({
  dict,
  lang,
  sources,
  initialTab,
  onOpenAsset,
  onRefresh,
  notify,
}: LibraryProps) {
  const [tab, setTab] = useState<LibraryTab>(initialTab ?? "library");

  useEffect(() => {
    if (initialTab) setTab(initialTab);
  }, [initialTab]);

  // Offline library state
  const [domainFilter, setDomainFilter] = useState("all");
  const [sourceFilter, setSourceFilter] = useState<number | undefined>(undefined);
  const [search, setSearch] = useState("");
  const [assets, setAssets] = useState<AssetDetail[]>([]);
  const [loading, setLoading] = useState(true);
  const [confirmDeleteId, setConfirmDeleteId] = useState<number | null>(null);

  // Global FTS5 search state
  const [ftsQuery, setFtsQuery] = useState("");
  const [ftsHits, setFtsHits] = useState<FtsSearchHit[] | null>(null);
  const [ftsBusy, setFtsBusy] = useState(false);

  // Verified Course Catalog & Selective Downloader state
  const [channels, setChannels] = useState<CatalogChannel[]>([]);
  const [catalogDomain, setCatalogDomain] = useState("all");
  const [expandedChannelId, setExpandedChannelId] = useState<string | null>(null);
  const [entries, setEntries] = useState<CatalogEntry[]>([]);
  const [entryFilter, setEntryFilter] = useState("");
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [catalogBusy, setCatalogBusy] = useState(false);
  const [downloadBusy, setDownloadBusy] = useState(false);
  const [activeDlChannel, setActiveDlChannel] = useState<string | null>(null);
  const [progress, setProgress] = useState<CatalogDownloadProgress | null>(null);

  // Open Textbook Library state
  const [oerQuery, setOerQuery] = useState("security");
  const [oerBooks, setOerBooks] = useState<OerBookSummary[] | null>(null);
  const [oerBusy, setOerBusy] = useState(false);
  const [savingPdfId, setSavingPdfId] = useState<string | null>(null);

  // Custom public GitHub docs repo state
  const [customRepo, setCustomRepo] = useState("");
  const [customBranch, setCustomBranch] = useState("");
  const [customSubpath, setCustomSubpath] = useState("");
  const [customColTitle, setCustomColTitle] = useState("");

  // Instant Wikimedia Topic Pull state
  const [wmSite, setWmSite] = useState<"wikibooks" | "wikipedia">("wikibooks");
  const [wmLang, setWmLang] = useState("en");
  const [wmQuery, setWmQuery] = useState("");
  const [wmHits, setWmHits] = useState<WikimediaSearchHit[] | null>(null);
  const [wmBusy, setWmBusy] = useState(false);

  // Live preview states (read-only, zero disk write until saved)
  const [wmPreviewKey, setWmPreviewKey] = useState<string | null>(null);
  const [wmPreviewData, setWmPreviewData] = useState<WikimediaPreview | null>(null);
  const [wmPreviewBusy, setWmPreviewBusy] = useState(false);

  const [entryPreviewId, setEntryPreviewId] = useState<string | null>(null);
  const [entryPreviewMd, setEntryPreviewMd] = useState<string | null>(null);
  const [entryPreviewBusy, setEntryPreviewBusy] = useState(false);

  const [customPreview, setCustomPreview] = useState<CustomRepoPreview | null>(null);
  const [customPreviewBusy, setCustomPreviewBusy] = useState(false);
  const [customFilePreviewUrl, setCustomFilePreviewUrl] = useState<string | null>(null);
  const [customFilePreviewMd, setCustomFilePreviewMd] = useState<string | null>(null);
  const [customFilePreviewBusy, setCustomFilePreviewBusy] = useState(false);

  async function toggleWikimediaPreview(hit: WikimediaSearchHit) {
    const key = `${hit.site}:${hit.lang}:${hit.title}`;
    if (wmPreviewKey === key) {
      setWmPreviewKey(null);
      setWmPreviewData(null);
      return;
    }
    setWmPreviewKey(key);
    setWmPreviewData(null);
    setWmPreviewBusy(true);
    try {
      const data = await api.previewWikimediaTopic(hit.site, hit.lang, hit.title);
      setWmPreviewData(data);
    } catch (e) {
      notify("error", String(e));
      setWmPreviewKey(null);
    } finally {
      setWmPreviewBusy(false);
    }
  }

  async function toggleEntryPreview(entry: CatalogEntry) {
    if (entryPreviewId === entry.id) {
      setEntryPreviewId(null);
      setEntryPreviewMd(null);
      return;
    }
    setEntryPreviewId(entry.id);
    setEntryPreviewMd(null);
    setEntryPreviewBusy(true);
    try {
      const md = await api.previewCatalogEntry(entry.download_url);
      setEntryPreviewMd(md);
    } catch (e) {
      notify("error", String(e));
      setEntryPreviewId(null);
    } finally {
      setEntryPreviewBusy(false);
    }
  }

  async function handlePreviewCustomRepo() {
    if (!customRepo.trim()) return;
    setCustomPreviewBusy(true);
    setCustomFilePreviewUrl(null);
    setCustomFilePreviewMd(null);
    try {
      const res = await api.previewCustomGithubRepo({
        repoInput: customRepo.trim(),
        branch: customBranch.trim() || undefined,
        subpath: customSubpath.trim() || undefined,
      });
      setCustomPreview(res);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setCustomPreviewBusy(false);
    }
  }

  async function toggleCustomFilePreview(entry: CatalogEntry) {
    if (customFilePreviewUrl === entry.download_url) {
      setCustomFilePreviewUrl(null);
      setCustomFilePreviewMd(null);
      return;
    }
    setCustomFilePreviewUrl(entry.download_url);
    setCustomFilePreviewMd(null);
    setCustomFilePreviewBusy(true);
    try {
      const md = await api.previewCatalogEntry(entry.download_url);
      setCustomFilePreviewMd(md);
    } catch (e) {
      notify("error", String(e));
      setCustomFilePreviewUrl(null);
    } finally {
      setCustomFilePreviewBusy(false);
    }
  }

  async function runWikimediaSearch(
    site: "wikibooks" | "wikipedia" = wmSite,
    query: string = wmQuery,
    langStr: string = wmLang,
  ) {
    if (!query.trim()) return;
    setWmBusy(true);
    try {
      const hits = await api.searchWikimediaTopics(site, langStr, query.trim());
      setWmHits(hits);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setWmBusy(false);
    }
  }

  async function handleSaveWikimedia(
    hit: WikimediaSearchHit,
    includeSubpages: boolean,
  ) {
    setDownloadBusy(true);
    setProgress(null);
    try {
      const rep = await api.saveWikimediaOffline({
        site: hit.site,
        lang: hit.lang,
        title: hit.title,
        includeSubpages,
      });
      notify(
        "success",
        `${dict.library.importResult}: ${rep.imported} (${rep.skipped_duplicates} ${dict.library.importDupes})`,
      );
      await onRefresh();
      await loadAssets();
      if (rep.asset_ids.length > 0) {
        onOpenAsset(rep.asset_ids[0]);
      }
    } catch (e) {
      notify("error", String(e));
    } finally {
      setDownloadBusy(false);
      setProgress(null);
    }
  }

  // Local Pack Import state
  const [impSourceId, setImpSourceId] = useState<number>(sources[0]?.id ?? 0);
  const [impCollections, setImpCollections] = useState<CollectionRecord[]>([]);
  const [impColId, setImpColId] = useState<number>(0);
  const [showNewCol, setShowNewCol] = useState(false);
  const [newColTitle, setNewColTitle] = useState("");
  const [newColVersion, setNewColVersion] = useState("");
  const [importBusy, setImportBusy] = useState(false);
  const [lastReport, setLastReport] = useState<ImportReport | null>(null);

  // Kolibri bridge state
  const [kolibriDir, setKolibriDir] = useState("");
  const [kolibriChannels, setKolibriChannels] = useState<KolibriChannelSummary[] | null>(null);
  const [kolibriBusy, setKolibriBusy] = useState(false);

  async function refreshChannels() {
    const list = await api.listCatalogChannels();
    setChannels(list);
  }

  useEffect(() => {
    void refreshChannels();
    let unlisten: (() => void) | null = null;
    void api.onCatalogProgress((p) => setProgress(p)).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  useEffect(() => {
    if (!impSourceId && sources.length > 0) setImpSourceId(sources[0].id);
  }, [sources]);

  useEffect(() => {
    if (!impSourceId) return;
    void api.listCollections(impSourceId).then((cols) => {
      setImpCollections(cols);
      setImpColId(cols[0]?.id ?? 0);
    });
  }, [impSourceId]);

  async function loadAssets(domain = domainFilter, sid = sourceFilter) {
    setLoading(true);
    try {
      const list = await api.listAssetsDetailed(domain, sid);
      setAssets(list);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadAssets(domainFilter, sourceFilter);
  }, [domainFilter, sourceFilter]);

  async function handleFtsSearch() {
    if (!ftsQuery.trim()) {
      setFtsHits(null);
      return;
    }
    setFtsBusy(true);
    try {
      setFtsHits(await api.searchFts(ftsQuery.trim(), 25));
    } catch (e) {
      notify("error", String(e));
    } finally {
      setFtsBusy(false);
    }
  }

  async function handleToggleChapters(chId: string) {
    if (expandedChannelId === chId) {
      setExpandedChannelId(null);
      return;
    }
    setExpandedChannelId(chId);
    setCatalogBusy(true);
    setEntries([]);
    setEntryFilter("");
    setSelectedIds(new Set());
    try {
      const list = await api.fetchChannelEntries(chId);
      setEntries(list);
    } catch (e) {
      notify("error", String(e));
    } finally {
      setCatalogBusy(false);
    }
  }

  async function handleSaveFullCourse(chId: string) {
    setDownloadBusy(true);
    setActiveDlChannel(chId);
    setProgress(null);
    try {
      const report = await api.downloadFullCourse(chId);
      setLastReport(report);
      notify(
        "success",
        `${dict.library.importResult}: ${report.imported} (${report.skipped_duplicates} ${dict.library.importDupes})`,
      );
      await onRefresh();
      await loadAssets();
      await refreshChannels();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setDownloadBusy(false);
      setActiveDlChannel(null);
      setProgress(null);
    }
  }

  async function handleDownloadSelected() {
    if (!expandedChannelId) return;
    const picked = entries.filter((e) => selectedIds.has(e.id));
    if (picked.length === 0) return;
    setDownloadBusy(true);
    setActiveDlChannel(expandedChannelId);
    setProgress(null);
    try {
      const report = await api.downloadCatalogEntries(expandedChannelId, picked);
      setLastReport(report);
      notify(
        "success",
        `${dict.library.importResult}: ${report.imported} (${report.skipped_duplicates} ${dict.library.importDupes})`,
      );
      setSelectedIds(new Set());
      await onRefresh();
      await loadAssets();
      await refreshChannels();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setDownloadBusy(false);
      setActiveDlChannel(null);
      setProgress(null);
    }
  }

  async function handleSearchOer() {
    setOerBusy(true);
    try {
      setOerBooks(await api.searchOpenTextbooks(oerQuery));
    } catch (e) {
      notify("error", String(e));
    } finally {
      setOerBusy(false);
    }
  }

  async function handleCreateCol() {
    if (!impSourceId || !newColTitle.trim()) return;
    try {
      const id = await api.createCollection({
        source_id: impSourceId,
        title: newColTitle.trim(),
        external_id: null,
        version_label: newColVersion.trim() || null,
        local_root_path: null,
      });
      const cols = await api.listCollections(impSourceId);
      setImpCollections(cols);
      setImpColId(id);
      setNewColTitle("");
      setNewColVersion("");
      setShowNewCol(false);
    } catch (e) {
      notify("error", String(e));
    }
  }

  function mergeReports(a: ImportReport, b: ImportReport): ImportReport {
    return {
      imported: a.imported + b.imported,
      skipped_duplicates: a.skipped_duplicates + b.skipped_duplicates,
      skipped_unsupported: a.skipped_unsupported + b.skipped_unsupported,
      asset_ids: [...a.asset_ids, ...b.asset_ids],
    };
  }

  async function handleImportFiles() {
    if (!isTauriRuntime) {
      notify("warn", dict.library.browserImportDisabled);
      return;
    }
    if (!impSourceId || !impColId) {
      notify("warn", dict.library.needCollection);
      return;
    }
    setImportBusy(true);
    try {
      const paths = await api.pickImportFiles();
      if (paths.length === 0) return;
      const zips = paths.filter((p) => p.toLowerCase().endsWith(".zip"));
      const regular = paths.filter((p) => !p.toLowerCase().endsWith(".zip"));
      let combined: ImportReport = {
        imported: 0,
        skipped_duplicates: 0,
        skipped_unsupported: 0,
        asset_ids: [],
      };
      if (regular.length > 0) {
        combined = mergeReports(
          combined,
          await api.importLocalFiles(impSourceId, impColId, regular),
        );
      }
      for (const z of zips) {
        combined = mergeReports(
          combined,
          await api.importLocalZip(impSourceId, impColId, z),
        );
      }
      setLastReport(combined);
      notify(
        "success",
        `${dict.library.importResult}: ${combined.imported} (${combined.skipped_duplicates} ${dict.library.importDupes}, ${combined.skipped_unsupported} ${dict.library.importUnsupported})`,
      );
      await onRefresh();
      await loadAssets();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setImportBusy(false);
    }
  }

  async function handleImportFolder() {
    if (!isTauriRuntime) {
      notify("warn", dict.library.browserImportDisabled);
      return;
    }
    if (!impSourceId || !impColId) {
      notify("warn", dict.library.needCollection);
      return;
    }
    setImportBusy(true);
    try {
      const folder = await api.pickImportFolder();
      if (!folder) return;
      const report = await api.importLocalFolder(impSourceId, impColId, folder);
      setLastReport(report);
      notify(
        "success",
        `${dict.library.importResult}: ${report.imported} (${report.skipped_duplicates} ${dict.library.importDupes}, ${report.skipped_unsupported} ${dict.library.importUnsupported})`,
      );
      await onRefresh();
      await loadAssets();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setImportBusy(false);
    }
  }

  async function handleImportImscc() {
    if (!isTauriRuntime) {
      notify("warn", dict.library.browserImportDisabled);
      return;
    }
    setImportBusy(true);
    try {
      const file = await api.pickImsccFile();
      if (!file) return;
      const report = await api.importImsccPackage(file);
      setLastReport(report);
      notify(
        "success",
        `${dict.library.importResult}: ${report.imported} (${report.skipped_duplicates} ${dict.library.importDupes}, ${report.skipped_unsupported} ${dict.library.importUnsupported})`,
      );
      await onRefresh();
      await loadAssets();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setImportBusy(false);
    }
  }

  async function handlePickKolibriFolder() {
    if (!isTauriRuntime) {
      notify("warn", dict.library.browserImportDisabled);
      return;
    }
    const dir = await api.pickImportFolder();
    if (!dir) return;
    setKolibriDir(dir);
    setKolibriBusy(true);
    try {
      setKolibriChannels(await api.scanKolibriChannels(dir));
    } catch (e) {
      notify("error", String(e));
    } finally {
      setKolibriBusy(false);
    }
  }

  async function handleScanKolibri() {
    if (!kolibriDir.trim()) return;
    setKolibriBusy(true);
    try {
      setKolibriChannels(await api.scanKolibriChannels(kolibriDir.trim()));
    } catch (e) {
      notify("error", String(e));
    } finally {
      setKolibriBusy(false);
    }
  }

  async function handleImportKolibriChannel(channelId: string) {
    setKolibriBusy(true);
    try {
      const report = await api.importKolibriChannel(kolibriDir.trim(), channelId, 25);
      setLastReport(report);
      notify(
        "success",
        `${dict.library.importResult}: ${report.imported} (${report.skipped_duplicates} ${dict.library.importDupes}, ${report.skipped_unsupported} ${dict.library.importUnsupported})`,
      );
      await onRefresh();
      await loadAssets();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setKolibriBusy(false);
    }
  }

  async function handleDelete(assetId: number) {
    try {
      await api.deleteAsset(assetId);
      setConfirmDeleteId(null);
      await onRefresh();
      await loadAssets();
    } catch (e) {
      notify("error", String(e));
    }
  }

  const q = search.trim().toLowerCase();
  const visibleAssets = q
    ? assets.filter((a) =>
        `${a.title} ${a.source_name} ${a.collection_title} ${a.verifier_org}`
          .toLowerCase()
          .includes(q),
      )
    : assets;

  const ef = entryFilter.trim().toLowerCase();
  const visibleEntries = ef
    ? entries.filter((e) => `${e.title} ${e.filename}`.toLowerCase().includes(ef))
    : entries;

  const visibleChannels =
    catalogDomain === "all"
      ? channels
      : channels.filter((c) => c.domain_tag === catalogDomain);

  const domains = [
    { key: "all", label: dict.domains.all },
    { key: "cybersecurity", label: dict.domains.cybersecurity },
    { key: "stem", label: dict.domains.stem },
    { key: "language", label: dict.domains.language },
  ];

  return (
    <div class="stack-md">
      <div class="page-header">
        <div class="page-title-block">
          <h1 class="page-title">{dict.library.heading}</h1>
          <p class="page-subtitle">{dict.library.subtitle}</p>
        </div>
        <div class="pill-group" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={tab === "library"}
            class={`pill ${tab === "library" ? "active" : ""}`}
            onClick={() => setTab("library")}
          >
            {dict.library.tabMyLibrary}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "download"}
            class={`pill ${tab === "download" ? "active" : ""}`}
            onClick={() => setTab("download")}
          >
            {dict.library.tabDownload}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "import"}
            class={`pill ${tab === "import" ? "active" : ""}`}
            onClick={() => setTab("import")}
          >
            {dict.library.tabImport}
          </button>
        </div>
      </div>

      {tab === "library" && (
        <div class="stack-md">
          <div class="sheet stack-sm">
            <p class="section-label" style={{ margin: 0 }}>
              {dict.library.ftsHeading}
            </p>
            <div class="row-wrap">
              <input
                class="input"
                style={{ flex: 1, minWidth: "220px" }}
                placeholder={dict.library.ftsPlaceholder}
                value={ftsQuery}
                onInput={(e) =>
                  setFtsQuery((e.target as HTMLInputElement).value)
                }
                onKeyDown={(e) => {
                  if (e.key === "Enter") void handleFtsSearch();
                }}
              />
              <button
                type="button"
                class="btn btn-primary"
                disabled={ftsBusy}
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
                          <span class="badge mono">
                            {formatLocator(hit.locator)}
                          </span>
                          <span class="badge">
                            {domainLabel(dict, hit.domain_tag)}
                          </span>
                        </div>
                        <button
                          type="button"
                          class="btn btn-sm"
                          onClick={() => onOpenAsset(hit.asset_id, hit.locator)}
                        >
                          <ArrowUpRightIcon size={13} />
                          {dict.library.ftsJumpBtn}
                        </button>
                      </div>
                      <span class="field-help">
                        {hit.source_name} — {hit.collection_title}
                      </span>
                      <p class="quote-text">{hit.snippet}</p>
                    </div>
                  ))
                )}
              </div>
            )}
          </div>

          <div class="filter-bar">
            <div class="pill-group" role="tablist">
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
              style={{ width: "auto", maxWidth: "260px" }}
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
            <div class="row-wrap" style={{ flex: 1, minWidth: "200px" }}>
              <SearchIcon size={14} />
              <input
                class="input"
                style={{ flex: 1 }}
                placeholder={dict.library.searchPlaceholder}
                value={search}
                onInput={(e) =>
                  setSearch((e.target as HTMLInputElement).value)
                }
              />
            </div>
          </div>

          {loading ? (
            <div class="sheet">{dict.common.loading}</div>
          ) : visibleAssets.length === 0 ? (
            <div class="sheet">
              <div class="empty-state">
                <h2 class="empty-title">{dict.library.emptyTitle}</h2>
                <p class="empty-desc">{dict.library.emptyDesc}</p>
                <div class="row-wrap">
                  <button
                    type="button"
                    class="btn btn-primary"
                    onClick={() => setTab("download")}
                  >
                    {dict.library.tabDownload}
                  </button>
                  <button
                    type="button"
                    class="btn"
                    onClick={() => setTab("import")}
                  >
                    {dict.library.tabImport}
                  </button>
                </div>
              </div>
            </div>
          ) : (
            <div class="stack-sm">
              {visibleAssets.map((asset) => {
                const sizeLabel = sizeFromMeta(asset.meta_json);
                return (
                  <div key={asset.id} class="item-row">
                    <div class="item-row-top">
                      <div class="stack-sm" style={{ flex: 1, minWidth: "220px" }}>
                        <ProvenanceBadge
                          dict={dict}
                          verifierOrg={asset.verifier_org}
                          trustTier={asset.trust_tier}
                          license={asset.license}
                          domainTag={asset.domain_tag}
                        />
                        <p class="item-row-prompt">{asset.title}</p>
                        <span class="field-help">
                          {asset.source_name} — {asset.collection_title}
                        </span>
                      </div>
                      <div class="row-wrap">
                        <span class="badge mono">
                          {asset.asset_type.toUpperCase()}
                        </span>
                        {sizeLabel && (
                          <span class="badge tabular">{sizeLabel}</span>
                        )}
                        <span class="badge tabular">
                          {formatCardsCount(lang, asset.item_count)}
                        </span>
                      </div>
                    </div>

                    <div
                      class="row-wrap"
                      style={{ justifyContent: "space-between" }}
                    >
                      <span class="field-help mono">
                        {asset.rel_path}
                        {asset.checksum_sha256
                          ? ` · sha256:${asset.checksum_sha256.slice(0, 10)}`
                          : ""}
                      </span>
                      <div class="row-wrap">
                        <button
                          type="button"
                          class="btn btn-primary btn-sm"
                          onClick={() => onOpenAsset(asset.id)}
                        >
                          <ArrowUpRightIcon size={13} />
                          {dict.library.openReaderBtn}
                        </button>
                        {confirmDeleteId === asset.id ? (
                          <>
                            <button
                              type="button"
                              class="btn btn-danger btn-sm"
                              onClick={() => void handleDelete(asset.id)}
                            >
                              {dict.library.deleteConfirm}
                            </button>
                            <button
                              type="button"
                              class="btn btn-sm"
                              onClick={() => setConfirmDeleteId(null)}
                            >
                              {dict.common.cancel}
                            </button>
                          </>
                        ) : (
                          <button
                            type="button"
                            class="btn btn-ghost btn-sm"
                            onClick={() => setConfirmDeleteId(asset.id)}
                          >
                            {dict.items.deleteBtn}
                          </button>
                        )}
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      )}

      {tab === "download" && (
        <div class="stack-md">
          <div class="sheet stack-md">
            <div class="page-header" style={{ alignItems: "center" }}>
              <div class="page-title-block">
                <h2 class="empty-title">{dict.library.instantPullTitle}</h2>
                <p class="field-help">{dict.library.instantPullSubtitle}</p>
              </div>
              <div class="pill-group">
                <button
                  type="button"
                  class={`pill ${wmSite === "wikibooks" ? "active" : ""}`}
                  onClick={() => setWmSite("wikibooks")}
                >
                  {dict.library.instantSiteWikibooks}
                </button>
                <button
                  type="button"
                  class={`pill ${wmSite === "wikipedia" ? "active" : ""}`}
                  onClick={() => setWmSite("wikipedia")}
                >
                  {dict.library.instantSiteWikipedia}
                </button>
              </div>
            </div>

            <div class="row-wrap">
              <select
                class="select"
                style={{ width: "auto" }}
                value={wmLang}
                onChange={(e) => setWmLang((e.target as HTMLSelectElement).value)}
              >
                <option value="en">English (en)</option>
                <option value="id">Bahasa Indonesia (id)</option>
                <option value="ja">日本語 (ja)</option>
                <option value="es">Español (es)</option>
                <option value="fr">Français (fr)</option>
                <option value="de">Deutsch (de)</option>
              </select>
              <input
                class="input"
                style={{ flex: 1, minWidth: "220px" }}
                placeholder={dict.library.instantPullPlaceholder}
                value={wmQuery}
                onInput={(e) => setWmQuery((e.target as HTMLInputElement).value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") void runWikimediaSearch();
                }}
              />
              <button
                type="button"
                class="btn btn-primary"
                disabled={wmBusy || !wmQuery.trim()}
                onClick={() => void runWikimediaSearch()}
              >
                <SearchIcon size={14} />
                {wmBusy ? dict.common.loading : dict.library.instantPullSearchBtn}
              </button>
            </div>

            <div class="row-wrap" style={{ gap: "6px" }}>
              <span class="field-help">{dict.library.instantQuickTopicsLabel}:</span>
              {[
                { label: "Cryptography", q: "Cryptography", l: "en" },
                { label: "Linux Guide", q: "Linux Guide", l: "en" },
                { label: "Arithmetic", q: "Arithmetic", l: "en" },
                { label: "Linear Algebra", q: "Linear Algebra", l: "en" },
                { label: "Python", q: "Python Programming", l: "en" },
                { label: "Japanese", q: "Japanese", l: "en" },
                { label: "Kriptografi (ID)", q: "Kriptografi", l: "id" },
                { label: "Matematika (ID)", q: "Matematika", l: "id" },
              ].map((t) => (
                <button
                  key={t.label}
                  type="button"
                  class="pill-mini"
                  onClick={() => {
                    const nextSite = t.l === "id" ? "wikipedia" : "wikibooks";
                    setWmSite(nextSite);
                    setWmLang(t.l);
                    setWmQuery(t.q);
                    void runWikimediaSearch(nextSite, t.q, t.l);
                  }}
                >
                  {t.label}
                </button>
              ))}
            </div>

            {wmHits && (
              wmHits.length === 0 ? (
                <span class="field-help">{dict.library.instantNoHits}</span>
              ) : (
                <div class="source-list">
                  {wmHits.map((hit) => {
                    const hitKey = `${hit.site}:${hit.lang}:${hit.title}`;
                    const isPrevOpen = wmPreviewKey === hitKey;
                    return (
                    <div
                      key={hitKey}
                      class="source-row"
                      style={{ flexDirection: "column", alignItems: "stretch", gap: "8px" }}
                    >
                      <div class="row-wrap" style={{ justifyContent: "space-between", alignItems: "flex-start" }}>
                        <div class="source-row-main">
                          <span class="source-name">{hit.title}</span>
                          {hit.snippet && <span class="field-help">{hit.snippet}</span>}
                          <div class="provenance-row">
                            <span class="badge badge-tier1">CC BY-SA 4.0</span>
                            <span class="badge mono">
                              {hit.site} · {hit.lang.toUpperCase()}
                            </span>
                          </div>
                        </div>
                        <div class="row-wrap">
                          <button
                            type="button"
                            class="btn btn-sm"
                            onClick={() => void toggleWikimediaPreview(hit)}
                          >
                            {isPrevOpen ? dict.library.hidePreviewBtn : dict.library.previewBtn}
                          </button>
                          {hit.site === "wikibooks" && (
                            <button
                              type="button"
                              class="btn btn-primary btn-sm"
                              disabled={downloadBusy}
                              onClick={() => void handleSaveWikimedia(hit, true)}
                            >
                              {dict.library.instantSaveBookBtn}
                            </button>
                          )}
                          <button
                            type="button"
                            class={`btn btn-sm ${hit.site === "wikibooks" ? "" : "btn-primary"}`}
                            disabled={downloadBusy}
                            onClick={() => void handleSaveWikimedia(hit, false)}
                          >
                            {dict.library.instantSaveArticleBtn}
                          </button>
                          <a
                            class="btn btn-sm btn-ghost"
                            href={hit.page_url}
                            target="_blank"
                            rel="noreferrer"
                          >
                            <ArrowUpRightIcon size={13} />
                          </a>
                        </div>
                      </div>

                      {isPrevOpen && (
                        <div class="catalog-preview-box stack-sm">
                          {wmPreviewBusy || !wmPreviewData ? (
                            <span class="field-help">{dict.library.loadingPreview}</span>
                          ) : (
                            <>
                              {wmPreviewData.chapters.length > 1 && (
                                <div class="stack-sm" style={{ gap: "6px" }}>
                                  <span class="field-help" style={{ fontWeight: 600 }}>
                                    {dict.library.previewChaptersHeading} ({wmPreviewData.chapters.length}):
                                  </span>
                                  <div class="row-wrap" style={{ gap: "6px" }}>
                                    {wmPreviewData.chapters.slice(0, 12).map((ch) => (
                                      <span key={ch} class="badge">
                                        {ch.replace(/\//g, " — ")}
                                      </span>
                                    ))}
                                    {wmPreviewData.chapters.length > 12 && (
                                      <span class="field-help">
                                        +{wmPreviewData.chapters.length - 12} more
                                      </span>
                                    )}
                                  </div>
                                </div>
                              )}
                              {wmPreviewData.markdown_excerpt ? (
                                <MarkdownView
                                  dict={dict}
                                  content={wmPreviewData.markdown_excerpt}
                                  hideToolbar
                                  onHighlight={() => {}}
                                />
                              ) : (
                                <span class="field-help">{dict.library.previewNoText}</span>
                              )}
                            </>
                          )}
                        </div>
                      )}
                    </div>
                    );
                  })}
                </div>
              )
            )}
          </div>

          <div class="sheet stack-md">
            <div class="page-header" style={{ alignItems: "center" }}>
              <div class="page-title-block">
                <h2 class="empty-title">{dict.library.catalogTitle}</h2>
                <p class="field-help">{dict.library.catalogSubtitle}</p>
              </div>
              <div class="pill-group">
                {[
                  { key: "all", label: dict.domains.all },
                  { key: "cybersecurity", label: dict.domains.cybersecurity },
                  { key: "stem", label: dict.domains.stem },
                  { key: "language", label: dict.domains.language },
                  { key: "education", label: dict.domains.education },
                ].map((d) => (
                  <button
                    key={d.key}
                    type="button"
                    class={`pill ${catalogDomain === d.key ? "active" : ""}`}
                    onClick={() => setCatalogDomain(d.key)}
                  >
                    {d.label}
                  </button>
                ))}
              </div>
            </div>

            {downloadBusy && (
              <div class="quote-box stack-sm">
                <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                  <strong style={{ fontSize: "13px" }}>
                    {dict.library.savingProgress}
                    {progress ? `: ${progress.current_title}` : "..."}
                  </strong>
                  {progress && (
                    <span class="field-help tabular">
                      {progress.completed}/{progress.total}
                    </span>
                  )}
                </div>
                <div class="meter-track">
                  <div
                    class="meter-fill"
                    style={{
                      width: `${progress && progress.total > 0 ? Math.round((progress.completed / progress.total) * 100) : 12}%`,
                    }}
                  />
                </div>
              </div>
            )}

            <div class="source-list">
              {visibleChannels.map((ch) => {
                const isExpanded = expandedChannelId === ch.id;
                const isSavingThis = downloadBusy && activeDlChannel === ch.id;
                const isSaved = ch.saved_count > 0;
                return (
                  <div
                    key={ch.id}
                    class="source-row"
                    style={{ flexDirection: "column", alignItems: "stretch", gap: "12px" }}
                  >
                    <div class="row-wrap" style={{ justifyContent: "space-between", alignItems: "flex-start" }}>
                      <div class="source-row-main">
                        <div class="row-wrap">
                          <span class="source-name">{ch.title}</span>
                          {isSaved && (
                            <span class="badge badge-tier1 tabular">
                              <CheckIcon size={12} />
                              {dict.library.savedOfflineBadge} · {ch.saved_count}{" "}
                              {dict.library.chaptersShort}
                            </span>
                          )}
                        </div>
                        <span class="source-org">{ch.description}</span>
                        <div class="provenance-row">
                          <span class="badge badge-tier1">{dict.tiers.tier1}</span>
                          <span class="badge">{ch.verifier_org}</span>
                          <span class="badge">{domainLabel(dict, ch.domain_tag)}</span>
                          <span class="badge">{ch.license}</span>
                          <span class="badge tabular">{ch.approx_chapters}</span>
                        </div>
                      </div>

                      <div class="row-wrap">
                        {isSaved && ch.first_asset_id !== null && (
                          <button
                            type="button"
                            class="btn btn-primary btn-sm"
                            onClick={() => onOpenAsset(ch.first_asset_id!)}
                          >
                            <ArrowUpRightIcon size={13} />
                            {dict.library.openOfflineBtn}
                          </button>
                        )}
                        <button
                          type="button"
                          class={`btn btn-sm ${isSaved ? "" : "btn-primary"}`}
                          disabled={downloadBusy}
                          onClick={() => void handleSaveFullCourse(ch.id)}
                        >
                          {isSavingThis
                            ? dict.library.catalogDownloading
                            : isSaved
                              ? dict.library.syncOfflineBtn
                              : dict.library.saveFullOfflineBtn}
                        </button>
                        <button
                          type="button"
                          class="btn btn-sm btn-ghost"
                          disabled={downloadBusy}
                          onClick={() => void handleToggleChapters(ch.id)}
                        >
                          {isExpanded
                            ? dict.library.hideChaptersBtn
                            : dict.library.browseChaptersBtn}
                        </button>
                      </div>
                    </div>

                    {isExpanded && (
                      <div class="inline-add-box stack-sm">
                        {catalogBusy ? (
                          <span class="field-help">{dict.common.loading}</span>
                        ) : (
                          <>
                            <div class="filter-bar">
                              <input
                                class="input"
                                style={{ flex: 1, minWidth: "220px" }}
                                placeholder={dict.library.catalogFilterPlaceholder}
                                value={entryFilter}
                                onInput={(e) =>
                                  setEntryFilter((e.target as HTMLInputElement).value)
                                }
                              />
                              <button
                                type="button"
                                class="btn btn-sm"
                                onClick={() => {
                                  const next = new Set(selectedIds);
                                  for (const e of visibleEntries) next.add(e.id);
                                  setSelectedIds(next);
                                }}
                              >
                                {dict.library.catalogSelectFiltered}
                              </button>
                              <button
                                type="button"
                                class="btn btn-sm btn-ghost"
                                onClick={() => setSelectedIds(new Set())}
                              >
                                {dict.library.catalogClear}
                              </button>
                              <button
                                type="button"
                                class="btn btn-primary btn-sm"
                                disabled={selectedIds.size === 0 || downloadBusy}
                                onClick={() => void handleDownloadSelected()}
                              >
                                {downloadBusy
                                  ? dict.library.catalogDownloading
                                  : `${dict.library.catalogDownloadBtn} (${selectedIds.size} ${dict.library.catalogSelected})`}
                              </button>
                            </div>
                            <div class="source-list" style={{ maxHeight: "320px", overflowY: "auto" }}>
                              {visibleEntries.map((entry) => {
                                const checked = selectedIds.has(entry.id);
                                const sz = formatSize(entry.size_bytes);
                                const isPrev = entryPreviewId === entry.id;
                                return (
                                  <div
                                    key={entry.id}
                                    class="source-row"
                                    style={{ flexDirection: "column", alignItems: "stretch", padding: "8px 4px", gap: "6px" }}
                                  >
                                    <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                                      <label
                                        class="row-wrap"
                                        style={{ flex: 1, cursor: "pointer", minWidth: "180px" }}
                                      >
                                        <input
                                          type="checkbox"
                                          checked={checked}
                                          onChange={() => {
                                            const next = new Set(selectedIds);
                                            if (checked) next.delete(entry.id);
                                            else next.add(entry.id);
                                            setSelectedIds(next);
                                          }}
                                        />
                                        <div class="stack-sm" style={{ gap: "2px" }}>
                                          <span class="source-name" style={{ fontSize: "13px" }}>
                                            {entry.title}
                                          </span>
                                          <span class="field-help mono">{entry.filename}</span>
                                        </div>
                                      </label>
                                      <div class="row-wrap">
                                        {sz && <span class="badge tabular">{sz}</span>}
                                        <button
                                          type="button"
                                          class="btn btn-sm btn-ghost"
                                          onClick={(e) => {
                                            e.preventDefault();
                                            e.stopPropagation();
                                            void toggleEntryPreview(entry);
                                          }}
                                        >
                                          {isPrev ? dict.library.hidePreviewBtn : dict.library.previewBtn}
                                        </button>
                                      </div>
                                    </div>
                                    {isPrev && (
                                      <div class="catalog-preview-box">
                                        {entryPreviewBusy || entryPreviewMd === null ? (
                                          <span class="field-help">{dict.library.loadingPreview}</span>
                                        ) : (
                                          <MarkdownView
                                            dict={dict}
                                            content={entryPreviewMd}
                                            hideToolbar
                                            onHighlight={() => {}}
                                          />
                                        )}
                                      </div>
                                    )}
                                  </div>
                                );
                              })}
                            </div>
                          </>
                        )}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>

          <div class="sheet stack-md">
            <div class="page-title-block">
              <h2 class="empty-title">{dict.library.customRepoTitle}</h2>
              <p class="field-help">{dict.library.customRepoSubtitle}</p>
            </div>
            <div class="form-grid-2">
              <input
                class="input mono"
                placeholder={dict.library.customRepoPlaceholder}
                value={customRepo}
                onInput={(e) => setCustomRepo((e.target as HTMLInputElement).value)}
              />
              <input
                class="input"
                placeholder={dict.library.customRepoTitlePlaceholder}
                value={customColTitle}
                onInput={(e) => setCustomColTitle((e.target as HTMLInputElement).value)}
              />
              <input
                class="input mono"
                placeholder={dict.library.customRepoBranchPlaceholder}
                value={customBranch}
                onInput={(e) => setCustomBranch((e.target as HTMLInputElement).value)}
              />
              <input
                class="input mono"
                placeholder={dict.library.customRepoPathPlaceholder}
                value={customSubpath}
                onInput={(e) => setCustomSubpath((e.target as HTMLInputElement).value)}
              />
            </div>
            <div class="row-wrap">
              <button
                type="button"
                class="btn btn-sm"
                disabled={customPreviewBusy || !customRepo.trim()}
                onClick={() => void handlePreviewCustomRepo()}
              >
                {customPreviewBusy ? dict.library.loadingPreview : dict.library.customRepoPreviewBtn}
              </button>
              <button
                type="button"
                class="btn btn-primary btn-sm"
                disabled={downloadBusy || !customRepo.trim()}
                onClick={() => {
                  setDownloadBusy(true);
                  setProgress(null);
                  void api
                    .downloadCustomGithubRepo({
                      repoInput: customRepo.trim(),
                      branch: customBranch.trim() || undefined,
                      subpath: customSubpath.trim() || undefined,
                      collectionTitle: customColTitle.trim() || undefined,
                    })
                    .then(async (rep) => {
                      notify(
                        "success",
                        `${dict.library.importResult}: ${rep.imported} (${rep.skipped_duplicates} ${dict.library.importDupes})`,
                      );
                      setCustomRepo("");
                      setCustomSubpath("");
                      setCustomColTitle("");
                      setCustomPreview(null);
                      await onRefresh();
                      await loadAssets();
                    })
                    .catch((e) => notify("error", String(e)))
                    .finally(() => {
                      setDownloadBusy(false);
                      setProgress(null);
                    });
                }}
              >
                {downloadBusy ? dict.library.catalogDownloading : dict.library.customRepoSaveBtn}
              </button>
            </div>
            {customPreview && (
              <div class="inline-add-box stack-sm">
                <span class="field-help">
                  <strong>
                    {customPreview.owner}/{customPreview.repo}
                  </strong>{" "}
                  ({customPreview.branch}) · {customPreview.entries.length}{" "}
                  {dict.library.customRepoFoundFiles}
                </span>
                <div class="source-list" style={{ maxHeight: "280px", overflowY: "auto" }}>
                  {customPreview.entries.slice(0, 30).map((entry) => {
                    const isPrev = customFilePreviewUrl === entry.download_url;
                    return (
                      <div
                        key={entry.id}
                        class="source-row"
                        style={{ flexDirection: "column", alignItems: "stretch", padding: "8px 4px", gap: "6px" }}
                      >
                        <div class="row-wrap" style={{ justifyContent: "space-between" }}>
                          <div class="stack-sm" style={{ gap: "2px", flex: 1 }}>
                            <span class="source-name" style={{ fontSize: "13px" }}>
                              {entry.title}
                            </span>
                            <span class="field-help mono">{entry.filename}</span>
                          </div>
                          <button
                            type="button"
                            class="btn btn-sm btn-ghost"
                            onClick={() => void toggleCustomFilePreview(entry)}
                          >
                            {isPrev ? dict.library.hidePreviewBtn : dict.library.previewBtn}
                          </button>
                        </div>
                        {isPrev && (
                          <div class="catalog-preview-box">
                            {customFilePreviewBusy || customFilePreviewMd === null ? (
                              <span class="field-help">{dict.library.loadingPreview}</span>
                            ) : (
                              <MarkdownView
                                dict={dict}
                                content={customFilePreviewMd}
                                hideToolbar
                                onHighlight={() => {}}
                              />
                            )}
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>
              </div>
            )}
          </div>

          <div class="sheet stack-md">
            <h2 class="empty-title">{dict.library.catalogOpenTextbooksTitle}</h2>
            <div class="row-wrap">
              <input
                class="input"
                style={{ flex: 1, minWidth: "220px" }}
                placeholder={dict.library.catalogOpenTextbooksPlaceholder}
                value={oerQuery}
                onInput={(e) =>
                  setOerQuery((e.target as HTMLInputElement).value)
                }
                onKeyDown={(e) => {
                  if (e.key === "Enter") void handleSearchOer();
                }}
              />
              <button
                type="button"
                class="btn"
                disabled={oerBusy}
                onClick={() => void handleSearchOer()}
              >
                <SearchIcon size={14} />
                {oerBusy ? dict.common.loading : dict.library.catalogSearchBooksBtn}
              </button>
            </div>

            {oerBooks && (
              <div class="source-list">
                {oerBooks.map((book) => (
                  <div key={book.id} class="source-row">
                    <div class="source-row-main">
                      <span class="source-name">{book.title}</span>
                      {book.authors && (
                        <span class="source-org">{book.authors}</span>
                      )}
                      {book.description && (
                        <span class="field-help">{book.description}</span>
                      )}
                      <div class="provenance-row">
                        <span class="badge badge-tier1">Tier-1 OER</span>
                        <span class="badge">{book.license}</span>
                        {book.subjects && (
                          <span class="badge">{book.subjects}</span>
                        )}
                      </div>
                    </div>
                    <div class="row-wrap">
                      {book.pdf_url && (
                        <button
                          type="button"
                          class="btn btn-primary btn-sm"
                          disabled={savingPdfId !== null}
                          onClick={() => {
                            if (!book.pdf_url) return;
                            setSavingPdfId(book.id);
                            void api
                              .downloadOpenTextbookPdf(book.title, book.pdf_url)
                              .then(async (assetId) => {
                                notify("success", dict.library.pdfSavedMsg);
                                await onRefresh();
                                await loadAssets();
                                onOpenAsset(assetId);
                              })
                              .catch((e) => notify("error", String(e)))
                              .finally(() => setSavingPdfId(null));
                          }}
                        >
                          {savingPdfId === book.id
                            ? dict.library.savingPdfBtn
                            : dict.library.savePdfOfflineBtn}
                        </button>
                      )}
                      {book.url && (
                        <a
                          class="btn btn-sm"
                          href={book.url}
                          target="_blank"
                          rel="noreferrer"
                        >
                          <ArrowUpRightIcon size={13} />
                          {dict.library.catalogOpenLink}
                        </a>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      )}

      {tab === "import" && (
        <div class="stack-md">
        <div class="sheet stack-md">
          <div class="form-grid-2">
            <div class="field">
              <label class="field-label">{dict.add.sourceLabel}</label>
              <select
                class="select"
                value={impSourceId}
                onChange={(e) =>
                  setImpSourceId(Number((e.target as HTMLSelectElement).value))
                }
              >
                {sources.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name} — {s.verifier_org}
                  </option>
                ))}
              </select>
            </div>
            <div class="field">
              <div class="field-header">
                <label class="field-label">{dict.add.collectionLabel}</label>
                <button
                  type="button"
                  class="link-action"
                  onClick={() => setShowNewCol((v) => !v)}
                >
                  {dict.add.quickAddCollection}
                </button>
              </div>
              <select
                class="select"
                value={impColId}
                onChange={(e) =>
                  setImpColId(Number((e.target as HTMLSelectElement).value))
                }
              >
                {impCollections.length === 0 ? (
                  <option value={0}>{dict.add.noCollections}</option>
                ) : (
                  impCollections.map((c) => (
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
                      onClick={() => void handleCreateCol()}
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
          </div>

          <div class="row-wrap">
            <button
              type="button"
              class="btn btn-primary"
              disabled={importBusy}
              onClick={() => void handleImportFiles()}
            >
              <UploadIcon size={14} />
              {dict.library.importFilesBtn}
            </button>
            <button
              type="button"
              class="btn"
              disabled={importBusy}
              onClick={() => void handleImportFolder()}
            >
              <FolderIcon size={14} />
              {dict.library.importFolderBtn}
            </button>
            {lastReport && (
              <span class="field-help tabular">
                {dict.library.importResult}: <strong>{lastReport.imported}</strong>{" "}
                · {lastReport.skipped_duplicates} {dict.library.importDupes} ·{" "}
                {lastReport.skipped_unsupported} {dict.library.importUnsupported}
              </span>
            )}
          </div>
        </div>

        <div class="sheet stack-sm">
          <h2 class="empty-title">{dict.library.imsccTitle}</h2>
          <p class="field-help">{dict.library.imsccDesc}</p>
          <div class="row-wrap">
            <button
              type="button"
              class="btn btn-sm"
              disabled={importBusy}
              onClick={() => void handleImportImscc()}
            >
              <UploadIcon size={13} />
              {dict.library.imsccPickBtn}
            </button>
          </div>
        </div>

        <div class="sheet stack-sm">
          <h2 class="empty-title">{dict.library.kolibriTitle}</h2>
          <p class="field-help">{dict.library.kolibriDesc}</p>
          <div class="row-wrap">
            <input
              class="input mono"
              style={{ flex: 1, minWidth: "240px" }}
              placeholder="C:\Users\<user>\.kolibri\content"
              value={kolibriDir}
              onInput={(e) =>
                setKolibriDir((e.target as HTMLInputElement).value)
              }
            />
            <button
              type="button"
              class="btn btn-sm"
              onClick={() => void handlePickKolibriFolder()}
            >
              <FolderIcon size={13} />
              {dict.library.kolibriPickBtn}
            </button>
            <button
              type="button"
              class="btn btn-sm"
              disabled={kolibriBusy || !kolibriDir.trim()}
              onClick={() => void handleScanKolibri()}
            >
              {dict.library.kolibriScanBtn}
            </button>
          </div>
          {kolibriChannels && (
            <div class="source-list">
              {kolibriChannels.length === 0 ? (
                <p class="field-help">{dict.library.kolibriEmpty}</p>
              ) : (
                kolibriChannels.map((ch) => (
                  <div key={ch.channel_id} class="source-row">
                    <div class="source-row-main">
                      <span class="source-name">{ch.name}</span>
                      <span class="source-org">
                        {ch.author} · v{ch.version} · {ch.available_files} files
                      </span>
                      {ch.description && (
                        <span class="field-help">{ch.description}</span>
                      )}
                    </div>
                    <button
                      type="button"
                      class="btn btn-primary btn-sm"
                      disabled={kolibriBusy}
                      onClick={() => void handleImportKolibriChannel(ch.channel_id)}
                    >
                      {dict.library.kolibriImportBtn}
                    </button>
                  </div>
                ))
              )}
            </div>
          )}
        </div>
        </div>
      )}
    </div>
  );
}
