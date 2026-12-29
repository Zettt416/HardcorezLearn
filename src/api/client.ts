import type {
  ActiveFocusSession,
  AddSkillEvidenceInput,
  AiDraftReport,
  AppSettings,
  AssetDetail,
  AssetRecord,
  CatalogChannel,
  CatalogDownloadProgress,
  CatalogEntry,
  CodingTaskRecord,
  CollectionRecord,
  CreateAssetInput,
  CreateCollectionInput,
  CreateItemInput,
  CreateRoleInput,
  CreateRoleSkillInput,
  CreateScheduleInput,
  CreateSourceInput,
  CustomRepoPreview,
  DashboardSummary,
  FocusSessionHistoryRecord,
  FocusTickResponse,
  FtsSearchHit,
  ImportReport,
  KolibriChannelSummary,
  LearningItemDetail,
  MasteryReport,
  OerBookSummary,
  ReviewResult,
  RoleDetail,
  RunOutcome,
  RuntimeStatus,
  SentenceExplanation,
  SourceRecord,
  StartAdhocSessionInput,
  StudyScheduleRecord,
  TranslationResult,
  UpdateItemInput,
  WikimediaPreview,
  WikimediaSearchHit,
} from "../types";

export const isTauriRuntime =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

type InvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

let cachedInvoke: InvokeFn | null = null;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime) {
    const mod = await import("./mock");
    return mod.mockInvoke<T>(cmd, args);
  }
  if (!cachedInvoke) {
    const api = await import("@tauri-apps/api/core");
    cachedInvoke = api.invoke as InvokeFn;
  }
  return cachedInvoke<T>(cmd, args);
}

export const api = {
  getSettings: () => call<AppSettings>("get_settings"),
  updateSettings: (settings: AppSettings) =>
    call<AppSettings>("update_settings", { settings }),
  getDashboardSummary: () => call<DashboardSummary>("get_dashboard_summary"),
  getDueQueue: (domainFilter?: string, sourceIdFilter?: number) =>
    call<LearningItemDetail[]>("get_due_queue", {
      domainFilter: domainFilter && domainFilter !== "all" ? domainFilter : null,
      sourceIdFilter: sourceIdFilter ?? null,
    }),
  submitReview: (itemId: number, rating: number, elapsedMs?: number) =>
    call<ReviewResult>("submit_review", {
      itemId,
      rating,
      elapsedMs: elapsedMs ?? null,
    }),
  flagItem: (itemId: number, reason: string) =>
    call<void>("flag_item", { itemId, reason }),
  unflagItem: (itemId: number) => call<void>("unflag_item", { itemId }),
  listSources: () => call<SourceRecord[]>("list_sources"),
  createSource: (input: CreateSourceInput) =>
    call<number>("create_source", { input }),
  listCollections: (sourceId?: number) =>
    call<CollectionRecord[]>("list_collections", {
      sourceId: sourceId ?? null,
    }),
  createCollection: (input: CreateCollectionInput) =>
    call<number>("create_collection", { input }),
  listAssets: (collectionId?: number) =>
    call<AssetRecord[]>("list_assets", { collectionId: collectionId ?? null }),
  listAssetsDetailed: (domainFilter?: string, sourceIdFilter?: number) =>
    call<AssetDetail[]>("list_assets_detailed", {
      domainFilter: domainFilter && domainFilter !== "all" ? domainFilter : null,
      sourceIdFilter: sourceIdFilter ?? null,
    }),
  getAssetDetail: (assetId: number) =>
    call<AssetDetail>("get_asset_detail", { assetId }),
  createAsset: (input: CreateAssetInput) =>
    call<number>("create_asset", { input }),
  deleteAsset: (assetId: number) => call<void>("delete_asset", { assetId }),
  readAssetText: (assetId: number) =>
    call<string>("read_asset_text", { assetId }),
  readAssetBytes: async (assetId: number): Promise<Uint8Array> => {
    const raw = await call<ArrayBuffer | Uint8Array | number[]>(
      "read_asset_bytes",
      { assetId },
    );
    if (raw instanceof Uint8Array) return raw;
    if (raw instanceof ArrayBuffer) return new Uint8Array(raw);
    return new Uint8Array(raw);
  },
  getMediaUrl: (assetId: number) => `http://hclmedia.localhost/${assetId}`,
  pickImportFiles: () => call<string[]>("pick_import_files"),
  pickImportFolder: () => call<string | null>("pick_import_folder"),
  importLocalFiles: (sourceId: number, collectionId: number, paths: string[]) =>
    call<ImportReport>("import_local_files", {
      sourceId,
      collectionId,
      paths,
    }),
  importLocalFolder: (
    sourceId: number,
    collectionId: number,
    folderPath: string,
  ) =>
    call<ImportReport>("import_local_folder", {
      sourceId,
      collectionId,
      folderPath,
    }),
  importLocalZip: (sourceId: number, collectionId: number, zipPath: string) =>
    call<ImportReport>("import_local_zip", {
      sourceId,
      collectionId,
      zipPath,
    }),
  createLearningItem: (input: CreateItemInput) =>
    call<number>("create_learning_item", { input }),
  updateLearningItem: (input: UpdateItemInput) =>
    call<void>("update_learning_item", { input }),
  deleteLearningItem: (itemId: number) =>
    call<void>("delete_learning_item", { itemId }),
  listItems: (opts?: {
    statusFilter?: string;
    domainFilter?: string;
    sourceIdFilter?: number;
    search?: string;
  }) =>
    call<LearningItemDetail[]>("list_items", {
      statusFilter: opts?.statusFilter ?? null,
      domainFilter:
        opts?.domainFilter && opts.domainFilter !== "all"
          ? opts.domainFilter
          : null,
      sourceIdFilter: opts?.sourceIdFilter ?? null,
      search: opts?.search ?? null,
    }),
  searchFts: (query: string, limit = 20) =>
    call<FtsSearchHit[]>("search_fts", { query, limit }),
  seedCybersecStarter: () => call<number>("seed_cybersec_starter"),
  listCatalogChannels: () => call<CatalogChannel[]>("list_catalog_channels"),
  fetchChannelEntries: (channelId: string) =>
    call<CatalogEntry[]>("fetch_channel_entries", { channelId }),
  downloadCatalogEntries: (channelId: string, entries: CatalogEntry[]) =>
    call<ImportReport>("download_catalog_entries", { channelId, entries }),
  downloadFullCourse: (channelId: string) =>
    call<ImportReport>("download_full_course", { channelId }),
  onCatalogProgress: async (
    cb: (progress: CatalogDownloadProgress) => void,
  ): Promise<() => void> => {
    if (!isTauriRuntime) return () => {};
    const { listen } = await import("@tauri-apps/api/event");
    return listen<CatalogDownloadProgress>("catalog-download-progress", (e) =>
      cb(e.payload),
    );
  },
  searchOpenTextbooks: (query: string) =>
    call<OerBookSummary[]>("search_open_textbooks", { query }),
  detectCodingRuntimes: () => call<RuntimeStatus>("detect_coding_runtimes"),
  seedCodingLabs: () => call<number>("seed_coding_labs"),
  listCodingTasks: (domainFilter?: string, languageFilter?: string) =>
    call<CodingTaskRecord[]>("list_coding_tasks", {
      domainFilter: domainFilter && domainFilter !== "all" ? domainFilter : null,
      languageFilter:
        languageFilter && languageFilter !== "all" ? languageFilter : null,
    }),
  runCodingTask: (taskId: number, userCode: string) =>
    call<RunOutcome>("run_coding_task", { taskId, userCode }),
  pickJsonFile: () => call<string | null>("pick_json_file"),
  importExercismJsonFile: (path: string, language: string) =>
    call<number>("import_exercism_json_file", { path, language }),
  getMasteryReport: () => call<MasteryReport>("get_mastery_report"),
  setAssetCompleted: (assetId: number, completed: boolean) =>
    call<void>("set_asset_completed", { assetId, completed }),
  listRolesDetailed: () => call<RoleDetail[]>("list_roles_detailed"),
  createRole: (input: CreateRoleInput) => call<number>("create_role", { input }),
  deleteRole: (roleId: number) => call<void>("delete_role", { roleId }),
  createRoleSkill: (input: CreateRoleSkillInput) =>
    call<number>("create_role_skill", { input }),
  deleteRoleSkill: (skillId: number) =>
    call<void>("delete_role_skill", { skillId }),
  linkSkillTarget: (
    skillId: number,
    linkType: "asset" | "coding_task",
    targetId: number,
  ) =>
    call<void>("link_skill_target", { skillId, linkType, targetId }),
  unlinkSkillTarget: (
    skillId: number,
    linkType: "asset" | "coding_task",
    targetId: number,
  ) =>
    call<void>("unlink_skill_target", { skillId, linkType, targetId }),
  addSkillEvidence: (input: AddSkillEvidenceInput) =>
    call<number>("add_skill_evidence", { input }),
  deleteSkillEvidence: (evidenceId: number) =>
    call<void>("delete_skill_evidence", { evidenceId }),
  downloadCustomGithubRepo: (opts: {
    repoInput: string;
    branch?: string;
    subpath?: string;
    collectionTitle?: string;
  }) =>
    call<ImportReport>("download_custom_github_repo", {
      repoInput: opts.repoInput,
      branch: opts.branch || null,
      subpath: opts.subpath || null,
      collectionTitle: opts.collectionTitle || null,
    }),
  downloadOpenTextbookPdf: (title: string, pdfUrl: string) =>
    call<number>("download_open_textbook_pdf", { title, pdfUrl }),
  searchWikimediaTopics: (
    site: "wikipedia" | "wikibooks",
    lang: string,
    query: string,
  ) => call<WikimediaSearchHit[]>("search_wikimedia_topics", { site, lang, query }),
  saveWikimediaOffline: (opts: {
    site: "wikipedia" | "wikibooks";
    lang: string;
    title: string;
    includeSubpages: boolean;
  }) =>
    call<ImportReport>("save_wikimedia_offline", {
      site: opts.site,
      lang: opts.lang,
      title: opts.title,
      includeSubpages: opts.includeSubpages,
    }),
  previewWikimediaTopic: (
    site: "wikipedia" | "wikibooks",
    lang: string,
    title: string,
  ) =>
    call<WikimediaPreview>("preview_wikimedia_topic", { site, lang, title }),
  previewCatalogEntry: (downloadUrl: string) =>
    call<string>("preview_catalog_entry", { downloadUrl }),
  previewCustomGithubRepo: (opts: {
    repoInput: string;
    branch?: string;
    subpath?: string;
  }) =>
    call<CustomRepoPreview>("preview_custom_github_repo", {
      repoInput: opts.repoInput,
      branch: opts.branch || null,
      subpath: opts.subpath || null,
    }),
  refreshWikimediaAsset: (assetId: number) =>
    call<string>("refresh_wikimedia_asset", { assetId }),
  listAssetTranslationLangs: (assetId: number) =>
    call<string[]>("list_asset_translation_langs", { assetId }),
  getCachedTranslation: (assetId: number, targetLang: string) =>
    call<TranslationResult | null>("get_cached_translation", {
      assetId,
      targetLang,
    }),
  translateAssetSentences: (
    assetId: number,
    sourceLang: string,
    targetLang: string,
    sentences: string[],
  ) =>
    call<TranslationResult>("translate_asset_sentences", {
      assetId,
      sourceLang,
      targetLang,
      sentences,
    }),
  explainSentence: (
    original: string,
    translated: string,
    targetLang: string,
  ) =>
    call<SentenceExplanation>("explain_sentence", {
      original,
      translated,
      targetLang,
    }),
  scanKolibriChannels: (contentDir: string) =>
    call<KolibriChannelSummary[]>("scan_kolibri_channels", { contentDir }),
  importKolibriChannel: (
    contentDir: string,
    channelId: string,
    maxItems = 25,
  ) =>
    call<ImportReport>("import_kolibri_channel", {
      contentDir,
      channelId,
      maxItems,
    }),
  pickImsccFile: () => call<string | null>("pick_imscc_file"),
  importImsccPackage: (imsccPath: string, sourceId?: number) =>
    call<ImportReport>("import_imscc_package", {
      sourceId: sourceId ?? null,
      imsccPath,
    }),
  generateAiDrafts: (assetId: number) =>
    call<AiDraftReport>("generate_ai_drafts", { assetId }),
  listStudySchedules: () =>
    call<StudyScheduleRecord[]>("list_study_schedules"),
  createStudySchedule: (input: CreateScheduleInput) =>
    call<number>("create_study_schedule", { input }),
  toggleStudySchedule: (scheduleId: number, enabled: boolean) =>
    call<void>("toggle_study_schedule", { scheduleId, enabled }),
  deleteStudySchedule: (scheduleId: number) =>
    call<void>("delete_study_schedule", { scheduleId }),
  listFocusHistory: (limit = 25) =>
    call<FocusSessionHistoryRecord[]>("list_focus_history", { limit }),
  startScheduleFocusSession: (scheduleId: number) =>
    call<ActiveFocusSession>("start_schedule_focus_session", { scheduleId }),
  startAdhocFocusSession: (input: StartAdhocSessionInput) =>
    call<ActiveFocusSession>("start_adhoc_focus_session", { input }),
  tickFocusScheduler: () => call<FocusTickResponse>("tick_focus_scheduler"),
  emergencyUnlockFocusSession: (reason: string) =>
    call<FocusSessionHistoryRecord>("emergency_unlock_focus_session", {
      reason,
    }),
};
