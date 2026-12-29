export type Language = "en" | "id";
export type Theme = "light" | "dark";
export type DomainTag = "cybersecurity" | "stem" | "language" | "other";
export type ItemType = "flashcard" | "cloze" | "listening" | "coding";
export type VerifyStatus = "draft" | "verified" | "flagged";
export type TrustTier = "tier1" | "personal";
export type NavPage =
  | "today"
  | "library"
  | "reader"
  | "coding"
  | "mastery"
  | "schedule"
  | "add"
  | "items"
  | "settings";

export interface AssetDetail extends AssetRecord {
  source_slug: string;
  verifier_org: string;
  trust_tier: TrustTier;
  license: string;
  origin_url: string | null;
  domain_tag: string;
  item_count: number;
  completed_at: string | null;
}

export interface ImportReport {
  imported: number;
  skipped_duplicates: number;
  skipped_unsupported: number;
  asset_ids: number[];
}

export interface ReaderJumpTarget {
  assetId: number;
  locatorJson?: string;
}

export interface AppSettings {
  library_dir: string;
  language: Language;
  theme: Theme;
  daily_new_limit: number;
  daily_review_limit: number;
  leech_threshold: number;
  desired_retention: number;
  ai_enabled: boolean;
  ai_ollama_url: string;
  ai_model: string;
}

export interface AiDraftReport {
  created_drafts: number;
  rejected_ungrounded: number;
  created_ids: number[];
}

export interface IntervalPreview {
  rating: number;
  interval_seconds: number;
  label: string;
}

export interface SourceRecord {
  id: number;
  slug: string;
  name: string;
  verifier_org: string;
  trust_tier: TrustTier;
  license: string;
  origin_url: string | null;
  adapter_type: string;
  domain_tag: string;
  synced_at: string | null;
  collection_count: number;
  item_count: number;
}

export interface CreateSourceInput {
  slug: string;
  name: string;
  verifier_org: string;
  trust_tier: TrustTier;
  license: string;
  origin_url: string | null;
  adapter_type: string;
  domain_tag: string;
}

export interface CollectionRecord {
  id: number;
  source_id: number;
  source_name: string;
  title: string;
  external_id: string | null;
  version_label: string | null;
  local_root_path: string | null;
  asset_count: number;
}

export interface CreateCollectionInput {
  source_id: number;
  title: string;
  external_id: string | null;
  version_label: string | null;
  local_root_path: string | null;
}

export interface AssetRecord {
  id: number;
  collection_id: number;
  collection_title: string;
  source_id: number;
  source_name: string;
  title: string;
  asset_type: string;
  rel_path: string;
  checksum_sha256: string | null;
  meta_json: string | null;
}

export interface CreateAssetInput {
  collection_id: number;
  title: string;
  asset_type: string;
  rel_path: string;
  checksum_sha256: string | null;
  meta_json: string | null;
  index_body: string | null;
  index_locator: string | null;
}

export interface LearningItemDetail {
  id: number;
  asset_id: number;
  asset_title: string;
  asset_type: string;
  asset_rel_path: string;
  collection_id: number;
  collection_title: string;
  source_id: number;
  source_slug: string;
  source_name: string;
  verifier_org: string;
  trust_tier: TrustTier;
  license: string;
  origin_url: string | null;
  domain_tag: string;
  item_type: ItemType;
  prompt: string;
  answer: string;
  locator_json: string;
  verbatim_quote: string;
  origin: string;
  verify_status: VerifyStatus;
  flag_reason: string | null;
  created_at: string;
  updated_at: string;
  due_at: string;
  last_reviewed_at: string | null;
  stability: number;
  difficulty: number;
  reps: number;
  lapses: number;
  state: number;
  is_leech: boolean;
  previews: IntervalPreview[];
}

export interface CreateItemInput {
  asset_id: number;
  item_type: ItemType;
  prompt: string;
  answer: string;
  locator_json: string;
  verbatim_quote: string;
  origin?: string;
  verify_status?: VerifyStatus;
}

export interface UpdateItemInput {
  id: number;
  item_type: ItemType;
  prompt: string;
  answer: string;
  locator_json: string;
  verbatim_quote: string;
  verify_status?: VerifyStatus;
  clear_leech?: boolean;
}

export interface ReviewResult {
  item_id: number;
  rating: number;
  next_due_at: string;
  interval_seconds: number;
  interval_label: string;
  stability: number;
  difficulty: number;
  reps: number;
  lapses: number;
  state: number;
  is_leech: boolean;
}

export interface DomainCount {
  domain_tag: string;
  count: number;
}

export interface DashboardSummary {
  due_total: number;
  due_new: number;
  due_review: number;
  reviewed_today: number;
  total_items: number;
  verified_items: number;
  leech_count: number;
  flagged_count: number;
  draft_count: number;
  source_count: number;
  asset_count: number;
  domain_counts: DomainCount[];
}

export interface FtsSearchHit {
  asset_id: number;
  title: string;
  locator: string;
  snippet: string;
  source_name: string;
  verifier_org: string;
  collection_title: string;
  domain_tag: string;
  asset_type: string;
}

export interface CatalogChannel {
  id: string;
  title: string;
  source_slug: string;
  collection_title: string;
  verifier_org: string;
  license: string;
  domain_tag: string;
  description: string;
  kind: string;
  approx_chapters: string;
  saved_count: number;
  first_asset_id: number | null;
}

export interface CatalogDownloadProgress {
  channel_id: string;
  completed: number;
  total: number;
  current_title: string;
}

export interface CatalogEntry {
  id: string;
  title: string;
  filename: string;
  asset_type: string;
  download_url: string;
  size_bytes: number;
  channel_id: string;
}

export interface OerBookSummary {
  id: string;
  title: string;
  authors: string;
  license: string;
  subjects: string;
  url: string;
  pdf_url: string | null;
  description: string;
}

export interface TranslationResult {
  asset_id: number;
  target_lang: string;
  source_lang: string;
  provider: string;
  pairs: Record<string, string>;
  cached_count: number;
  translated_count: number;
  total_requested: number;
  warning: string | null;
}

export interface GlossaryTerm {
  term: string;
  meaning: string;
}

export interface SentenceExplanation {
  original: string;
  translated: string;
  target_lang: string;
  provider: string;
  summary: string;
  terms: GlossaryTerm[];
}

export interface WikimediaSearchHit {
  site: "wikipedia" | "wikibooks";
  lang: string;
  title: string;
  snippet: string;
  page_url: string;
}

export interface WikimediaPreview {
  title: string;
  page_url: string;
  markdown_excerpt: string;
  chapters: string[];
}

export interface CustomRepoPreview {
  owner: string;
  repo: string;
  branch: string;
  entries: CatalogEntry[];
}

export interface RuntimeStatus {
  python: string | null;
  node: string | null;
  rustc: string | null;
}

export interface RunOutcome {
  passed: boolean;
  timed_out: boolean;
  exit_code: number | null;
  stdout: string;
  stderr: string;
  duration_ms: number;
  runtime_used: string;
}

export interface CodingTaskRecord {
  id: number;
  asset_id: number;
  slug: string;
  title: string;
  domain_tag: string;
  language: "python" | "javascript" | "rust";
  difficulty: string;
  prompt_md: string;
  starter_code: string;
  test_harness: string;
  reference_source: string;
  license: string;
  origin_url: string | null;
  attempts_count: number;
  passed_count: number;
  last_passed: boolean;
}

export interface KolibriChannelSummary {
  channel_id: string;
  name: string;
  description: string;
  author: string;
  version: number;
  total_nodes: number;
  available_files: number;
}

export interface DomainMastery {
  domain_tag: string;
  total_cards: number;
  mastered_cards: number;
  reviewing_cards: number;
  new_cards: number;
  leech_cards: number;
  avg_stability_days: number;
  avg_retrievability_pct: number;
  coding_tasks_total: number;
  coding_tasks_passed: number;
  mastery_pct: number;
}

export interface SourceMastery {
  source_id: number;
  source_name: string;
  verifier_org: string;
  domain_tag: string;
  license: string;
  total_cards: number;
  mastered_cards: number;
  due_cards: number;
  leech_cards: number;
  avg_stability_days: number;
  mastery_pct: number;
}

export interface MasteryReport {
  overall_mastery_pct: number;
  total_verified_cards: number;
  mastered_cards: number;
  avg_stability_days: number;
  coding_tasks_total: number;
  coding_tasks_passed: number;
  domains: DomainMastery[];
  sources: SourceMastery[];
}

export interface RecommendedSource {
  kind: "catalog" | "external";
  channel_id: string | null;
  url: string | null;
  label: string;
}

export interface SkillAssetItem {
  asset_id: number;
  title: string;
  source_name: string;
  collection_title: string;
  asset_type: string;
  completed: boolean;
  is_manual: boolean;
}

export interface SkillCodingItem {
  task_id: number;
  slug: string;
  title: string;
  language: string;
  difficulty: string;
  passed: boolean;
  attempts: number;
  is_manual: boolean;
}

export interface RubricItem {
  label: string;
  met: boolean;
}

export interface SkillEvidenceRecord {
  id: number;
  skill_id: number;
  evidence_type: "rubric_artifact" | "external_proof";
  title: string;
  notes: string;
  artifact_ref: string | null;
  rubric: RubricItem[];
  passed: boolean;
  created_at: string;
}

export type SkillStage =
  | "gap"
  | "not_started"
  | "exposure"
  | "theory"
  | "practicing"
  | "mastered";

export type CoverageStatus = "gap" | "partial" | "covered";

export interface RoleSkillStatus {
  id: number;
  role_id: number;
  slug: string;
  name: string;
  description: string;
  target_level: number;
  current_level: number;
  weight_read: number;
  weight_retain: number;
  weight_prove: number;
  read_score: number;
  retain_score: number;
  prove_score: number;
  stage: SkillStage;
  coverage_status: CoverageStatus;
  is_rusty: boolean;
  assets_total: number;
  assets_completed: number;
  read_target: number;
  cards_total: number;
  avg_stability_days: number;
  avg_retrievability_pct: number;
  coding_total: number;
  coding_passed: number;
  proofs_completed: number;
  prove_target: number;
  matched_assets: SkillAssetItem[];
  matched_coding: SkillCodingItem[];
  evidences: SkillEvidenceRecord[];
  recommended_sources: RecommendedSource[];
}

export interface RoleDetail {
  id: number;
  slug: string;
  name: string;
  domain_tag: string;
  description: string;
  is_builtin: boolean;
  readiness_pct: number;
  skills_total: number;
  skills_mastered: number;
  skills_covered: number;
  skills_gap: number;
  skills: RoleSkillStatus[];
}

export interface CreateRoleInput {
  name: string;
  domain_tag: string;
  description: string;
}

export interface CreateRoleSkillInput {
  role_id: number;
  name: string;
  description: string;
  target_level?: number;
  weight_read?: number;
  weight_retain?: number;
  weight_prove?: number;
  match_patterns?: string[];
}

export interface AddSkillEvidenceInput {
  skill_id: number;
  evidence_type: "rubric_artifact" | "external_proof";
  title: string;
  notes: string;
  artifact_ref?: string | null;
  rubric: RubricItem[];
}

export type ScheduleRecurrence = "weekly" | "once";
export type FocusTargetKind = "asset" | "collection" | "review" | "coding" | "any_study";
export type FocusUnlockMode = "time" | "goal" | "both";

export interface StudyScheduleRecord {
  id: number;
  title: string;
  recurrence: ScheduleRecurrence;
  days_mask: number;
  one_time_date: string | null;
  start_time: string;
  end_time: string;
  target_kind: FocusTargetKind;
  target_id: number | null;
  target_label: string;
  target_count: number;
  unlock_mode: FocusUnlockMode;
  min_active_minutes: number;
  enabled: boolean;
  created_at: string;
}

export interface CreateScheduleInput {
  title: string;
  recurrence: ScheduleRecurrence;
  days_mask: number;
  one_time_date: string | null;
  start_time: string;
  end_time: string;
  target_kind: FocusTargetKind;
  target_id: number | null;
  target_count: number;
  unlock_mode: FocusUnlockMode;
  min_active_minutes: number;
}

export interface StartAdhocSessionInput {
  title: string;
  target_kind: FocusTargetKind;
  target_id: number | null;
  target_count: number;
  unlock_mode: FocusUnlockMode;
  duration_minutes: number;
  min_active_minutes: number;
}

export interface FocusGoalProgress {
  goal_met: boolean;
  time_met: boolean;
  can_unlock: boolean;
  remaining_secs: number;
  active_secs: number;
  min_active_secs: number;
  min_active_met: boolean;
  current_units: number;
  required_units: number;
}

export interface ActiveFocusSession {
  id: number;
  schedule_id: number | null;
  title: string;
  target_kind: FocusTargetKind;
  target_id: number | null;
  target_label: string;
  initial_asset_id: number | null;
  target_count: number;
  unlock_mode: FocusUnlockMode;
  planned_duration_secs: number;
  min_active_secs: number;
  started_at: string;
  ends_at: string | null;
  active_secs: number;
  escape_attempts: number;
  progress: FocusGoalProgress;
}

export interface UpcomingScheduleAlert {
  schedule_id: number;
  title: string;
  start_time: string;
  end_time: string;
  starts_in_secs: number;
  target_kind: FocusTargetKind;
  target_id: number | null;
  target_label: string;
}

export interface FocusSessionHistoryRecord {
  id: number;
  title: string;
  target_kind: FocusTargetKind;
  target_label: string;
  unlock_mode: FocusUnlockMode;
  started_at: string;
  ended_at: string | null;
  status: "completed" | "broken";
  active_secs: number;
  escape_attempts: number;
  break_reason: string | null;
}

export interface FocusTickResponse {
  active_session: ActiveFocusSession | null;
  upcoming_alert: UpcomingScheduleAlert | null;
  auto_started: boolean;
  auto_unlocked: boolean;
}
