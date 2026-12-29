mod adapters;
mod ai;
mod config;
mod db;
mod focus;
mod fsrs;
mod media;
mod roles;
mod runner;
mod translate;

use adapters::coding_curriculum::{self, CodingTaskRecord};
use adapters::imscc;
use adapters::kolibri::{self, KolibriChannelSummary};
use adapters::local_pack::{self, ImportReport};
use adapters::oer_catalog::{self, CatalogChannel, CatalogEntry, OerBookSummary};
use adapters::wikimedia::{self, WikimediaSearchHit};
use ai::AiDraftReport;
use focus::{
    ActiveFocusSession, CreateScheduleInput, FocusGuardState, FocusSessionHistoryRecord,
    FocusTickResponse, StartAdhocSessionInput, StudyScheduleRecord,
};
use runner::{RunOutcome, RuntimeStatus};
use chrono::{Local, Utc};
use config::AppSettings;
use db::{
    AssetDetail, AssetRecord, CollectionRecord, CreateAssetInput, CreateCollectionInput,
    CreateItemInput, CreateSourceInput, DashboardSummary, FtsSearchHit, LearningItemDetail,
    MasteryReport, ReviewResult, SourceRecord, UpdateItemInput,
};
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::http::{header, Response, StatusCode};
use tauri::{Emitter, Manager, State};

#[derive(Debug, Clone, serde::Serialize)]
struct CatalogDownloadProgress {
    channel_id: String,
    completed: usize,
    total: usize,
    current_title: String,
}

const MAX_TEXT_READ_BYTES: u64 = 10 * 1024 * 1024;
const MAX_PDF_READ_BYTES: u64 = 150 * 1024 * 1024;

struct AppContext {
    settings: AppSettings,
    conn: Connection,
}

struct AppState(Mutex<AppContext>);

fn init_context() -> Result<AppContext, String> {
    let settings = config::load_settings();
    config::ensure_library_dirs(&settings.library_dir)?;
    let conn = db::open_db(&settings.db_path())?;
    Ok(AppContext { settings, conn })
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    Ok(ctx.settings.clone())
}

#[tauri::command]
fn update_settings(
    state: State<AppState>,
    mut settings: AppSettings,
) -> Result<AppSettings, String> {
    settings.validate_and_normalize()?;
    let mut ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    let dir_changed = ctx.settings.library_dir != settings.library_dir;

    if dir_changed {
        config::ensure_library_dirs(&settings.library_dir)?;
        let new_conn = db::open_db(&settings.db_path())?;
        ctx.conn = new_conn;
    }

    config::save_settings(&settings)?;
    ctx.settings = settings.clone();
    Ok(settings)
}

#[tauri::command]
fn get_dashboard_summary(state: State<AppState>) -> Result<DashboardSummary, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::get_dashboard_summary(&ctx.conn, Utc::now())
}

#[tauri::command]
fn get_due_queue(
    state: State<AppState>,
    domain_filter: Option<String>,
    source_id_filter: Option<i64>,
) -> Result<Vec<LearningItemDetail>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::get_due_queue(
        &ctx.conn,
        Utc::now(),
        domain_filter.as_deref(),
        source_id_filter,
        ctx.settings.daily_new_limit,
        ctx.settings.daily_review_limit,
        ctx.settings.desired_retention,
        ctx.settings.leech_threshold,
    )
}

#[tauri::command]
fn submit_review(
    state: State<AppState>,
    item_id: i64,
    rating: i64,
    elapsed_ms: Option<i64>,
) -> Result<ReviewResult, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::submit_review(
        &ctx.conn,
        item_id,
        rating,
        elapsed_ms,
        Utc::now(),
        ctx.settings.desired_retention,
        ctx.settings.leech_threshold,
    )
}

#[tauri::command]
fn flag_item(state: State<AppState>, item_id: i64, reason: String) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::flag_item(&ctx.conn, item_id, &reason)
}

#[tauri::command]
fn unflag_item(state: State<AppState>, item_id: i64) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::unflag_item(&ctx.conn, item_id)
}

#[tauri::command]
fn list_sources(state: State<AppState>) -> Result<Vec<SourceRecord>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::list_sources(&ctx.conn)
}

#[tauri::command]
fn create_source(state: State<AppState>, input: CreateSourceInput) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::create_source(&ctx.conn, input)
}

#[tauri::command]
fn list_collections(
    state: State<AppState>,
    source_id: Option<i64>,
) -> Result<Vec<CollectionRecord>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::list_collections(&ctx.conn, source_id)
}

#[tauri::command]
fn create_collection(state: State<AppState>, input: CreateCollectionInput) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::create_collection(&ctx.conn, input)
}

#[tauri::command]
fn list_assets(
    state: State<AppState>,
    collection_id: Option<i64>,
) -> Result<Vec<AssetRecord>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::list_assets(&ctx.conn, collection_id)
}

#[tauri::command]
fn list_assets_detailed(
    state: State<AppState>,
    domain_filter: Option<String>,
    source_id_filter: Option<i64>,
) -> Result<Vec<AssetDetail>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::list_assets_detailed(&ctx.conn, domain_filter.as_deref(), source_id_filter)
}

#[tauri::command]
fn get_asset_detail(state: State<AppState>, asset_id: i64) -> Result<AssetDetail, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::get_asset_detail(&ctx.conn, asset_id)
}

#[tauri::command]
fn create_asset(state: State<AppState>, input: CreateAssetInput) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::create_asset(&ctx.conn, input)
}

#[tauri::command]
fn delete_asset(state: State<AppState>, asset_id: i64) -> Result<(), String> {
    let (library_dir, rel_path) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let rel = db::delete_asset(&ctx.conn, asset_id)?;
        (ctx.settings.library_dir.clone(), rel)
    };
    if rel_path.starts_with("media/") {
        if let Ok(full_path) = media::resolve_asset_path(Path::new(&library_dir), &rel_path) {
            if full_path.is_file() {
                let _ = fs::remove_file(full_path);
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn read_asset_text(state: State<AppState>, asset_id: i64) -> Result<String, String> {
    let (library_dir, rel_path) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let detail = db::get_asset_detail(&ctx.conn, asset_id)?;
        (ctx.settings.library_dir.clone(), detail.rel_path)
    };
    let path = media::resolve_asset_path(Path::new(&library_dir), &rel_path)?;
    let meta = fs::metadata(&path)
        .map_err(|e| format!("Local asset file not found '{}': {e}", path.display()))?;
    if meta.len() > MAX_TEXT_READ_BYTES {
        return Err("Text document exceeds 10 MB limit.".to_string());
    }
    fs::read_to_string(&path).map_err(|e| format!("Failed to read text asset: {e}"))
}

#[tauri::command]
fn read_asset_bytes(
    state: State<AppState>,
    asset_id: i64,
) -> Result<tauri::ipc::Response, String> {
    let (library_dir, rel_path) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let detail = db::get_asset_detail(&ctx.conn, asset_id)?;
        (ctx.settings.library_dir.clone(), detail.rel_path)
    };
    let path = media::resolve_asset_path(Path::new(&library_dir), &rel_path)?;
    let meta = fs::metadata(&path)
        .map_err(|e| format!("Local asset file not found '{}': {e}", path.display()))?;
    if meta.len() > MAX_PDF_READ_BYTES {
        return Err("Binary asset exceeds 150 MB direct load limit.".to_string());
    }
    let bytes = fs::read(&path).map_err(|e| format!("Failed to read binary asset: {e}"))?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
fn pick_import_files() -> Result<Vec<String>, String> {
    let files = rfd::FileDialog::new()
        .add_filter(
            "Study Materials",
            &[
                "pdf", "md", "markdown", "txt", "html", "htm", "mp3", "wav", "ogg", "m4a",
                "flac", "mp4", "webm", "mkv", "zip",
            ],
        )
        .pick_files();
    Ok(files
        .unwrap_or_default()
        .into_iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect())
}

#[tauri::command]
fn pick_import_folder() -> Result<Option<String>, String> {
    Ok(rfd::FileDialog::new()
        .pick_folder()
        .map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
fn import_local_files(
    state: State<AppState>,
    source_id: i64,
    collection_id: i64,
    paths: Vec<String>,
) -> Result<ImportReport, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    let path_bufs: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    local_pack::import_local_paths(
        &ctx.conn,
        Path::new(&ctx.settings.library_dir),
        source_id,
        collection_id,
        &path_bufs,
    )
}

#[tauri::command]
fn import_local_folder(
    state: State<AppState>,
    source_id: i64,
    collection_id: i64,
    folder_path: String,
) -> Result<ImportReport, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    local_pack::import_local_folder(
        &ctx.conn,
        Path::new(&ctx.settings.library_dir),
        source_id,
        collection_id,
        Path::new(&folder_path),
    )
}

#[tauri::command]
fn import_local_zip(
    state: State<AppState>,
    source_id: i64,
    collection_id: i64,
    zip_path: String,
) -> Result<ImportReport, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    local_pack::import_local_zip(
        &ctx.conn,
        Path::new(&ctx.settings.library_dir),
        source_id,
        collection_id,
        Path::new(&zip_path),
    )
}

#[tauri::command]
fn create_learning_item(state: State<AppState>, input: CreateItemInput) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::create_learning_item(&ctx.conn, input, Utc::now())
}

#[tauri::command]
fn update_learning_item(state: State<AppState>, input: UpdateItemInput) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::update_learning_item(&ctx.conn, input)
}

#[tauri::command]
fn delete_learning_item(state: State<AppState>, item_id: i64) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::delete_learning_item(&ctx.conn, item_id)
}

#[tauri::command]
fn list_items(
    state: State<AppState>,
    status_filter: Option<String>,
    domain_filter: Option<String>,
    source_id_filter: Option<i64>,
    search: Option<String>,
) -> Result<Vec<LearningItemDetail>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::list_items(
        &ctx.conn,
        status_filter.as_deref(),
        domain_filter.as_deref(),
        source_id_filter,
        search.as_deref(),
        Utc::now(),
        ctx.settings.desired_retention,
        ctx.settings.leech_threshold,
    )
}

#[tauri::command]
fn search_fts(
    state: State<AppState>,
    query: String,
    limit: Option<i64>,
) -> Result<Vec<FtsSearchHit>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::search_fts(&ctx.conn, &query, limit.unwrap_or(20))
}

#[tauri::command]
fn seed_cybersec_starter(state: State<AppState>) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::seed_cybersec_starter(&ctx.conn, Some(Path::new(&ctx.settings.library_dir)), Utc::now())
}

#[tauri::command]
fn list_catalog_channels(state: State<AppState>) -> Result<Vec<CatalogChannel>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    let mut channels = oer_catalog::list_catalog_channels();
    for ch in &mut channels {
        if let Ok((count, first_id, _)) =
            db::get_saved_collection_stats(&ctx.conn, &ch.source_slug, &ch.collection_title)
        {
            ch.saved_count = count;
            ch.first_asset_id = first_id;
        }
    }
    Ok(channels)
}

#[tauri::command]
async fn fetch_channel_entries(channel_id: String) -> Result<Vec<CatalogEntry>, String> {
    oer_catalog::fetch_channel_entries(&channel_id).await
}

#[tauri::command]
async fn search_open_textbooks(query: String) -> Result<Vec<OerBookSummary>, String> {
    oer_catalog::search_open_textbooks(&query).await
}

async fn download_and_store_entries(
    app: &tauri::AppHandle,
    state: &State<'_, AppState>,
    channel: &CatalogChannel,
    entries: Vec<CatalogEntry>,
    pre_skipped_dupes: i64,
) -> Result<ImportReport, String> {
    let total = entries.len();
    let mut report = ImportReport {
        imported: 0,
        skipped_duplicates: pre_skipped_dupes,
        skipped_unsupported: 0,
        asset_ids: Vec::new(),
    };
    if total == 0 {
        return Ok(report);
    }

    let (source_id, collection_id, lib_dir) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let sid = db::get_source_id_by_slug(&ctx.conn, &channel.source_slug)?;
        let cid = db::get_or_create_collection(
            &ctx.conn,
            sid,
            &channel.collection_title,
            Some("Saved Offline"),
        )?;
        (sid, cid, PathBuf::from(&ctx.settings.library_dir))
    };

    let mut completed = 0usize;
    for chunk in entries.chunks(6) {
        let mut handles = Vec::with_capacity(chunk.len());
        for entry in chunk {
            let entry_clone = entry.clone();
            handles.push(tauri::async_runtime::spawn(async move {
                let bytes = oer_catalog::download_catalog_file(&entry_clone.download_url).await;
                (entry_clone, bytes)
            }));
        }

        let mut downloaded = Vec::with_capacity(handles.len());
        for h in handles {
            let (entry, res) = h
                .await
                .map_err(|e| format!("Download worker failed: {e}"))?;
            completed += 1;
            let _ = app.emit(
                "catalog-download-progress",
                CatalogDownloadProgress {
                    channel_id: channel.id.clone(),
                    completed,
                    total,
                    current_title: entry.title.clone(),
                },
            );
            match res {
                Ok(bytes) => downloaded.push((entry, bytes)),
                Err(_) => report.skipped_unsupported += 1,
            }
        }

        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        for (entry, bytes) in downloaded {
            match local_pack::store_and_index_bytes(
                &ctx.conn,
                &lib_dir,
                &channel.source_slug,
                collection_id,
                &entry.filename,
                &entry.asset_type,
                &bytes,
            )? {
                Some(id) => {
                    report.imported += 1;
                    report.asset_ids.push(id);
                }
                None => report.skipped_duplicates += 1,
            }
        }
    }

    if report.imported > 0 {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        db::mark_source_synced(&ctx.conn, source_id, Utc::now())?;
    }
    Ok(report)
}

#[tauri::command]
async fn download_catalog_entries(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    channel_id: String,
    entries: Vec<CatalogEntry>,
) -> Result<ImportReport, String> {
    let channel = oer_catalog::channel_by_id(&channel_id)?;
    for e in &entries {
        if e.channel_id != channel_id {
            return Err("Catalog entry does not match selected channel.".to_string());
        }
    }
    download_and_store_entries(&app, &state, &channel, entries, 0).await
}

#[tauri::command]
async fn download_full_course(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    channel_id: String,
) -> Result<ImportReport, String> {
    let channel = oer_catalog::channel_by_id(&channel_id)?;
    let all_entries = oer_catalog::fetch_channel_entries(&channel_id).await?;

    let existing_names: std::collections::HashSet<String> = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        db::get_saved_collection_stats(&ctx.conn, &channel.source_slug, &channel.collection_title)
            .map(|(_, _, names)| names.into_iter().collect())
            .unwrap_or_default()
    };

    let mut pending = Vec::new();
    let mut skipped = 0i64;
    for e in all_entries {
        let sanitized = local_pack::sanitize_filename(&e.filename);
        if existing_names.contains(&e.filename) || existing_names.contains(&sanitized) {
            skipped += 1;
        } else {
            pending.push(e);
        }
    }

    download_and_store_entries(&app, &state, &channel, pending, skipped).await
}

#[tauri::command]
fn detect_coding_runtimes() -> RuntimeStatus {
    runner::detect_runtimes()
}

#[tauri::command]
fn seed_coding_labs(state: State<AppState>) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    coding_curriculum::seed_verified_coding_labs(&ctx.conn)
}

#[tauri::command]
fn list_coding_tasks(
    state: State<AppState>,
    domain_filter: Option<String>,
    language_filter: Option<String>,
) -> Result<Vec<CodingTaskRecord>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::list_coding_tasks(&ctx.conn, domain_filter.as_deref(), language_filter.as_deref())
}

#[tauri::command]
async fn run_coding_task(
    state: State<'_, AppState>,
    task_id: i64,
    user_code: String,
) -> Result<RunOutcome, String> {
    let (language, test_harness) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let task = db::get_coding_task(&ctx.conn, task_id)?;
        (task.language, task.test_harness)
    };

    let code_copy = user_code.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        runner::run_code(&language, &code_copy, &test_harness, 5_000)
    })
    .await
    .map_err(|e| format!("Sandbox runner task failed: {e}"))??;

    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::record_coding_attempt(
        &ctx.conn,
        task_id,
        outcome.passed,
        outcome.duration_ms,
        outcome.exit_code,
        outcome.timed_out,
        &user_code,
        Utc::now(),
    )?;
    Ok(outcome)
}

#[tauri::command]
fn pick_json_file() -> Result<Option<String>, String> {
    Ok(rfd::FileDialog::new()
        .add_filter("Exercism JSON", &["json"])
        .pick_file()
        .map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
fn import_exercism_json_file(
    state: State<AppState>,
    path: String,
    language: String,
) -> Result<i64, String> {
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read JSON file '{path}': {e}"))?;
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    coding_curriculum::import_exercism_canonical_json(&ctx.conn, &text, &language)
}

#[tauri::command]
fn get_mastery_report(state: State<AppState>) -> Result<MasteryReport, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::get_mastery_report(&ctx.conn, Utc::now())
}

#[tauri::command]
fn set_asset_completed(
    state: State<AppState>,
    asset_id: i64,
    completed: bool,
) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    db::set_asset_completed(&ctx.conn, asset_id, completed, Utc::now())
}

#[tauri::command]
fn list_roles_detailed(state: State<AppState>) -> Result<Vec<roles::RoleDetail>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::list_roles_detailed(&ctx.conn, Utc::now())
}

#[tauri::command]
fn create_role(state: State<AppState>, input: roles::CreateRoleInput) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::create_role(&ctx.conn, input)
}

#[tauri::command]
fn delete_role(state: State<AppState>, role_id: i64) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::delete_role(&ctx.conn, role_id)
}

#[tauri::command]
fn create_role_skill(
    state: State<AppState>,
    input: roles::CreateRoleSkillInput,
) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::create_role_skill(&ctx.conn, input)
}

#[tauri::command]
fn delete_role_skill(state: State<AppState>, skill_id: i64) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::delete_role_skill(&ctx.conn, skill_id)
}

#[tauri::command]
fn link_skill_target(
    state: State<AppState>,
    skill_id: i64,
    link_type: String,
    target_id: i64,
) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::link_skill_target(&ctx.conn, skill_id, &link_type, target_id)
}

#[tauri::command]
fn unlink_skill_target(
    state: State<AppState>,
    skill_id: i64,
    link_type: String,
    target_id: i64,
) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::unlink_skill_target(&ctx.conn, skill_id, &link_type, target_id)
}

#[tauri::command]
fn add_skill_evidence(
    state: State<AppState>,
    input: roles::AddSkillEvidenceInput,
) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::add_skill_evidence(&ctx.conn, input)
}

#[tauri::command]
async fn download_custom_github_repo(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    repo_input: String,
    branch: Option<String>,
    subpath: Option<String>,
    collection_title: Option<String>,
) -> Result<ImportReport, String> {
    let (owner, repo, resolved_branch, entries) =
        oer_catalog::fetch_custom_github_entries(&repo_input, branch.as_deref(), subpath.as_deref())
            .await?;
    let total = entries.len();
    let mut report = ImportReport {
        imported: 0,
        skipped_duplicates: 0,
        skipped_unsupported: 0,
        asset_ids: Vec::new(),
    };
    if total == 0 {
        return Ok(report);
    }
    let col_title = collection_title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{owner}/{repo}"));
    let channel_id = format!("custom:{owner}/{repo}");

    let (source_id, collection_id, lib_dir) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let sid = db::get_source_id_by_slug(&ctx.conn, "custom-github")?;
        let cid = db::get_or_create_collection(
            &ctx.conn,
            sid,
            &col_title,
            Some(&format!("GitHub · {resolved_branch}")),
        )?;
        (sid, cid, PathBuf::from(&ctx.settings.library_dir))
    };

    let mut completed = 0usize;
    for chunk in entries.chunks(6) {
        let mut handles = Vec::with_capacity(chunk.len());
        for entry in chunk {
            let entry_clone = entry.clone();
            handles.push(tauri::async_runtime::spawn(async move {
                let bytes = oer_catalog::download_github_raw_file(&entry_clone.download_url).await;
                (entry_clone, bytes)
            }));
        }
        let mut downloaded = Vec::with_capacity(handles.len());
        for h in handles {
            let (entry, res) = h
                .await
                .map_err(|e| format!("Download worker failed: {e}"))?;
            completed += 1;
            let _ = app.emit(
                "catalog-download-progress",
                CatalogDownloadProgress {
                    channel_id: channel_id.clone(),
                    completed,
                    total,
                    current_title: entry.title.clone(),
                },
            );
            match res {
                Ok(bytes) => downloaded.push((entry, bytes)),
                Err(_) => report.skipped_unsupported += 1,
            }
        }
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        for (entry, bytes) in downloaded {
            match local_pack::store_and_index_bytes(
                &ctx.conn,
                &lib_dir,
                &format!("custom-github/{owner}_{repo}"),
                collection_id,
                &entry.filename,
                &entry.asset_type,
                &bytes,
            )? {
                Some(id) => {
                    report.imported += 1;
                    report.asset_ids.push(id);
                }
                None => report.skipped_duplicates += 1,
            }
        }
    }
    if report.imported > 0 {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        db::mark_source_synced(&ctx.conn, source_id, Utc::now())?;
    }
    Ok(report)
}

#[tauri::command]
async fn download_open_textbook_pdf(
    state: State<'_, AppState>,
    title: String,
    pdf_url: String,
) -> Result<i64, String> {
    let bytes = oer_catalog::download_pdf_bytes(&pdf_url).await?;
    let slug_name: String = title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .chars()
        .take(64)
        .collect();
    let filename = format!("{}.pdf", if slug_name.is_empty() { "textbook" } else { &slug_name });
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    let sid = db::get_source_id_by_slug(&ctx.conn, "open-textbook-library")?;
    let cid = db::get_or_create_collection(&ctx.conn, sid, "Open Textbook Library PDFs", Some("Saved Offline"))?;
    let lib_dir = PathBuf::from(&ctx.settings.library_dir);
    match local_pack::store_and_index_bytes(
        &ctx.conn,
        &lib_dir,
        "open-textbook-library",
        cid,
        &filename,
        "pdf",
        &bytes,
    )? {
        Some(id) => {
            db::mark_source_synced(&ctx.conn, sid, Utc::now())?;
            Ok(id)
        }
        None => Err("This PDF is already saved in your offline Library.".into()),
    }
}

#[derive(Debug, Clone, serde::Serialize)]
struct CustomRepoPreview {
    owner: String,
    repo: String,
    branch: String,
    entries: Vec<CatalogEntry>,
}

#[tauri::command]
async fn preview_wikimedia_topic(
    site: String,
    lang: String,
    title: String,
) -> Result<wikimedia::WikimediaPreview, String> {
    wikimedia::preview_topic(&site, &lang, &title).await
}

#[tauri::command]
async fn preview_catalog_entry(download_url: String) -> Result<String, String> {
    let bytes = if download_url.starts_with("wikibooks://") {
        oer_catalog::download_catalog_file(&download_url).await?
    } else if download_url.starts_with("https://raw.githubusercontent.com/") {
        oer_catalog::download_github_raw_file(&download_url).await?
    } else {
        oer_catalog::download_catalog_file(&download_url).await?
    };
    let text = String::from_utf8_lossy(&bytes);
    Ok(wikimedia::truncate_markdown_excerpt(&text, 2600))
}

#[tauri::command]
async fn preview_custom_github_repo(
    repo_input: String,
    branch: Option<String>,
    subpath: Option<String>,
) -> Result<CustomRepoPreview, String> {
    let (owner, repo, resolved_branch, entries) =
        oer_catalog::fetch_custom_github_entries(&repo_input, branch.as_deref(), subpath.as_deref())
            .await?;
    Ok(CustomRepoPreview {
        owner,
        repo,
        branch: resolved_branch,
        entries,
    })
}

#[tauri::command]
async fn search_wikimedia_topics(
    site: String,
    lang: String,
    query: String,
) -> Result<Vec<WikimediaSearchHit>, String> {
    wikimedia::search_topics(&site, &lang, &query).await
}

#[tauri::command]
async fn save_wikimedia_offline(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    site: String,
    lang: String,
    title: String,
    include_subpages: bool,
) -> Result<ImportReport, String> {
    let (valid_site, valid_lang) = wikimedia::validate_site_and_lang(&site, &lang)?;
    let site_owned = valid_site.to_string();
    let lang_owned = valid_lang.to_string();
    let source_slug = if site_owned == "wikipedia" {
        "wikipedia"
    } else {
        "wikibooks"
    };
    let col_title = if site_owned == "wikibooks" && include_subpages {
        format!("{} (Wikibooks {})", title.trim(), lang_owned.to_uppercase())
    } else if site_owned == "wikipedia" {
        format!("Wikipedia Articles ({})", lang_owned.to_uppercase())
    } else {
        format!("Wikibooks Pages ({})", lang_owned.to_uppercase())
    };

    let page_titles = if site_owned == "wikibooks" && include_subpages {
        wikimedia::list_wikibook_chapters(&lang_owned, &title, 35).await?
    } else {
        vec![title.trim().to_string()]
    };

    let (source_id, collection_id, lib_dir) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let sid = db::get_source_id_by_slug(&ctx.conn, source_slug)?;
        let cid = db::get_or_create_collection(&ctx.conn, sid, &col_title, Some("CC BY-SA 4.0"))?;
        (sid, cid, PathBuf::from(&ctx.settings.library_dir))
    };

    let total = page_titles.len();
    let mut report = ImportReport {
        imported: 0,
        skipped_duplicates: 0,
        skipped_unsupported: 0,
        asset_ids: Vec::new(),
    };
    let mut completed = 0usize;

    for chunk in page_titles.chunks(4) {
        let mut handles = Vec::with_capacity(chunk.len());
        for pt in chunk {
            let s = site_owned.clone();
            let l = lang_owned.clone();
            let t = pt.clone();
            handles.push(tauri::async_runtime::spawn(async move {
                let res = wikimedia::fetch_page_markdown(&s, &l, &t).await;
                (t, res)
            }));
        }
        let mut fetched = Vec::with_capacity(handles.len());
        for h in handles {
            let (pt, res) = h
                .await
                .map_err(|e| format!("Wikimedia worker failed: {e}"))?;
            completed += 1;
            let _ = app.emit(
                "catalog-download-progress",
                CatalogDownloadProgress {
                    channel_id: format!("wikimedia:{site_owned}:{title}"),
                    completed,
                    total,
                    current_title: pt.clone(),
                },
            );
            match res {
                Ok(Some(md)) => fetched.push((pt, md)),
                Ok(None) | Err(_) => report.skipped_unsupported += 1,
            }
        }
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        for (idx_off, (pt, md)) in fetched.into_iter().enumerate() {
            let safe_stem: String = pt
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
                .collect();
            let fname = if include_subpages && site_owned == "wikibooks" {
                format!("{:02}_{}.md", completed.saturating_sub(idx_off), safe_stem.trim_matches('_'))
            } else {
                format!("{}.md", safe_stem.trim_matches('_'))
            };
            match local_pack::store_and_index_bytes(
                &ctx.conn,
                &lib_dir,
                source_slug,
                collection_id,
                &fname,
                "markdown",
                md.as_bytes(),
            )? {
                Some(id) => {
                    report.imported += 1;
                    report.asset_ids.push(id);
                }
                None => report.skipped_duplicates += 1,
            }
        }
    }

    if report.imported > 0 {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        db::mark_source_synced(&ctx.conn, source_id, Utc::now())?;
    }
    Ok(report)
}

#[tauri::command]
async fn refresh_wikimedia_asset(
    state: State<'_, AppState>,
    asset_id: i64,
) -> Result<String, String> {
    let (library_dir, rel_path, asset_type) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let detail = db::get_asset_detail(&ctx.conn, asset_id)?;
        (ctx.settings.library_dir.clone(), detail.rel_path, detail.asset_type)
    };
    if asset_type != "markdown" {
        return Err("Only Markdown Wikimedia assets can be refreshed.".to_string());
    }
    let path = media::resolve_asset_path(Path::new(&library_dir), &rel_path)?;
    let current = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read local Wikimedia asset: {e}"))?;
    let Some((site, lang, title)) = wikimedia::parse_wikimedia_source_header(&current) else {
        return Err("This document does not have a Wikimedia source header.".to_string());
    };
    let Some(fresh_md) = wikimedia::fetch_page_markdown(&site, &lang, &title).await? else {
        return Err("Wikimedia returned no readable content for this page.".to_string());
    };

    fs::write(&path, fresh_md.as_bytes())
        .map_err(|e| format!("Failed to update local Wikimedia file: {e}"))?;

    let checksum = local_pack::sha256_hex(fresh_md.as_bytes());
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    let asset_title: String = ctx
        .conn
        .query_row(
            "SELECT title FROM assets WHERE id = ?1",
            rusqlite::params![asset_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to look up asset title: {e}"))?;
    let tx = ctx
        .conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start refresh transaction: {e}"))?;
    tx.execute(
        "UPDATE assets SET checksum_sha256 = ?1 WHERE id = ?2",
        rusqlite::params![checksum, asset_id],
    )
    .map_err(|e| format!("Failed to update asset checksum: {e}"))?;
    tx.execute(
        "DELETE FROM assets_fts WHERE asset_id = ?1",
        rusqlite::params![asset_id],
    )
    .map_err(|e| format!("Failed to clear old FTS entries: {e}"))?;
    for (locator, body) in local_pack::chunk_markdown_for_fts(&fresh_md) {
        if !body.is_empty() {
            tx.execute(
                "INSERT INTO assets_fts (asset_id, title, locator, body) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![asset_id, asset_title, locator, body],
            )
            .map_err(|e| format!("Failed to re-index refreshed markdown chunk: {e}"))?;
        }
    }
    tx.commit()
        .map_err(|e| format!("Failed to commit refresh transaction: {e}"))?;

    Ok(fresh_md)
}

#[tauri::command]
fn list_asset_translation_langs(state: State<AppState>, asset_id: i64) -> Result<Vec<String>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    translate::list_asset_translation_langs(&ctx.conn, asset_id)
}

#[tauri::command]
fn get_cached_translation(
    state: State<AppState>,
    asset_id: i64,
    target_lang: String,
) -> Result<Option<translate::TranslationResult>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    translate::get_cached_translation(&ctx.conn, asset_id, &target_lang)
}

#[tauri::command]
async fn translate_asset_sentences(
    state: State<'_, AppState>,
    asset_id: i64,
    source_lang: String,
    target_lang: String,
    sentences: Vec<String>,
) -> Result<translate::TranslationResult, String> {
    let clean_target = translate::validate_lang_code(&target_lang)?;
    let (ai_enabled, ollama_url, ollama_model, mut pairs) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        let existing = translate::get_cached_translation(&ctx.conn, asset_id, &clean_target)?
            .map(|r| r.pairs)
            .unwrap_or_default();
        (
            ctx.settings.ai_enabled,
            ctx.settings.ai_ollama_url.clone(),
            ctx.settings.ai_model.clone(),
            existing,
        )
    };

    let mut seen = std::collections::HashSet::new();
    let mut missing = Vec::new();
    let mut total_requested = 0usize;
    let mut cached_count = 0usize;
    for s in sentences {
        let key = s.trim().to_string();
        if key.is_empty() || !seen.insert(key.clone()) {
            continue;
        }
        total_requested += 1;
        if pairs.contains_key(&key) {
            cached_count += 1;
        } else {
            missing.push(key);
        }
    }

    if missing.is_empty() {
        return Ok(translate::TranslationResult {
            asset_id,
            target_lang: clean_target,
            source_lang,
            provider: "cache".into(),
            pairs,
            cached_count,
            translated_count: 0,
            total_requested,
            warning: None,
        });
    }

    let (new_pairs, provider, warning) = translate::translate_missing_sentences(
        ai_enabled,
        &ollama_url,
        &ollama_model,
        &source_lang,
        &clean_target,
        &missing,
    )
    .await?;

    let translated_count = new_pairs.len();
    for (k, v) in new_pairs {
        pairs.insert(k, v);
    }

    if translated_count > 0 {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        translate::save_cached_translation(
            &ctx.conn,
            asset_id,
            &clean_target,
            &source_lang,
            &provider,
            &pairs,
        )?;
    }

    Ok(translate::TranslationResult {
        asset_id,
        target_lang: clean_target,
        source_lang,
        provider,
        pairs,
        cached_count,
        translated_count,
        total_requested,
        warning,
    })
}

#[tauri::command]
async fn explain_sentence(
    state: State<'_, AppState>,
    original: String,
    translated: String,
    target_lang: String,
) -> Result<translate::SentenceExplanation, String> {
    let (ai_enabled, ollama_url, ollama_model) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        (
            ctx.settings.ai_enabled,
            ctx.settings.ai_ollama_url.clone(),
            ctx.settings.ai_model.clone(),
        )
    };
    translate::explain_sentence(
        ai_enabled,
        &ollama_url,
        &ollama_model,
        &original,
        &translated,
        &target_lang,
    )
    .await
}

#[tauri::command]
fn delete_skill_evidence(state: State<AppState>, evidence_id: i64) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    roles::delete_skill_evidence(&ctx.conn, evidence_id)
}

#[tauri::command]
fn scan_kolibri_channels(content_dir: String) -> Result<Vec<KolibriChannelSummary>, String> {
    kolibri::scan_kolibri_channels(Path::new(&content_dir))
}

#[tauri::command]
fn import_kolibri_channel(
    state: State<AppState>,
    content_dir: String,
    channel_id: String,
    max_items: Option<usize>,
) -> Result<ImportReport, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    kolibri::import_kolibri_channel(
        &ctx.conn,
        Path::new(&ctx.settings.library_dir),
        Path::new(&content_dir),
        &channel_id,
        max_items.unwrap_or(25),
    )
}

#[tauri::command]
fn pick_imscc_file() -> Result<Option<String>, String> {
    Ok(rfd::FileDialog::new()
        .add_filter("IMS Common Cartridge", &["imscc", "zip"])
        .pick_file()
        .map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
fn import_imscc_package(
    state: State<AppState>,
    source_id: Option<i64>,
    imscc_path: String,
) -> Result<ImportReport, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    imscc::import_imscc_package(
        &ctx.conn,
        Path::new(&ctx.settings.library_dir),
        source_id,
        Path::new(&imscc_path),
    )
}

#[tauri::command]
async fn generate_ai_drafts(
    state: State<'_, AppState>,
    asset_id: i64,
) -> Result<AiDraftReport, String> {
    let (ollama_url, model, library_dir, title, rel_path, asset_type) = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        if !ctx.settings.ai_enabled {
            return Err("Optional local AI is disabled. Enable it in Sources & Settings first.".to_string());
        }
        let detail = db::get_asset_detail(&ctx.conn, asset_id)?;
        (
            ctx.settings.ai_ollama_url.clone(),
            ctx.settings.ai_model.clone(),
            ctx.settings.library_dir.clone(),
            detail.title,
            detail.rel_path,
            detail.asset_type,
        )
    };

    if asset_type != "markdown" && asset_type != "html" {
        return Err("AI draft generation currently supports Markdown and HTML assets.".to_string());
    }

    let path = media::resolve_asset_path(Path::new(&library_dir), &rel_path)?;
    let meta = fs::metadata(&path)
        .map_err(|e| format!("Local asset file not found '{}': {e}", path.display()))?;
    if meta.len() > MAX_TEXT_READ_BYTES {
        return Err("Document exceeds 10 MB limit for local AI drafting.".to_string());
    }
    let source_text = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read source document: {e}"))?;

    // Run Ollama HTTP call WITHOUT holding the AppState mutex.
    let raw_output = ai::request_ollama_drafts(&ollama_url, &model, &title, &source_text).await?;
    let (candidates, rejected_ungrounded) =
        ai::parse_and_verify_ai_candidates(&source_text, &raw_output);

    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    let mut created_ids = Vec::new();
    let now = Utc::now();
    for cand in candidates {
        let id = db::create_learning_item(
            &ctx.conn,
            CreateItemInput {
                asset_id,
                item_type: cand.item_type,
                prompt: cand.prompt,
                answer: cand.answer,
                locator_json: cand.locator_json,
                verbatim_quote: cand.verbatim_quote,
                origin: Some("ai_assisted".to_string()),
                verify_status: Some("draft".to_string()),
            },
            now,
        )?;
        created_ids.push(id);
    }

    Ok(AiDraftReport {
        created_drafts: created_ids.len() as i64,
        rejected_ungrounded,
        created_ids,
    })
}

#[tauri::command]
fn list_study_schedules(state: State<AppState>) -> Result<Vec<StudyScheduleRecord>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    focus::list_schedules(&ctx.conn)
}

#[tauri::command]
fn create_study_schedule(
    state: State<AppState>,
    input: CreateScheduleInput,
) -> Result<i64, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    focus::create_schedule(&ctx.conn, input, Utc::now())
}

#[tauri::command]
fn toggle_study_schedule(
    state: State<AppState>,
    schedule_id: i64,
    enabled: bool,
) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    focus::toggle_schedule(&ctx.conn, schedule_id, enabled)
}

#[tauri::command]
fn delete_study_schedule(state: State<AppState>, schedule_id: i64) -> Result<(), String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    focus::delete_schedule(&ctx.conn, schedule_id)
}

#[tauri::command]
fn list_focus_history(
    state: State<AppState>,
    limit: Option<i64>,
) -> Result<Vec<FocusSessionHistoryRecord>, String> {
    let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
    focus::list_history(&ctx.conn, limit.unwrap_or(25))
}

#[tauri::command]
fn start_schedule_focus_session(
    app: tauri::AppHandle,
    state: State<AppState>,
    guard: State<FocusGuardState>,
    schedule_id: i64,
) -> Result<ActiveFocusSession, String> {
    let now_utc = Utc::now();
    let local_now = Local::now();
    let active = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        focus::start_session_from_schedule(
            &ctx.conn,
            schedule_id,
            now_utc,
            local_now.date_naive(),
            local_now.time(),
        )?
    };
    guard.reset_for_session(0, now_utc.timestamp_millis());
    focus::apply_window_lock(&app, &guard, true);
    Ok(active)
}

#[tauri::command]
fn start_adhoc_focus_session(
    app: tauri::AppHandle,
    state: State<AppState>,
    guard: State<FocusGuardState>,
    input: StartAdhocSessionInput,
) -> Result<ActiveFocusSession, String> {
    let now_utc = Utc::now();
    let local_now = Local::now();
    let active = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        focus::start_adhoc_session(&ctx.conn, input, now_utc, local_now.date_naive())?
    };
    guard.reset_for_session(0, now_utc.timestamp_millis());
    focus::apply_window_lock(&app, &guard, true);
    Ok(active)
}

#[tauri::command]
fn tick_focus_scheduler(
    app: tauri::AppHandle,
    state: State<AppState>,
    guard: State<FocusGuardState>,
) -> Result<FocusTickResponse, String> {
    let now_utc = Utc::now();
    let local_now = Local::now();
    let focused = app
        .get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false);
    let delta_secs = guard.consume_tick_delta_secs(now_utc.timestamp_millis());
    let escapes = guard.escape_attempts();
    let resp = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        focus::tick_scheduler(
            &ctx.conn,
            now_utc,
            local_now.date_naive(),
            local_now.time(),
            focused,
            delta_secs,
            escapes,
        )?
    };
    if resp.auto_started {
        guard.reset_for_session(0, now_utc.timestamp_millis());
        focus::apply_window_lock(&app, &guard, true);
    } else if resp.auto_unlocked || (resp.active_session.is_none() && guard.is_locked()) {
        focus::apply_window_lock(&app, &guard, false);
    }
    Ok(resp)
}

#[tauri::command]
fn emergency_unlock_focus_session(
    app: tauri::AppHandle,
    state: State<AppState>,
    guard: State<FocusGuardState>,
    reason: String,
) -> Result<FocusSessionHistoryRecord, String> {
    let hist = {
        let ctx = state.0.lock().map_err(|e| format!("State lock error: {e}"))?;
        focus::emergency_unlock(&ctx.conn, &reason, Utc::now())?
    };
    focus::apply_window_lock(&app, &guard, false);
    Ok(hist)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = init_context().expect("failed to initialize HardcorezLearn state");
    let guard = FocusGuardState::new();
    let guard_for_setup = guard.clone();
    tauri::Builder::default()
        .manage(AppState(Mutex::new(context)))
        .manage(guard)
        .setup(move |app| {
            let now_utc = Utc::now();
            let local_date = Local::now().date_naive();
            let restored = {
                let state = app.state::<AppState>();
                let res = match state.0.lock() {
                    Ok(ctx) => {
                        let _ = focus::reconcile_stale_active_sessions(&ctx.conn, now_utc, local_date);
                        focus::get_active_session(&ctx.conn, now_utc).ok().flatten()
                    }
                    Err(_) => None,
                };
                res
            };
            if let Some(sess) = restored {
                guard_for_setup.reset_for_session(sess.escape_attempts, now_utc.timestamp_millis());
                focus::apply_window_lock(app.handle(), &guard_for_setup, true);
            } else {
                focus::apply_window_lock(app.handle(), &guard_for_setup, false);
            }
            focus::spawn_refocus_guard(app.handle().clone(), guard_for_setup);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let guard = window.app_handle().state::<FocusGuardState>();
                if guard.is_locked() {
                    api.prevent_close();
                }
            }
        })
        .register_uri_scheme_protocol("hclmedia", |ctx, request| {
            let raw_id = request.uri().path().trim_matches('/');
            let Ok(asset_id) = raw_id.parse::<i64>() else {
                return Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
                    .body(b"Invalid media asset ID".to_vec())
                    .unwrap_or_else(|_| Response::new(Vec::new()));
            };

            let range_header = request
                .headers()
                .get(header::RANGE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());

            let lookup = {
                let state = ctx.app_handle().state::<AppState>();
                let Ok(guard) = state.0.lock() else {
                    return Response::builder()
                        .status(StatusCode::INTERNAL_SERVER_ERROR)
                        .body(b"State lock failed".to_vec())
                        .unwrap_or_else(|_| Response::new(Vec::new()));
                };
                db::get_asset_detail(&guard.conn, asset_id)
                    .map(|d| (guard.settings.library_dir.clone(), d.rel_path, d.asset_type))
            };

            match lookup {
                Ok((lib_dir, rel_path, asset_type)) => media::serve_media_request(
                    Path::new(&lib_dir),
                    &rel_path,
                    &asset_type,
                    range_header.as_deref(),
                ),
                Err(_) => Response::builder()
                    .status(StatusCode::NOT_FOUND)
                    .body(b"Asset not found".to_vec())
                    .unwrap_or_else(|_| Response::new(Vec::new())),
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            get_dashboard_summary,
            get_due_queue,
            submit_review,
            flag_item,
            unflag_item,
            list_sources,
            create_source,
            list_collections,
            create_collection,
            list_assets,
            list_assets_detailed,
            get_asset_detail,
            create_asset,
            delete_asset,
            read_asset_text,
            read_asset_bytes,
            pick_import_files,
            pick_import_folder,
            import_local_files,
            import_local_folder,
            import_local_zip,
            create_learning_item,
            update_learning_item,
            delete_learning_item,
            list_items,
            search_fts,
            seed_cybersec_starter,
            list_catalog_channels,
            fetch_channel_entries,
            search_open_textbooks,
            download_catalog_entries,
            download_full_course,
            detect_coding_runtimes,
            seed_coding_labs,
            list_coding_tasks,
            run_coding_task,
            pick_json_file,
            import_exercism_json_file,
            get_mastery_report,
            set_asset_completed,
            list_roles_detailed,
            create_role,
            delete_role,
            create_role_skill,
            delete_role_skill,
            link_skill_target,
            unlink_skill_target,
            add_skill_evidence,
            delete_skill_evidence,
            download_custom_github_repo,
            download_open_textbook_pdf,
            preview_wikimedia_topic,
            preview_catalog_entry,
            preview_custom_github_repo,
            search_wikimedia_topics,
            save_wikimedia_offline,
            refresh_wikimedia_asset,
            list_asset_translation_langs,
            get_cached_translation,
            translate_asset_sentences,
            explain_sentence,
            scan_kolibri_channels,
            import_kolibri_channel,
            pick_imscc_file,
            import_imscc_package,
            generate_ai_drafts,
            list_study_schedules,
            create_study_schedule,
            toggle_study_schedule,
            delete_study_schedule,
            list_focus_history,
            start_schedule_focus_session,
            start_adhoc_focus_session,
            tick_focus_scheduler,
            emergency_unlock_focus_session,
        ])
        .run(tauri::generate_context!())
        .expect("error while running HardcorezLearn");
}
