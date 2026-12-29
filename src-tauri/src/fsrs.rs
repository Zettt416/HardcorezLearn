use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Default FSRS-5 19-parameter weights (open-spaced-repetition standard defaults).
pub const W: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192,
    1.01925, 1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

const FACTOR: f64 = 19.0 / 81.0;
const DECAY: f64 = -0.5;
const SECONDS_PER_DAY: f64 = 86_400.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsrsCardState {
    pub due_at: DateTime<Utc>,
    pub last_reviewed_at: Option<DateTime<Utc>>,
    pub stability: f64,
    pub difficulty: f64,
    pub reps: i64,
    pub lapses: i64,
    /// 0 = New, 1 = Learning, 2 = Review, 3 = Relearning
    pub state: i64,
    pub is_leech: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleOutcome {
    pub next_state: FsrsCardState,
    pub interval_seconds: i64,
    pub interval_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntervalPreview {
    pub rating: i64,
    pub interval_seconds: i64,
    pub label: String,
}

pub fn init_stability(rating: i64) -> f64 {
    W[(rating.clamp(1, 4) - 1) as usize]
}

pub fn init_difficulty(rating: i64) -> f64 {
    (W[4] - (W[5] * (rating.clamp(1, 4) as f64 - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
}

pub fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    let elapsed = elapsed_days.max(0.0);
    let s = stability.max(0.01);
    (1.0 + FACTOR * elapsed / s).powf(DECAY)
}

pub fn next_interval_days(stability: f64, desired_retention: f64) -> f64 {
    let s = stability.max(0.01);
    let r = desired_retention.clamp(0.75, 0.98);
    (s / FACTOR) * (r.powf(1.0 / DECAY) - 1.0)
}

fn next_difficulty(current_d: f64, rating: i64) -> f64 {
    let delta_d = -W[6] * (rating as f64 - 3.0);
    let d_next = current_d + delta_d * (10.0 - current_d) / 9.0;
    (W[7] * init_difficulty(4) + (1.0 - W[7]) * d_next).clamp(1.0, 10.0)
}

fn recall_stability(d: f64, s: f64, r: f64, rating: i64) -> f64 {
    let hard_penalty = if rating == 2 { W[15] } else { 1.0 };
    let easy_bonus = if rating == 4 { W[16] } else { 1.0 };
    let factor = W[8].exp()
        * (11.0 - d)
        * s.powf(-W[9])
        * ((W[10] * (1.0 - r)).exp() - 1.0)
        * hard_penalty
        * easy_bonus;
    (s * (1.0 + factor)).max(0.01)
}

fn forget_stability(d: f64, s: f64, r: f64) -> f64 {
    let next_s = W[11]
        * d.powf(-W[12])
        * ((s + 1.0).powf(W[13]) - 1.0)
        * (W[14] * (1.0 - r)).exp();
    next_s.clamp(0.01, s.max(0.01))
}

fn same_day_stability(s: f64, rating: i64) -> f64 {
    (s * (W[17] * (rating as f64 - 3.0 + W[18])).exp()).max(0.01)
}

fn days_to_i64(days: f64) -> i64 {
    days.round().max(1.0) as i64
}

pub fn format_interval(seconds: i64) -> String {
    let secs = seconds.max(60);
    if secs < 3_600 {
        format!("{}m", (secs as f64 / 60.0).round() as i64)
    } else if secs < 86_400 {
        format!("{}h", (secs as f64 / 3_600.0).round() as i64)
    } else {
        let days = (secs as f64 / 86_400.0).round() as i64;
        if days < 30 {
            format!("{days}d")
        } else if days < 365 {
            let months = (days as f64 / 30.4375 * 10.0).round() / 10.0;
            if (months.fract()).abs() < 0.05 {
                format!("{}mo", months.round() as i64)
            } else {
                format!("{months:.1}mo")
            }
        } else {
            let years = (days as f64 / 365.25 * 10.0).round() / 10.0;
            if (years.fract()).abs() < 0.05 {
                format!("{}y", years.round() as i64)
            } else {
                format!("{years:.1}y")
            }
        }
    }
}

pub fn schedule(
    card: &FsrsCardState,
    rating: i64,
    now: DateTime<Utc>,
    desired_retention: f64,
    leech_threshold: i64,
) -> Result<ScheduleOutcome, String> {
    if !(1..=4).contains(&rating) {
        return Err(format!("Rating must be between 1 and 4 (got {rating})."));
    }

    let mut next_reps = card.reps + 1;
    let mut next_lapses = card.lapses;
    let mut next_leech = card.is_leech;
    let next_s: f64;
    let next_d: f64;
    let next_state_code: i64;
    let interval_seconds: i64;

    if card.state == 0 {
        next_s = init_stability(rating);
        next_d = init_difficulty(rating);
        match rating {
            1 => {
                next_state_code = 1;
                interval_seconds = 600; // 10 minutes
            }
            2 => {
                next_state_code = 1;
                interval_seconds = 43_200; // 12 hours
            }
            3 => {
                next_state_code = 2;
                let days = days_to_i64(next_interval_days(next_s, desired_retention));
                interval_seconds = days * 86_400;
            }
            _ => {
                next_state_code = 2;
                let good_days =
                    days_to_i64(next_interval_days(init_stability(3), desired_retention));
                let easy_days =
                    days_to_i64(next_interval_days(next_s, desired_retention)).max(good_days + 1);
                interval_seconds = easy_days * 86_400;
            }
        }
    } else {
        let elapsed_days = card
            .last_reviewed_at
            .map(|prev| ((now - prev).num_seconds() as f64 / SECONDS_PER_DAY).max(0.0))
            .unwrap_or(0.0);
        let s = card.stability.max(0.01);
        let d = card.difficulty.clamp(1.0, 10.0);
        let r = retrievability(elapsed_days, s);
        next_d = next_difficulty(d, rating);

        if elapsed_days < 1.0 {
            next_s = same_day_stability(s, rating);
            match rating {
                1 => {
                    next_lapses += 1;
                    next_leech = next_leech || next_lapses >= leech_threshold;
                    next_state_code = 3;
                    interval_seconds = 600;
                }
                2 => {
                    if card.state == 2 {
                        next_state_code = 2;
                        let days = days_to_i64(next_interval_days(next_s, desired_retention));
                        interval_seconds = days * 86_400;
                    } else {
                        next_state_code = 1;
                        interval_seconds = 43_200;
                    }
                }
                3 => {
                    next_state_code = 2;
                    let days = days_to_i64(next_interval_days(next_s, desired_retention));
                    interval_seconds = days * 86_400;
                }
                _ => {
                    next_state_code = 2;
                    let good_s = same_day_stability(s, 3);
                    let good_days = days_to_i64(next_interval_days(good_s, desired_retention));
                    let easy_days = days_to_i64(next_interval_days(next_s, desired_retention))
                        .max(good_days + 1);
                    interval_seconds = easy_days * 86_400;
                }
            }
        } else if rating == 1 {
            next_s = forget_stability(next_d, s, r);
            next_lapses += 1;
            next_leech = next_leech || next_lapses >= leech_threshold;
            next_state_code = 3;
            interval_seconds = 600;
        } else {
            next_s = recall_stability(next_d, s, r, rating);
            next_state_code = 2;

            let good_d = next_difficulty(d, 3);
            let good_s = recall_stability(good_d, s, r, 3);
            let good_days = days_to_i64(next_interval_days(good_s, desired_retention));

            let raw_days = days_to_i64(next_interval_days(next_s, desired_retention));
            let days = match rating {
                2 => raw_days.min(good_days),
                3 => raw_days,
                _ => raw_days.max(good_days + 1),
            };
            interval_seconds = days * 86_400;
        }
    }

    if next_reps < 0 {
        next_reps = 0;
    }

    Ok(ScheduleOutcome {
        next_state: FsrsCardState {
            due_at: now + Duration::seconds(interval_seconds),
            last_reviewed_at: Some(now),
            stability: next_s,
            difficulty: next_d,
            reps: next_reps,
            lapses: next_lapses,
            state: next_state_code,
            is_leech: next_leech,
        },
        interval_seconds,
        interval_label: format_interval(interval_seconds),
    })
}

pub fn preview_intervals(
    card: &FsrsCardState,
    now: DateTime<Utc>,
    desired_retention: f64,
    leech_threshold: i64,
) -> Vec<IntervalPreview> {
    (1..=4)
        .filter_map(|rating| {
            schedule(card, rating, now, desired_retention, leech_threshold)
                .ok()
                .map(|o| IntervalPreview {
                    rating,
                    interval_seconds: o.interval_seconds,
                    label: o.interval_label,
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_card(now: DateTime<Utc>) -> FsrsCardState {
        FsrsCardState {
            due_at: now,
            last_reviewed_at: None,
            stability: 0.0,
            difficulty: 0.0,
            reps: 0,
            lapses: 0,
            state: 0,
            is_leech: false,
        }
    }

    #[test]
    fn new_card_intervals_are_strictly_ordered() {
        let now = Utc::now();
        let card = new_card(now);
        let previews = preview_intervals(&card, now, 0.9, 5);
        assert_eq!(previews.len(), 4);
        assert!(previews[0].interval_seconds < previews[1].interval_seconds);
        assert!(previews[1].interval_seconds < previews[2].interval_seconds);
        assert!(previews[2].interval_seconds < previews[3].interval_seconds);
    }

    #[test]
    fn review_rating_good_grows_stability() {
        let t0 = Utc::now();
        let first = schedule(&new_card(t0), 3, t0, 0.9, 5).unwrap();
        let t1 = first.next_state.due_at;
        let second = schedule(&first.next_state, 3, t1, 0.9, 5).unwrap();
        assert!(second.next_state.stability > first.next_state.stability);
        assert!(second.interval_seconds > first.interval_seconds);
    }

    #[test]
    fn retrievability_decays_over_time() {
        let r0 = retrievability(0.0, 10.0);
        let r10 = retrievability(10.0, 10.0);
        let r30 = retrievability(30.0, 10.0);
        assert!((r0 - 1.0).abs() < 1e-9);
        assert!((r10 - 0.9).abs() < 1e-6);
        assert!(r30 < r10);
    }

    #[test]
    fn repeated_lapses_trigger_leech_flag() {
        let mut t = Utc::now();
        let mut card = schedule(&new_card(t), 3, t, 0.9, 5).unwrap().next_state;
        for i in 1..=5 {
            t += Duration::days(2);
            let outcome = schedule(&card, 1, t, 0.9, 5).unwrap();
            card = outcome.next_state;
            assert_eq!(card.lapses, i);
            assert_eq!(card.is_leech, i >= 5);
        }
        assert_eq!(card.state, 3);
    }
}
