//! Example Bloomee listen-tracker plugin: "Local Stats".
//!
//! Stores every counted listen (streamed *and* offline) in the plugin's
//! persistent storage, bucketed by month, and computes top tracks / artists /
//! albums, totals and the current streak on demand. It makes no network
//! calls, so it works fully offline: offline listens are just events whose
//! `source` is `offline`.
//!
//! Storage layout (all values are JSON strings):
//!   "months"        -> ["2026-11", "2026-12", ...]   index of buckets
//!   "m:2026-12"     -> [Rec, Rec, ...]               one bucket per month

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

wit_bindgen::generate!({
    path: "../../docs/plugins/listen-tracker",
    world: "listen-tracker",
});

use component::listen_tracker::utils::{current_unix_timestamp, storage_get, storage_set};
use exports::component::listen_tracker::tracker_api::Guest;
use exports::component::listen_tracker::types::{
    ListenEvent, ListenSource, ListenStats, StatsItem, StatsRange, SubmitOutcome,
};

const DAY: u64 = 86_400;
const TOP_N: usize = 100;

/// Compact stored form of one listen.
#[derive(Serialize, Deserialize, Clone)]
struct Rec {
    id: String,
    t: u64,
    ms: u64,
    title: String,
    artists: Vec<String>,
    album: Option<String>,
    offline: bool,
}

struct Component;

impl Guest for Component {
    fn submit_listens(events: Vec<ListenEvent>) -> Result<SubmitOutcome, String> {
        // Group by month so each bucket is read and written once per batch.
        let mut by_month: HashMap<String, Vec<Rec>> = HashMap::new();
        for e in events {
            let key = month_key(e.started_at);
            by_month.entry(key).or_default().push(Rec {
                id: e.event_id,
                t: e.started_at,
                ms: e.listened_ms,
                title: e.title,
                artists: e.artists,
                album: if e.album.is_empty() { None } else { Some(e.album) },
                offline: matches!(e.source, ListenSource::Offline),
            });
        }

        let mut index: BTreeSet<String> = read_json::<Vec<String>>("months")
            .unwrap_or_default()
            .into_iter()
            .collect();

        for (month, incoming) in by_month {
            let mut bucket: Vec<Rec> = read_json(&bucket_key(&month)).unwrap_or_default();
            // At-least-once delivery: skip events we already stored.
            let mut seen: HashSet<String> = bucket.iter().map(|r| r.id.clone()).collect();
            for r in incoming {
                // insert() returns false if the id was already stored or seen in this batch
                if seen.insert(r.id.clone()) {
                    bucket.push(r);
                }
            }
            if !write_json(&bucket_key(&month), &bucket) {
                return Ok(SubmitOutcome::Retry);
            }
            index.insert(month);
        }

        let index: Vec<String> = index.into_iter().collect();
        if !write_json("months", &index) {
            return Ok(SubmitOutcome::Retry);
        }
        Ok(SubmitOutcome::Accepted)
    }

    fn get_stats(range: StatsRange) -> Result<ListenStats, String> {
        let now = current_unix_timestamp();
        let cutoff = match range {
            StatsRange::Week => now.saturating_sub(7 * DAY),
            StatsRange::Month => now.saturating_sub(30 * DAY),
            StatsRange::SixMonths => now.saturating_sub(182 * DAY),
            StatsRange::Year => now.saturating_sub(365 * DAY),
            StatsRange::AllTime => 0,
        };

        let months: Vec<String> = read_json("months").unwrap_or_default();
        let first = month_key(cutoff);
        // Month keys sort lexicographically, so this skips only older buckets.
        let mut recs: Vec<Rec> = Vec::new();
        for m in months.iter().filter(|m| m.as_str() >= first.as_str()) {
            recs.extend(read_json::<Vec<Rec>>(&bucket_key(m)).unwrap_or_default());
        }
        let in_range: Vec<&Rec> = recs.iter().filter(|r| r.t >= cutoff).collect();

        let total_ms: u64 = in_range.iter().map(|r| r.ms).sum();
        let offline = in_range.iter().filter(|r| r.offline).count() as u64;

        Ok(ListenStats {
            range,
            total_plays: in_range.len() as u64,
            total_minutes: total_ms / 60_000,
            streamed_plays: in_range.len() as u64 - offline,
            offline_plays: offline,
            current_streak_days: streak(&months, now),
            top_tracks: top(&in_range, |r| {
                Some((
                    format!("{}\u{1}{}", r.title, r.artists.join(", ")),
                    r.title.clone(),
                    Some(r.artists.join(", ")),
                ))
            }),
            top_artists: top_artists(&in_range),
            top_albums: top(&in_range, |r| {
                r.album
                    .clone()
                    .map(|a| (a.clone(), a, r.artists.first().cloned()))
            }),
        })
    }
}

export!(Component);

// ── Aggregation ──────────────────────────────────────────────────────────────

/// Generic top-N: `key` returns (identity, display name, subtitle).
fn top(
    recs: &[&Rec],
    key: impl Fn(&Rec) -> Option<(String, String, Option<String>)>,
) -> Vec<StatsItem> {
    let mut acc: HashMap<String, (String, Option<String>, u32, u64)> = HashMap::new();
    for r in recs {
        if let Some((id, name, sub)) = key(r) {
            let e = acc.entry(id).or_insert((name, sub, 0, 0));
            e.2 += 1;
            e.3 += r.ms;
        }
    }
    rank(acc)
}

/// A track with several artists counts for each of them.
fn top_artists(recs: &[&Rec]) -> Vec<StatsItem> {
    let mut acc: HashMap<String, (String, Option<String>, u32, u64)> = HashMap::new();
    for r in recs {
        for a in &r.artists {
            let e = acc.entry(a.clone()).or_insert((a.clone(), None, 0, 0));
            e.2 += 1;
            e.3 += r.ms;
        }
    }
    rank(acc)
}

fn rank(acc: HashMap<String, (String, Option<String>, u32, u64)>) -> Vec<StatsItem> {
    let mut items: Vec<(String, Option<String>, u32, u64)> = acc.into_values().collect();
    items.sort_by(|a, b| b.2.cmp(&a.2).then(b.3.cmp(&a.3)).then(a.0.cmp(&b.0)));
    items
        .into_iter()
        .take(TOP_N)
        .map(|(name, subtitle, plays, ms)| StatsItem {
            name,
            subtitle,
            plays,
            minutes: (ms / 60_000) as u32,
            image_url: None,
        })
        .collect()
}

/// Consecutive days with at least one listen, ending today (or yesterday, so
/// the streak does not read as broken before the first listen of the day).
fn streak(months: &[String], now: u64) -> u32 {
    let mut days: HashSet<u64> = HashSet::new();
    // 14 months comfortably covers any streak we report.
    for m in months.iter().rev().take(14) {
        for r in read_json::<Vec<Rec>>(&bucket_key(m)).unwrap_or_default() {
            days.insert(r.t / DAY);
        }
    }
    let today = now / DAY;
    let mut d = if days.contains(&today) {
        today
    } else if today > 0 && days.contains(&(today - 1)) {
        today - 1
    } else {
        return 0;
    };
    let mut n = 0;
    loop {
        n += 1;
        if d == 0 || !days.contains(&(d - 1)) {
            return n;
        }
        d -= 1;
    }
}

// ── Storage + time helpers ───────────────────────────────────────────────────

fn bucket_key(month: &str) -> String {
    format!("m:{month}")
}

fn read_json<T: for<'de> Deserialize<'de>>(key: &str) -> Option<T> {
    storage_get(key).and_then(|s| serde_json::from_str(&s).ok())
}

fn write_json<T: Serialize>(key: &str, value: &T) -> bool {
    serde_json::to_string(value)
        .map(|s| storage_set(key, &s))
        .unwrap_or(false)
}

/// "YYYY-MM" for a unix timestamp (UTC), without pulling in a date crate.
fn month_key(unix_secs: u64) -> String {
    // Howard Hinnant's civil-from-days algorithm.
    let z = (unix_secs / DAY) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_key_known_dates() {
        assert_eq!(month_key(0), "1970-01");
        assert_eq!(month_key(951_782_400), "2000-02"); // 2000-02-29
        assert_eq!(month_key(1_764_979_200), "2025-12"); // 2025-12-06
        assert_eq!(month_key(1_798_761_599), "2026-12"); // 2026-12-31 23:59:59
        assert_eq!(month_key(1_798_761_600), "2027-01");
    }

    #[test]
    fn rank_orders_by_plays_then_minutes() {
        let mut acc = HashMap::new();
        acc.insert("a".into(), ("a".to_string(), None, 2, 60_000));
        acc.insert("b".into(), ("b".to_string(), None, 2, 120_000));
        acc.insert("c".into(), ("c".to_string(), None, 5, 1));
        let names: Vec<String> = rank(acc).into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["c", "b", "a"]);
    }
}
