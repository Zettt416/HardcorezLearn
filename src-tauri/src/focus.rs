use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Timelike, Utc, Weekday};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tauri::Manager;

#[cfg(target_os = "windows")]
mod win32_focus {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, process_id: *mut u32) -> u32;
        fn AttachThreadInput(id_attach: u32, id_attach_to: u32, attach: i32) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd_show: i32) -> i32;
        fn BringWindowToTop(hwnd: *mut c_void) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    const SW_SHOW: i32 = 5;

    pub fn force_foreground(hwnd: *mut c_void) {
        if hwnd.is_null() {
            return;
        }
        unsafe {
            let fg = GetForegroundWindow();
            if fg == hwnd {
                return;
            }
            let cur_tid = GetCurrentThreadId();
            let fg_tid = if fg.is_null() {
                0
            } else {
                GetWindowThreadProcessId(fg, std::ptr::null_mut())
            };
            let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, 1) != 0;
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            if attached {
                let _ = AttachThreadInput(cur_tid, fg_tid, 0);
            }
        }
    }
}

#[derive(Clone)]
pub struct FocusGuardState {
    locked: Arc<AtomicBool>,
    escape_attempts: Arc<AtomicU64>,
    last_tick_ms: Arc<AtomicI64>,
}

impl FocusGuardState {
    pub fn new() -> Self {
        Self {
            locked: Arc::new(AtomicBool::new(false)),
            escape_attempts: Arc::new(AtomicU64::new(0)),
            last_tick_ms: Arc::new(AtomicI64::new(Utc::now().timestamp_millis())),
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }

    pub fn set_locked(&self, lock: bool) {
        self.locked.store(lock, Ordering::SeqCst);
    }

    pub fn escape_attempts(&self) -> i64 {
        self.escape_attempts.load(Ordering::SeqCst) as i64
    }

    pub fn reset_for_session(&self, initial_escapes: i64, now_ms: i64) {
        self.escape_attempts
            .store(initial_escapes.max(0) as u64, Ordering::SeqCst);
        self.last_tick_ms.store(now_ms, Ordering::SeqCst);
    }

    pub fn consume_tick_delta_secs(&self, now_ms: i64) -> i64 {
        let prev = self.last_tick_ms.swap(now_ms, Ordering::SeqCst);
        ((now_ms - prev) / 1000).clamp(0, 5)
    }
}

pub fn apply_window_lock(app: &tauri::AppHandle, guard: &FocusGuardState, lock: bool) {
    guard.set_locked(lock);
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    if lock {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_closable(false);
        let _ = win.set_minimizable(false);
        let _ = win.set_always_on_top(true);
        let _ = win.set_fullscreen(true);
        #[cfg(target_os = "windows")]
        if let Ok(hwnd) = win.hwnd() {
            win32_focus::force_foreground(hwnd.0);
        }
        let _ = win.set_focus();
    } else {
        let _ = win.set_fullscreen(false);
        let _ = win.set_always_on_top(false);
        let _ = win.set_closable(true);
        let _ = win.set_minimizable(true);
    }
}

pub fn spawn_refocus_guard(app: tauri::AppHandle, guard: FocusGuardState) {
    std::thread::spawn(move || {
        let mut last_escape_count_at: Option<Instant> = None;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(650));
            if !guard.is_locked() {
                continue;
            }
            let Some(win) = app.get_webview_window("main") else {
                continue;
            };
            let focused = win.is_focused().unwrap_or(true);
            let minimized = win.is_minimized().unwrap_or(false);
            let fullscreen = win.is_fullscreen().unwrap_or(true);
            if !focused || minimized || !fullscreen {
                if !focused || minimized {
                    let should_count = last_escape_count_at
                        .map(|t| t.elapsed() >= std::time::Duration::from_millis(3000))
                        .unwrap_or(true);
                    if should_count {
                        guard.escape_attempts.fetch_add(1, Ordering::SeqCst);
                        last_escape_count_at = Some(Instant::now());
                    }
                }
                let app_main = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if let Some(w) = app_main.get_webview_window("main") {
                        let _ = w.unminimize();
                        let _ = w.show();
                        let _ = w.set_always_on_top(true);
                        let _ = w.set_fullscreen(true);
                        #[cfg(target_os = "windows")]
                        if let Ok(hwnd) = w.hwnd() {
                            win32_focus::force_foreground(hwnd.0);
                        }
                        let _ = w.set_focus();
                    }
                });
            }
        }
    });
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyScheduleRecord {
    pub id: i64,
    pub title: String,
    pub recurrence: String,
    pub days_mask: i64,
    pub one_time_date: Option<String>,
    pub start_time: String,
    pub end_time: String,
    pub target_kind: String,
    pub target_id: Option<i64>,
    pub target_label: String,
    pub target_count: i64,
    pub unlock_mode: String,
    pub min_active_minutes: i64,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateScheduleInput {
    pub title: String,
    pub recurrence: String,
    pub days_mask: i64,
    pub one_time_date: Option<String>,
    pub start_time: String,
    pub end_time: String,
    pub target_kind: String,
    pub target_id: Option<i64>,
    pub target_count: i64,
    pub unlock_mode: String,
    pub min_active_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartAdhocSessionInput {
    pub title: String,
    pub target_kind: String,
    pub target_id: Option<i64>,
    pub target_count: i64,
    pub unlock_mode: String,
    pub duration_minutes: i64,
    pub min_active_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusGoalProgress {
    pub goal_met: bool,
    pub time_met: bool,
    pub can_unlock: bool,
    pub remaining_secs: i64,
    pub active_secs: i64,
    pub min_active_secs: i64,
    pub min_active_met: bool,
    pub current_units: i64,
    pub required_units: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveFocusSession {
    pub id: i64,
    pub schedule_id: Option<i64>,
    pub title: String,
    pub target_kind: String,
    pub target_id: Option<i64>,
    pub target_label: String,
    pub initial_asset_id: Option<i64>,
    pub target_count: i64,
    pub unlock_mode: String,
    pub planned_duration_secs: i64,
    pub min_active_secs: i64,
    pub started_at: String,
    pub ends_at: Option<String>,
    pub active_secs: i64,
    pub escape_attempts: i64,
    pub progress: FocusGoalProgress,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpcomingScheduleAlert {
    pub schedule_id: i64,
    pub title: String,
    pub start_time: String,
    pub end_time: String,
    pub starts_in_secs: i64,
    pub target_kind: String,
    pub target_id: Option<i64>,
    pub target_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusSessionHistoryRecord {
    pub id: i64,
    pub title: String,
    pub target_kind: String,
    pub target_label: String,
    pub unlock_mode: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub status: String,
    pub active_secs: i64,
    pub escape_attempts: i64,
    pub break_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FocusTickResponse {
    pub active_session: Option<ActiveFocusSession>,
    pub upcoming_alert: Option<UpcomingScheduleAlert>,
    pub auto_started: bool,
    pub auto_unlocked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleWindowState {
    Inactive,
    Upcoming(i64),
    InWindow(i64),
}

struct SessionRow {
    id: i64,
    schedule_id: Option<i64>,
    schedule_date: Option<String>,
    title: String,
    target_kind: String,
    target_id: Option<i64>,
    target_count: i64,
    unlock_mode: String,
    planned_duration_secs: i64,
    min_active_secs: i64,
    started_at: String,
    ends_at: Option<String>,
    active_secs: i64,
    escape_attempts: i64,
}

pub fn weekday_bit(wd: Weekday) -> i64 {
    match wd {
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 4,
        Weekday::Thu => 8,
        Weekday::Fri => 16,
        Weekday::Sat => 32,
        Weekday::Sun => 64,
    }
}

fn parse_hhmm(raw: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(raw.trim(), "%H:%M")
        .map_err(|_| format!("Invalid time '{raw}'. Use HH:MM (24-hour format)."))
}

fn time_secs(t: NaiveTime) -> i64 {
    t.num_seconds_from_midnight() as i64
}

pub fn check_schedule_window(
    recurrence: &str,
    days_mask: i64,
    one_time_date: Option<&str>,
    start_time: &str,
    end_time: &str,
    local_date: NaiveDate,
    local_time: NaiveTime,
) -> ScheduleWindowState {
    let day_matches = match recurrence {
        "weekly" => (days_mask & weekday_bit(local_date.weekday())) != 0,
        "once" => one_time_date
            .and_then(|d| NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").ok())
            .map(|d| d == local_date)
            .unwrap_or(false),
        _ => false,
    };
    if !day_matches {
        return ScheduleWindowState::Inactive;
    }
    let Ok(start) = parse_hhmm(start_time) else {
        return ScheduleWindowState::Inactive;
    };
    let Ok(end) = parse_hhmm(end_time) else {
        return ScheduleWindowState::Inactive;
    };
    let s = time_secs(start);
    let e = time_secs(end);
    let now = time_secs(local_time);
    if e <= s {
        return ScheduleWindowState::Inactive;
    }
    if now >= s && now < e {
        ScheduleWindowState::InWindow(e - now)
    } else if now < s && s - now <= 60 {
        ScheduleWindowState::Upcoming(s - now)
    } else {
        ScheduleWindowState::Inactive
    }
}

fn validate_target(
    conn: &Connection,
    target_kind: &str,
    target_id: Option<i64>,
    unlock_mode: &str,
) -> Result<(), String> {
    match target_kind {
        "asset" => {
            let id = target_id.ok_or_else(|| "Select a target module/document.".to_string())?;
            let exists: Option<i64> = conn
                .query_row("SELECT id FROM assets WHERE id = ?1", params![id], |r| r.get(0))
                .optional()
                .map_err(|e| format!("Failed to validate asset target: {e}"))?;
            if exists.is_none() {
                return Err("Selected module/document no longer exists.".to_string());
            }
        }
        "collection" => {
            let id = target_id.ok_or_else(|| "Select a target course/collection.".to_string())?;
            let count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM assets WHERE collection_id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .map_err(|e| format!("Failed to validate collection target: {e}"))?;
            if count == 0 {
                return Err("Selected collection has no offline modules yet.".to_string());
            }
        }
        "review" => {
            if unlock_mode != "time" {
                let count: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM learning_items WHERE verify_status = 'verified'",
                        [],
                        |r| r.get(0),
                    )
                    .map_err(|e| format!("Failed to validate review cards: {e}"))?;
                if count == 0 {
                    return Err("No verified flashcards available yet. Add or load starter cards first.".to_string());
                }
            }
        }
        "coding" => {
            if let Some(id) = target_id {
                let exists: Option<i64> = conn
                    .query_row(
                        "SELECT id FROM coding_tasks WHERE id = ?1",
                        params![id],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(|e| format!("Failed to validate coding lab target: {e}"))?;
                if exists.is_none() {
                    return Err("Selected coding lab no longer exists.".to_string());
                }
            } else {
                let count: i64 = conn
                    .query_row("SELECT COUNT(*) FROM coding_tasks", [], |r| r.get(0))
                    .map_err(|e| format!("Failed to validate coding labs: {e}"))?;
                if count == 0 {
                    return Err("No coding labs loaded yet. Load verified labs in Coding Sandbox first.".to_string());
                }
            }
        }
        "any_study" => {}
        _ => return Err(format!("Unsupported target kind '{target_kind}'.")),
    }
    Ok(())
}

fn normalize_unlock_and_min_active(
    target_kind: &str,
    unlock_mode: &str,
    target_count: i64,
    min_active_minutes: i64,
) -> Result<(String, i64, i64), String> {
    let mode = match unlock_mode.trim() {
        "time" | "goal" | "both" => unlock_mode.trim().to_string(),
        other => return Err(format!("Unsupported unlock mode '{other}'.")),
    };
    let count = target_count.clamp(1, 500);
    let min_mins = if mode == "time" {
        0
    } else if target_kind == "any_study" {
        min_active_minutes.clamp(1, 240)
    } else {
        if min_active_minutes < 1 {
            return Err("Minimum active minutes must be at least 1 minute for goal-based unlock.".to_string());
        }
        min_active_minutes.clamp(1, 240)
    };
    Ok((mode, count, min_mins))
}

fn resolve_target_label(conn: &Connection, target_kind: &str, target_id: Option<i64>) -> String {
    match target_kind {
        "asset" => target_id
            .and_then(|id| {
                conn.query_row("SELECT title FROM assets WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
                    .ok()
            })
            .unwrap_or_else(|| "Module".to_string()),
        "collection" => target_id
            .and_then(|id| {
                conn.query_row("SELECT title FROM collections WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
                    .ok()
            })
            .unwrap_or_else(|| "Collection".to_string()),
        "review" => "FSRS Review Queue".to_string(),
        "coding" => match target_id {
            Some(id) => conn
                .query_row("SELECT title FROM coding_tasks WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
                .unwrap_or_else(|_| "Coding Lab".to_string()),
            None => "Any Coding Lab".to_string(),
        },
        _ => "Focused Study".to_string(),
    }
}

fn resolve_initial_asset_id(conn: &Connection, target_kind: &str, target_id: Option<i64>) -> Option<i64> {
    match target_kind {
        "asset" => target_id,
        "collection" => {
            let cid = target_id?;
            let next_unread: Option<i64> = conn
                .query_row(
                    "SELECT a.id FROM assets a
                     LEFT JOIN asset_progress ap ON ap.asset_id = a.id
                     WHERE a.collection_id = ?1 AND ap.asset_id IS NULL
                     ORDER BY LOWER(a.rel_path) ASC
                     LIMIT 1",
                    params![cid],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten();
            if next_unread.is_some() {
                return next_unread;
            }
            conn.query_row(
                "SELECT id FROM assets WHERE collection_id = ?1 ORDER BY LOWER(rel_path) ASC LIMIT 1",
                params![cid],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
        }
        _ => None,
    }
}

fn schedule_was_handled_today(conn: &Connection, schedule_id: i64, local_date_str: &str) -> Result<bool, String> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT id FROM focus_sessions WHERE schedule_id = ?1 AND schedule_date = ?2 LIMIT 1",
            params![schedule_id, local_date_str],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| format!("Failed to check schedule execution log: {e}"))?;
    Ok(found.is_some())
}

fn load_active_session_row(conn: &Connection) -> Result<Option<SessionRow>, String> {
    conn.query_row(
        "SELECT id, schedule_id, schedule_date, title, target_kind, target_id, target_count,
                unlock_mode, planned_duration_secs, min_active_secs, started_at, ends_at,
                active_secs, escape_attempts
         FROM focus_sessions
         WHERE status = 'active'
         ORDER BY id DESC
         LIMIT 1",
        [],
        |row| {
            Ok(SessionRow {
                id: row.get(0)?,
                schedule_id: row.get(1)?,
                schedule_date: row.get(2)?,
                title: row.get(3)?,
                target_kind: row.get(4)?,
                target_id: row.get(5)?,
                target_count: row.get(6)?,
                unlock_mode: row.get(7)?,
                planned_duration_secs: row.get(8)?,
                min_active_secs: row.get(9)?,
                started_at: row.get(10)?,
                ends_at: row.get(11)?,
                active_secs: row.get(12)?,
                escape_attempts: row.get(13)?,
            })
        },
    )
    .optional()
    .map_err(|e| format!("Failed to load active focus session: {e}"))
}

fn parse_rfc3339(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn evaluate_progress(
    conn: &Connection,
    row: &SessionRow,
    now_utc: DateTime<Utc>,
) -> Result<FocusGoalProgress, String> {
    let remaining_secs = match row.ends_at.as_deref().and_then(parse_rfc3339) {
        Some(end_dt) => (end_dt - now_utc).num_seconds().max(0),
        None => (row.planned_duration_secs - row.active_secs).max(0),
    };
    let min_active_met = row.active_secs >= row.min_active_secs;

    let (current_units, required_units): (i64, i64) = match row.target_kind.as_str() {
        "asset" => {
            let done: bool = match row.target_id {
                Some(aid) => conn
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM asset_progress WHERE asset_id = ?1 AND completed_at >= ?2)",
                        params![aid, row.started_at],
                        |r| r.get::<_, i64>(0),
                    )
                    .map(|v| v > 0)
                    .unwrap_or(false),
                None => false,
            };
            (if done { 1 } else { 0 }, 1)
        }
        "collection" => {
            let (total, completed): (i64, i64) = match row.target_id {
                Some(cid) => {
                    let t: i64 = conn
                        .query_row(
                            "SELECT COUNT(*) FROM assets WHERE collection_id = ?1",
                            params![cid],
                            |r| r.get(0),
                        )
                        .unwrap_or(0);
                    let c: i64 = conn
                        .query_row(
                            "SELECT COUNT(*) FROM asset_progress ap
                             JOIN assets a ON a.id = ap.asset_id
                             WHERE a.collection_id = ?1 AND ap.completed_at >= ?2",
                            params![cid, row.started_at],
                            |r| r.get(0),
                        )
                        .unwrap_or(0);
                    (t, c)
                }
                None => (0, 0),
            };
            let req = row.target_count.clamp(1, total.max(1));
            (completed.min(req), req)
        }
        "review" => {
            let count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM review_logs WHERE reviewed_at >= ?1",
                    params![row.started_at],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            let req = row.target_count.max(1);
            (count.min(req), req)
        }
        "coding" => match row.target_id {
            Some(tid) => {
                let passed: bool = conn
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM coding_attempts WHERE task_id = ?1 AND passed = 1 AND attempted_at >= ?2)",
                        params![tid, row.started_at],
                        |r| r.get::<_, i64>(0),
                    )
                    .map(|v| v > 0)
                    .unwrap_or(false);
                (if passed { 1 } else { 0 }, 1)
            }
            None => {
                let count: i64 = conn
                    .query_row(
                        "SELECT COUNT(DISTINCT task_id) FROM coding_attempts WHERE passed = 1 AND attempted_at >= ?1",
                        params![row.started_at],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                let req = row.target_count.max(1);
                (count.min(req), req)
            }
        },
        _ => {
            let req = (row.min_active_secs / 60).max(1);
            let cur = (row.active_secs / 60).min(req);
            (cur, req)
        }
    };

    let goal_met = current_units >= required_units && min_active_met;
    let time_met = match row.ends_at {
        Some(_) => remaining_secs <= 0,
        None => row.active_secs >= row.planned_duration_secs,
    };
    let can_unlock = match row.unlock_mode.as_str() {
        "time" => time_met,
        "goal" => goal_met,
        _ => time_met && goal_met,
    };

    Ok(FocusGoalProgress {
        goal_met,
        time_met,
        can_unlock,
        remaining_secs,
        active_secs: row.active_secs,
        min_active_secs: row.min_active_secs,
        min_active_met,
        current_units,
        required_units,
    })
}

fn build_active_dto(
    conn: &Connection,
    row: &SessionRow,
    progress: FocusGoalProgress,
) -> ActiveFocusSession {
    ActiveFocusSession {
        id: row.id,
        schedule_id: row.schedule_id,
        title: row.title.clone(),
        target_kind: row.target_kind.clone(),
        target_id: row.target_id,
        target_label: resolve_target_label(conn, &row.target_kind, row.target_id),
        initial_asset_id: resolve_initial_asset_id(conn, &row.target_kind, row.target_id),
        target_count: row.target_count,
        unlock_mode: row.unlock_mode.clone(),
        planned_duration_secs: row.planned_duration_secs,
        min_active_secs: row.min_active_secs,
        started_at: row.started_at.clone(),
        ends_at: row.ends_at.clone(),
        active_secs: row.active_secs,
        escape_attempts: row.escape_attempts,
        progress,
    }
}

pub fn reconcile_stale_active_sessions(
    conn: &Connection,
    now_utc: DateTime<Utc>,
    today_local_date: NaiveDate,
) -> Result<(), String> {
    let today_str = today_local_date.format("%Y-%m-%d").to_string();
    let Some(row) = load_active_session_row(conn)? else {
        return Ok(());
    };
    let expired = match row.ends_at.as_deref().and_then(parse_rfc3339) {
        Some(end_dt) => end_dt <= now_utc,
        None => row
            .schedule_date
            .as_deref()
            .map(|d| d != today_str)
            .unwrap_or(false),
    };
    if expired {
        conn.execute(
            "UPDATE focus_sessions
             SET status = 'broken', ended_at = ?1, break_reason = ?2
             WHERE id = ?3",
            params![
                now_utc.to_rfc3339(),
                "App closed before session completed",
                row.id
            ],
        )
        .map_err(|e| format!("Failed to finalize expired focus session: {e}"))?;
    }
    Ok(())
}

pub fn list_schedules(conn: &Connection) -> Result<Vec<StudyScheduleRecord>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, recurrence, days_mask, one_time_date, start_time, end_time,
                    target_kind, target_id, target_count, unlock_mode, min_active_minutes,
                    enabled, created_at
             FROM study_schedules
             ORDER BY enabled DESC, start_time ASC, id ASC",
        )
        .map_err(|e| format!("Failed to query study schedules: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, Option<i64>>(8)?,
                row.get::<_, i64>(9)?,
                row.get::<_, String>(10)?,
                row.get::<_, i64>(11)?,
                row.get::<_, i64>(12)? != 0,
                row.get::<_, String>(13)?,
            ))
        })
        .map_err(|e| format!("Failed to map study schedules: {e}"))?;

    let mut out = Vec::new();
    for item in rows {
        let (
            id,
            title,
            recurrence,
            days_mask,
            one_time_date,
            start_time,
            end_time,
            target_kind,
            target_id,
            target_count,
            unlock_mode,
            min_active_minutes,
            enabled,
            created_at,
        ) = item.map_err(|e| format!("Failed to read schedule row: {e}"))?;
        let target_label = resolve_target_label(conn, &target_kind, target_id);
        out.push(StudyScheduleRecord {
            id,
            title,
            recurrence,
            days_mask,
            one_time_date,
            start_time,
            end_time,
            target_kind,
            target_id,
            target_label,
            target_count,
            unlock_mode,
            min_active_minutes,
            enabled,
            created_at,
        });
    }
    Ok(out)
}

pub fn create_schedule(
    conn: &Connection,
    input: CreateScheduleInput,
    now_utc: DateTime<Utc>,
) -> Result<i64, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Schedule title is required.".to_string());
    }
    let recurrence = match input.recurrence.trim() {
        "weekly" | "once" => input.recurrence.trim(),
        other => return Err(format!("Unsupported recurrence '{other}'.")),
    };
    let (days_mask, one_time_date) = if recurrence == "weekly" {
        if !(1..=127).contains(&input.days_mask) {
            return Err("Select at least one day of the week.".to_string());
        }
        (input.days_mask, None)
    } else {
        let raw_date = input
            .one_time_date
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Select a date for a one-time schedule.".to_string())?;
        NaiveDate::parse_from_str(raw_date, "%Y-%m-%d")
            .map_err(|_| format!("Invalid date '{raw_date}'. Use YYYY-MM-DD."))?;
        (0, Some(raw_date.to_string()))
    };
    let start_t = parse_hhmm(&input.start_time)?;
    let end_t = parse_hhmm(&input.end_time)?;
    if time_secs(end_t) <= time_secs(start_t) {
        return Err("End time must be after start time.".to_string());
    }
    let target_kind = input.target_kind.trim();
    let (unlock_mode, target_count, min_active_minutes) = normalize_unlock_and_min_active(
        target_kind,
        &input.unlock_mode,
        input.target_count,
        input.min_active_minutes,
    )?;
    validate_target(conn, target_kind, input.target_id, &unlock_mode)?;
    if unlock_mode == "both" {
        let window_mins = (time_secs(end_t) - time_secs(start_t)) / 60;
        if min_active_minutes > window_mins {
            return Err("Minimum active minutes cannot exceed the scheduled time window.".to_string());
        }
    }

    conn.execute(
        "INSERT INTO study_schedules (
            title, recurrence, days_mask, one_time_date, start_time, end_time,
            target_kind, target_id, target_count, unlock_mode, min_active_minutes,
            enabled, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1, ?12)",
        params![
            title,
            recurrence,
            days_mask,
            one_time_date,
            input.start_time.trim(),
            input.end_time.trim(),
            target_kind,
            input.target_id,
            target_count,
            unlock_mode,
            min_active_minutes,
            now_utc.to_rfc3339()
        ],
    )
    .map_err(|e| format!("Failed to create study schedule: {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn toggle_schedule(conn: &Connection, schedule_id: i64, enabled: bool) -> Result<(), String> {
    conn.execute(
        "UPDATE study_schedules SET enabled = ?1 WHERE id = ?2",
        params![if enabled { 1 } else { 0 }, schedule_id],
    )
    .map_err(|e| format!("Failed to update schedule: {e}"))?;
    Ok(())
}

pub fn delete_schedule(conn: &Connection, schedule_id: i64) -> Result<(), String> {
    let active_match: Option<i64> = conn
        .query_row(
            "SELECT id FROM focus_sessions WHERE schedule_id = ?1 AND status = 'active' LIMIT 1",
            params![schedule_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| format!("Failed to check active session: {e}"))?;
    if active_match.is_some() {
        return Err("Cannot delete a schedule while its focus session is active.".to_string());
    }
    conn.execute("DELETE FROM study_schedules WHERE id = ?1", params![schedule_id])
        .map_err(|e| format!("Failed to delete schedule: {e}"))?;
    Ok(())
}

pub fn list_history(conn: &Connection, limit: i64) -> Result<Vec<FocusSessionHistoryRecord>, String> {
    let cap = limit.clamp(1, 100);
    let mut stmt = conn
        .prepare(
            "SELECT id, title, target_kind, target_id, unlock_mode, started_at, ended_at,
                    status, active_secs, escape_attempts, break_reason
             FROM focus_sessions
             WHERE status != 'active'
             ORDER BY id DESC
             LIMIT ?1",
        )
        .map_err(|e| format!("Failed to query focus history: {e}"))?;
    let rows = stmt
        .query_map(params![cap], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, i64>(8)?,
                row.get::<_, i64>(9)?,
                row.get::<_, Option<String>>(10)?,
            ))
        })
        .map_err(|e| format!("Failed to map focus history: {e}"))?;

    let mut out = Vec::new();
    for item in rows {
        let (
            id,
            title,
            target_kind,
            target_id,
            unlock_mode,
            started_at,
            ended_at,
            status,
            active_secs,
            escape_attempts,
            break_reason,
        ) = item.map_err(|e| format!("Failed to read history row: {e}"))?;
        let target_label = resolve_target_label(conn, &target_kind, target_id);
        out.push(FocusSessionHistoryRecord {
            id,
            title,
            target_kind,
            target_label,
            unlock_mode,
            started_at,
            ended_at,
            status,
            active_secs,
            escape_attempts,
            break_reason,
        });
    }
    Ok(out)
}

pub fn get_active_session(
    conn: &Connection,
    now_utc: DateTime<Utc>,
) -> Result<Option<ActiveFocusSession>, String> {
    let Some(row) = load_active_session_row(conn)? else {
        return Ok(None);
    };
    let progress = evaluate_progress(conn, &row, now_utc)?;
    Ok(Some(build_active_dto(conn, &row, progress)))
}

pub fn start_session_from_schedule(
    conn: &Connection,
    schedule_id: i64,
    now_utc: DateTime<Utc>,
    local_date: NaiveDate,
    local_time: NaiveTime,
) -> Result<ActiveFocusSession, String> {
    if load_active_session_row(conn)?.is_some() {
        return Err("A focus session is already active.".to_string());
    }
    let sched = list_schedules(conn)?
        .into_iter()
        .find(|s| s.id == schedule_id)
        .ok_or_else(|| "Schedule not found.".to_string())?;
    validate_target(conn, &sched.target_kind, sched.target_id, &sched.unlock_mode)?;

    let window = check_schedule_window(
        &sched.recurrence,
        sched.days_mask,
        sched.one_time_date.as_deref(),
        &sched.start_time,
        &sched.end_time,
        local_date,
        local_time,
    );
    let planned_secs = match window {
        ScheduleWindowState::InWindow(rem) => rem.max(60),
        _ => {
            let s = time_secs(parse_hhmm(&sched.start_time)?);
            let e = time_secs(parse_hhmm(&sched.end_time)?);
            (e - s).max(60)
        }
    };
    let ends_at = if sched.unlock_mode == "goal" {
        None
    } else {
        Some((now_utc + Duration::seconds(planned_secs)).to_rfc3339())
    };
    let min_active_secs = if sched.unlock_mode == "time" {
        0
    } else if sched.unlock_mode == "goal" {
        sched.min_active_minutes.max(1) * 60
    } else {
        (sched.min_active_minutes.max(1) * 60).min(planned_secs)
    };
    let date_str = local_date.format("%Y-%m-%d").to_string();

    conn.execute(
        "INSERT INTO focus_sessions (
            schedule_id, schedule_date, title, target_kind, target_id, target_count,
            unlock_mode, planned_duration_secs, min_active_secs, started_at, ends_at,
            status, active_secs, escape_attempts
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'active', 0, 0)",
        params![
            sched.id,
            date_str,
            sched.title,
            sched.target_kind,
            sched.target_id,
            sched.target_count,
            sched.unlock_mode,
            planned_secs,
            min_active_secs,
            now_utc.to_rfc3339(),
            ends_at
        ],
    )
    .map_err(|e| format!("Failed to start scheduled focus session: {e}"))?;

    get_active_session(conn, now_utc)?
        .ok_or_else(|| "Started focus session could not be reloaded.".to_string())
}

pub fn start_adhoc_session(
    conn: &Connection,
    input: StartAdhocSessionInput,
    now_utc: DateTime<Utc>,
    local_date: NaiveDate,
) -> Result<ActiveFocusSession, String> {
    if load_active_session_row(conn)?.is_some() {
        return Err("A focus session is already active.".to_string());
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Session title is required.".to_string());
    }
    let target_kind = input.target_kind.trim();
    let (unlock_mode, target_count, min_active_minutes) = normalize_unlock_and_min_active(
        target_kind,
        &input.unlock_mode,
        input.target_count,
        input.min_active_minutes,
    )?;
    validate_target(conn, target_kind, input.target_id, &unlock_mode)?;
    let duration_mins = input.duration_minutes.clamp(1, 360);
    if unlock_mode == "both" && min_active_minutes > duration_mins {
        return Err("Minimum active minutes cannot exceed session duration.".to_string());
    }
    let planned_secs = duration_mins * 60;
    let ends_at = if unlock_mode == "goal" {
        None
    } else {
        Some((now_utc + Duration::seconds(planned_secs)).to_rfc3339())
    };
    let min_active_secs = if unlock_mode == "time" {
        0
    } else {
        min_active_minutes * 60
    };
    let date_str = local_date.format("%Y-%m-%d").to_string();

    conn.execute(
        "INSERT INTO focus_sessions (
            schedule_id, schedule_date, title, target_kind, target_id, target_count,
            unlock_mode, planned_duration_secs, min_active_secs, started_at, ends_at,
            status, active_secs, escape_attempts
         ) VALUES (NULL, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'active', 0, 0)",
        params![
            date_str,
            title,
            target_kind,
            input.target_id,
            target_count,
            unlock_mode,
            planned_secs,
            min_active_secs,
            now_utc.to_rfc3339(),
            ends_at
        ],
    )
    .map_err(|e| format!("Failed to start focus session: {e}"))?;

    get_active_session(conn, now_utc)?
        .ok_or_else(|| "Started focus session could not be reloaded.".to_string())
}

pub fn tick_scheduler(
    conn: &Connection,
    now_utc: DateTime<Utc>,
    local_date: NaiveDate,
    local_time: NaiveTime,
    window_focused: bool,
    delta_secs: i64,
    guard_escape_attempts: i64,
) -> Result<FocusTickResponse, String> {
    if let Some(mut row) = load_active_session_row(conn)? {
        let clamped_delta = if window_focused {
            delta_secs.clamp(0, 5)
        } else {
            0
        };
        let next_active = row.active_secs + clamped_delta;
        let next_escapes = row.escape_attempts.max(guard_escape_attempts);
        if next_active != row.active_secs || next_escapes != row.escape_attempts {
            conn.execute(
                "UPDATE focus_sessions SET active_secs = ?1, escape_attempts = ?2 WHERE id = ?3",
                params![next_active, next_escapes, row.id],
            )
            .map_err(|e| format!("Failed to update active focus session: {e}"))?;
            row.active_secs = next_active;
            row.escape_attempts = next_escapes;
        }
        let progress = evaluate_progress(conn, &row, now_utc)?;
        if progress.can_unlock {
            conn.execute(
                "UPDATE focus_sessions SET status = 'completed', ended_at = ?1 WHERE id = ?2",
                params![now_utc.to_rfc3339(), row.id],
            )
            .map_err(|e| format!("Failed to complete focus session: {e}"))?;
            return Ok(FocusTickResponse {
                active_session: None,
                upcoming_alert: None,
                auto_started: false,
                auto_unlocked: true,
            });
        }
        return Ok(FocusTickResponse {
            active_session: Some(build_active_dto(conn, &row, progress)),
            upcoming_alert: None,
            auto_started: false,
            auto_unlocked: false,
        });
    }

    let today_str = local_date.format("%Y-%m-%d").to_string();
    let schedules = list_schedules(conn)?;
    let mut upcoming: Option<UpcomingScheduleAlert> = None;

    for sched in schedules {
        if !sched.enabled {
            continue;
        }
        if schedule_was_handled_today(conn, sched.id, &today_str)? {
            continue;
        }
        match check_schedule_window(
            &sched.recurrence,
            sched.days_mask,
            sched.one_time_date.as_deref(),
            &sched.start_time,
            &sched.end_time,
            local_date,
            local_time,
        ) {
            ScheduleWindowState::InWindow(_) => {
                if let Ok(active) =
                    start_session_from_schedule(conn, sched.id, now_utc, local_date, local_time)
                {
                    return Ok(FocusTickResponse {
                        active_session: Some(active),
                        upcoming_alert: None,
                        auto_started: true,
                        auto_unlocked: false,
                    });
                }
            }
            ScheduleWindowState::Upcoming(secs) => {
                let replace = upcoming
                    .as_ref()
                    .map(|u| secs < u.starts_in_secs)
                    .unwrap_or(true);
                if replace {
                    upcoming = Some(UpcomingScheduleAlert {
                        schedule_id: sched.id,
                        title: sched.title,
                        start_time: sched.start_time,
                        end_time: sched.end_time,
                        starts_in_secs: secs,
                        target_kind: sched.target_kind,
                        target_id: sched.target_id,
                        target_label: sched.target_label,
                    });
                }
            }
            ScheduleWindowState::Inactive => {}
        }
    }

    Ok(FocusTickResponse {
        active_session: None,
        upcoming_alert: upcoming,
        auto_started: false,
        auto_unlocked: false,
    })
}

pub fn emergency_unlock(
    conn: &Connection,
    reason: &str,
    now_utc: DateTime<Utc>,
) -> Result<FocusSessionHistoryRecord, String> {
    let trimmed = reason.trim();
    if trimmed.chars().count() < 15 {
        return Err("Emergency reason must be at least 15 characters.".to_string());
    }
    let row = load_active_session_row(conn)?
        .ok_or_else(|| "No active focus session to unlock.".to_string())?;
    let ended = now_utc.to_rfc3339();
    conn.execute(
        "UPDATE focus_sessions
         SET status = 'broken', ended_at = ?1, break_reason = ?2
         WHERE id = ?3",
        params![ended, trimmed, row.id],
    )
    .map_err(|e| format!("Failed to record emergency unlock: {e}"))?;

    let target_label = resolve_target_label(conn, &row.target_kind, row.target_id);
    Ok(FocusSessionHistoryRecord {
        id: row.id,
        title: row.title,
        target_kind: row.target_kind,
        target_label,
        unlock_mode: row.unlock_mode,
        started_at: row.started_at,
        ended_at: Some(ended),
        status: "broken".to_string(),
        active_secs: row.active_secs,
        escape_attempts: row.escape_attempts,
        break_reason: Some(trimmed.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn setup_db() -> (Connection, i64, i64, i64) {
        let conn = db::open_in_memory().unwrap();
        let src_id: i64 = conn
            .query_row("SELECT id FROM sources LIMIT 1", [], |r| r.get(0))
            .unwrap();
        let col_id = db::create_collection(
            &conn,
            db::CreateCollectionInput {
                source_id: src_id,
                title: "Test Book".into(),
                external_id: None,
                version_label: None,
                local_root_path: None,
            },
        )
        .unwrap();
        let asset_id = db::create_asset(
            &conn,
            db::CreateAssetInput {
                collection_id: col_id,
                title: "Chapter 1".into(),
                asset_type: "markdown".into(),
                rel_path: "starter/ch1.md".into(),
                checksum_sha256: None,
                meta_json: None,
                index_body: Some("Sample content".into()),
                index_locator: None,
            },
        )
        .unwrap();
        (conn, src_id, col_id, asset_id)
    }

    #[test]
    fn weekly_and_once_schedule_window_matching_and_prelock_warning() {
        let mon = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap(); // Monday
        let tue = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap(); // Tuesday
        let mask_mon = weekday_bit(Weekday::Mon);

        assert_eq!(
            check_schedule_window(
                "weekly",
                mask_mon,
                None,
                "07:00",
                "08:00",
                mon,
                NaiveTime::from_hms_opt(6, 59, 15).unwrap()
            ),
            ScheduleWindowState::Upcoming(45)
        );
        assert_eq!(
            check_schedule_window(
                "weekly",
                mask_mon,
                None,
                "07:00",
                "08:00",
                mon,
                NaiveTime::from_hms_opt(7, 10, 0).unwrap()
            ),
            ScheduleWindowState::InWindow(3000)
        );
        assert_eq!(
            check_schedule_window(
                "weekly",
                mask_mon,
                None,
                "07:00",
                "08:00",
                tue,
                NaiveTime::from_hms_opt(7, 10, 0).unwrap()
            ),
            ScheduleWindowState::Inactive
        );
        assert_eq!(
            check_schedule_window(
                "once",
                0,
                Some("2026-12-29"),
                "09:00",
                "09:30",
                tue,
                NaiveTime::from_hms_opt(9, 0, 0).unwrap()
            ),
            ScheduleWindowState::InWindow(1800)
        );
    }

    #[test]
    fn anti_cheat_goal_requires_both_module_completion_and_min_active_time() {
        let (conn, _, _, asset_id) = setup_db();
        let now = Utc::now();
        let date = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        let time = NaiveTime::from_hms_opt(7, 0, 0).unwrap();

        let active = start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Read Ch1".into(),
                target_kind: "asset".into(),
                target_id: Some(asset_id),
                target_count: 1,
                unlock_mode: "goal".into(),
                duration_minutes: 30,
                min_active_minutes: 2,
            },
            now,
            date,
        )
        .unwrap();
        assert!(!active.progress.can_unlock);

        // User marks complete immediately after 5 seconds -> must NOT unlock.
        db::set_asset_completed(&conn, asset_id, true, now + Duration::seconds(5)).unwrap();
        let tick1 = tick_scheduler(&conn, now + Duration::seconds(5), date, time, true, 5, 0).unwrap();
        assert!(!tick1.auto_unlocked);
        let sess1 = tick1.active_session.unwrap();
        assert_eq!(sess1.progress.current_units, 1);
        assert!(!sess1.progress.min_active_met);

        // Simulate reaching 120 active seconds.
        conn.execute("UPDATE focus_sessions SET active_secs = 117 WHERE id = ?1", params![active.id])
            .unwrap();
        let tick2 = tick_scheduler(&conn, now + Duration::seconds(120), date, time, true, 3, 0).unwrap();
        assert!(tick2.auto_unlocked);
        assert!(tick2.active_session.is_none());
    }

    #[test]
    fn review_and_coding_targets_auto_unlock_when_criteria_met() {
        let (conn, _, _, asset_id) = setup_db();
        let now = Utc::now();
        let date = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        let time = NaiveTime::from_hms_opt(8, 0, 0).unwrap();

        let item_id = db::create_learning_item(
            &conn,
            db::CreateItemInput {
                asset_id,
                item_type: "flashcard".into(),
                prompt: "Q?".into(),
                answer: "A".into(),
                locator_json: "{}".into(),
                verbatim_quote: "Sample content".into(),
                origin: Some("human".into()),
                verify_status: Some("verified".into()),
            },
            now - Duration::minutes(10),
        )
        .unwrap();

        let sess = start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Morning Review".into(),
                target_kind: "review".into(),
                target_id: None,
                target_count: 1,
                unlock_mode: "goal".into(),
                duration_minutes: 20,
                min_active_minutes: 1,
            },
            now,
            date,
        )
        .unwrap();
        db::submit_review(&conn, item_id, 3, Some(1500), now + Duration::seconds(10), 0.9, 5).unwrap();
        conn.execute("UPDATE focus_sessions SET active_secs = 58 WHERE id = ?1", params![sess.id])
            .unwrap();
        let t = tick_scheduler(&conn, now + Duration::seconds(60), date, time, true, 2, 0).unwrap();
        assert!(t.auto_unlocked);

        // Coding target
        crate::adapters::coding_curriculum::seed_verified_coding_labs(&conn).unwrap();
        let task_id: i64 = conn
            .query_row("SELECT id FROM coding_tasks LIMIT 1", [], |r| r.get(0))
            .unwrap();
        let csess = start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Solve Lab".into(),
                target_kind: "coding".into(),
                target_id: Some(task_id),
                target_count: 1,
                unlock_mode: "goal".into(),
                duration_minutes: 20,
                min_active_minutes: 1,
            },
            now + Duration::minutes(5),
            date,
        )
        .unwrap();
        conn.execute(
            "INSERT INTO coding_attempts (task_id, passed, duration_ms, exit_code, timed_out, submitted_code, attempted_at)
             VALUES (?1, 1, 50, 0, 0, 'pass', ?2)",
            params![task_id, (now + Duration::minutes(6)).to_rfc3339()],
        )
        .unwrap();
        conn.execute("UPDATE focus_sessions SET active_secs = 59 WHERE id = ?1", params![csess.id])
            .unwrap();
        let ct = tick_scheduler(&conn, now + Duration::minutes(6), date, time, true, 1, 0).unwrap();
        assert!(ct.auto_unlocked);
    }

    #[test]
    fn both_mode_requires_time_and_goal_before_unlock() {
        let (conn, _, _, asset_id) = setup_db();
        let now = Utc::now();
        let date = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        let time = NaiveTime::from_hms_opt(7, 0, 0).unwrap();

        let sched_id = create_schedule(
            &conn,
            CreateScheduleInput {
                title: "Morning Block".into(),
                recurrence: "once".into(),
                days_mask: 0,
                one_time_date: Some("2026-12-29".into()),
                start_time: "07:00".into(),
                end_time: "07:05".into(),
                target_kind: "asset".into(),
                target_id: Some(asset_id),
                target_count: 1,
                unlock_mode: "both".into(),
                min_active_minutes: 2,
            },
            now,
        )
        .unwrap();

        let auto = tick_scheduler(&conn, now, date, time, true, 0, 0).unwrap();
        assert!(auto.auto_started);
        let sess_id = auto.active_session.unwrap().id;
        assert_eq!(
            conn.query_row("SELECT schedule_id FROM focus_sessions WHERE id = ?1", params![sess_id], |r| r.get::<_, i64>(0))
                .unwrap(),
            sched_id
        );

        // Goal completed early, time not ended yet -> stays locked.
        db::set_asset_completed(&conn, asset_id, true, now + Duration::seconds(130)).unwrap();
        conn.execute("UPDATE focus_sessions SET active_secs = 130 WHERE id = ?1", params![sess_id])
            .unwrap();
        let mid = tick_scheduler(&conn, now + Duration::seconds(130), date, time, true, 0, 0).unwrap();
        assert!(!mid.auto_unlocked);

        // Time reached + goal met -> unlocks!
        let end = tick_scheduler(&conn, now + Duration::seconds(301), date, time, true, 0, 0).unwrap();
        assert!(end.auto_unlocked);
    }

    #[test]
    fn emergency_unlock_rejects_short_reason_and_logs_broken_session() {
        let (conn, _, _, asset_id) = setup_db();
        let now = Utc::now();
        let date = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();

        start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Deep Work".into(),
                target_kind: "asset".into(),
                target_id: Some(asset_id),
                target_count: 1,
                unlock_mode: "both".into(),
                duration_minutes: 30,
                min_active_minutes: 5,
            },
            now,
            date,
        )
        .unwrap();

        assert!(emergency_unlock(&conn, "too short", now).is_err());
        let hist = emergency_unlock(&conn, "Urgent production outage call from manager", now + Duration::seconds(30)).unwrap();
        assert_eq!(hist.status, "broken");
        assert!(hist.break_reason.unwrap().contains("outage"));
        assert!(get_active_session(&conn, now + Duration::seconds(35)).unwrap().is_none());
    }

    #[test]
    fn validation_blocks_impossible_empty_targets_and_excess_min_active() {
        let (conn, _, _, asset_id) = setup_db();
        let now = Utc::now();
        let date = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();

        let r_err = start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Empty Review".into(),
                target_kind: "review".into(),
                target_id: None,
                target_count: 5,
                unlock_mode: "goal".into(),
                duration_minutes: 20,
                min_active_minutes: 5,
            },
            now,
            date,
        );
        assert!(r_err.is_err());

        let c_err = start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Empty Labs".into(),
                target_kind: "coding".into(),
                target_id: None,
                target_count: 1,
                unlock_mode: "both".into(),
                duration_minutes: 20,
                min_active_minutes: 5,
            },
            now,
            date,
        );
        assert!(c_err.is_err());

        let d_err = start_adhoc_session(
            &conn,
            StartAdhocSessionInput {
                title: "Too Short".into(),
                target_kind: "asset".into(),
                target_id: Some(asset_id),
                target_count: 1,
                unlock_mode: "both".into(),
                duration_minutes: 5,
                min_active_minutes: 10,
            },
            now,
            date,
        );
        assert!(d_err.is_err());

        let s_err = create_schedule(
            &conn,
            CreateScheduleInput {
                title: "Bad Window".into(),
                recurrence: "once".into(),
                days_mask: 0,
                one_time_date: Some("2026-12-29".into()),
                start_time: "07:00".into(),
                end_time: "07:05".into(),
                target_kind: "asset".into(),
                target_id: Some(asset_id),
                target_count: 1,
                unlock_mode: "both".into(),
                min_active_minutes: 10,
            },
            now,
        );
        assert!(s_err.is_err());
    }
}
