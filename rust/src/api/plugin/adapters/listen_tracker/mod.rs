pub mod bindgen;

use crate::api::plugin::commands::{ListenTrackerCommand, PluginRequest, PluginResponse};
use crate::api::plugin::errors::{PluginError, PluginResult};
use crate::api::plugin::loader::get_instance_with_host;
use crate::api::plugin::models::{
    ListenEvent, ListenSource, ListenStats, ListenSubmitOutcome, StatsItem, StatsRange,
};
use crate::api::plugin::storage::{storage_get_sync, storage_set_sync};
use crate::api::plugin::traits::Plugin;
use crate::api::plugin::types::{PluginAdapter, PluginType};
use crate::api::plugin::wasm_runtime::{HostPluginStore, SharedWasmEngine};
use crate::utils::http;
use std::any::Any;

use bindgen::exports_tracker_api;

/// Host functions exposed to listen-tracker plugins.
///
/// Unlike the lyrics host, storage here is the app's persisted per-plugin
/// key-value store: a tracker keeps cursors and aggregates across restarts.
#[flutter_rust_bridge::frb(opaque)]
pub struct ListenTrackerHostImpl {
    plugin_id: String,
}

impl ListenTrackerHostImpl {
    pub fn new(plugin_id: String) -> Self {
        Self { plugin_id }
    }
}

impl Default for ListenTrackerHostImpl {
    fn default() -> Self {
        Self::new("unknown".to_string())
    }
}

impl bindgen::UtilsHost for ListenTrackerHostImpl {
    fn http_request(
        &mut self,
        url: String,
        options: bindgen::RequestOptions,
    ) -> Result<bindgen::HttpResponse, String> {
        let method = match options.method {
            bindgen::HttpMethod::Get => reqwest::Method::GET,
            bindgen::HttpMethod::Post => reqwest::Method::POST,
            bindgen::HttpMethod::Put => reqwest::Method::PUT,
            bindgen::HttpMethod::Delete => reqwest::Method::DELETE,
            bindgen::HttpMethod::Head => reqwest::Method::HEAD,
            bindgen::HttpMethod::Patch => reqwest::Method::PATCH,
            bindgen::HttpMethod::Options => reqwest::Method::OPTIONS,
        };
        let response = http::send_blocking(http::Request {
            method,
            url,
            headers: options.headers.unwrap_or_default(),
            body: options.body,
            timeout_seconds: options.timeout_seconds,
        })?;
        Ok(bindgen::HttpResponse {
            status: response.status,
            headers: response.headers,
            body: response.body,
        })
    }

    fn random_number(&mut self) -> u64 {
        use rand::Rng;
        rand::thread_rng().gen()
    }

    fn current_unix_timestamp(&mut self) -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn storage_get(&mut self, key: String) -> Option<String> {
        // An empty value is how `storage_delete` tombstones a key.
        storage_get_sync(&self.plugin_id, &key).filter(|v| !v.is_empty())
    }

    fn storage_set(&mut self, key: String, value: String) -> bool {
        storage_set_sync(&self.plugin_id, &key, &value)
    }

    fn storage_delete(&mut self, key: String) -> bool {
        // The persisted store has no delete; an empty value reads back as absent.
        storage_set_sync(&self.plugin_id, &key, "")
    }
}

struct ListenTrackerWasmState {
    instance: waclay::Instance,
    store: HostPluginStore<ListenTrackerHostImpl>,
}

pub struct ListenTrackerPluginAdapter {
    name: String,
    state: ListenTrackerWasmState,
}

impl ListenTrackerPluginAdapter {
    pub async fn load(
        name: String,
        wasm_path: String,
        engine: SharedWasmEngine,
    ) -> PluginResult<Self> {
        let mut store = HostPluginStore::new(&engine, ListenTrackerHostImpl::new(name.clone()));

        let instance = get_instance_with_host(&mut store, engine, &wasm_path, |linker, store| {
            bindgen::imports::register_utils_host::<ListenTrackerHostImpl, _>(linker, store)
                .map_err(|e| format!("Failed to register host functions: {:?}", e))?;
            Ok(())
        })
        .await
        .map_err(|e| {
            PluginError::WasmExecutionError(format!(
                "Failed to load WASM for plugin '{}': {}",
                &name, e
            ))
        })?;

        Ok(Self {
            name,
            state: ListenTrackerWasmState { instance, store },
        })
    }
}

impl Plugin for ListenTrackerPluginAdapter {
    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_plugin_type(&self) -> PluginType {
        PluginType::ListenTracker
    }

    fn handle_request(&mut self, request: PluginRequest) -> PluginResult<PluginResponse> {
        let PluginRequest::ListenTracker(command) = request else {
            return Err(PluginError::InvalidConfiguration(format!(
                "Invalid request type for ListenTracker: {:?}",
                request
            )));
        };
        let state = &mut self.state;

        match command {
            ListenTrackerCommand::SubmitListens { events } => {
                let func =
                    exports_tracker_api::get_submit_listens(&state.instance, &mut state.store)
                        .map_err(|e| PluginError::WasmExecutionError(e.to_string()))?;
                let batch = events.into_iter().map(to_bindgen_event).collect();
                let outcome = func
                    .call(&mut state.store, batch)
                    .map_err(|e| PluginError::WasmExecutionError(e.to_string()))?
                    .map_err(PluginError::WasmExecutionError)?;
                Ok(PluginResponse::ListenSubmitResult(to_outcome(outcome)))
            }
            ListenTrackerCommand::GetStats { range } => {
                let func = exports_tracker_api::get_get_stats(&state.instance, &mut state.store)
                    .map_err(|e| PluginError::WasmExecutionError(e.to_string()))?;
                let stats = func
                    .call(&mut state.store, to_bindgen_range(range))
                    .map_err(|e| PluginError::WasmExecutionError(e.to_string()))?
                    .map_err(PluginError::WasmExecutionError)?;
                Ok(PluginResponse::ListenStatsResult(to_listen_stats(stats)))
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl PluginAdapter for ListenTrackerPluginAdapter {
    fn plugin_type() -> PluginType {
        PluginType::ListenTracker
    }

    async fn create(
        name: String,
        wasm_path: String,
        engine: SharedWasmEngine,
    ) -> PluginResult<Box<dyn Plugin>> {
        Ok(Box::new(Self::load(name, wasm_path, engine).await?))
    }
}

// ── Converters ──────────────────────────────────────────────────────────────

fn to_bindgen_event(e: ListenEvent) -> bindgen::ListenEvent {
    bindgen::ListenEvent {
        event_id: e.event_id,
        track_id: e.track_id,
        title: e.title,
        artists: e.artists,
        album: e.album,
        duration_ms: e.duration_ms,
        listened_ms: e.listened_ms,
        started_at: e.started_at,
        source: match e.source {
            ListenSource::Streamed => bindgen::ListenSource::Streamed,
            ListenSource::Offline => bindgen::ListenSource::Offline,
        },
        completed: e.completed,
    }
}

fn to_bindgen_range(r: StatsRange) -> bindgen::StatsRange {
    match r {
        StatsRange::Week => bindgen::StatsRange::Week,
        StatsRange::Month => bindgen::StatsRange::Month,
        StatsRange::SixMonths => bindgen::StatsRange::SixMonths,
        StatsRange::Year => bindgen::StatsRange::Year,
        StatsRange::AllTime => bindgen::StatsRange::AllTime,
    }
}

fn from_bindgen_range(r: bindgen::StatsRange) -> StatsRange {
    match r {
        bindgen::StatsRange::Week => StatsRange::Week,
        bindgen::StatsRange::Month => StatsRange::Month,
        bindgen::StatsRange::SixMonths => StatsRange::SixMonths,
        bindgen::StatsRange::Year => StatsRange::Year,
        bindgen::StatsRange::AllTime => StatsRange::AllTime,
    }
}

fn to_outcome(o: bindgen::SubmitOutcome) -> ListenSubmitOutcome {
    match o {
        bindgen::SubmitOutcome::Accepted => ListenSubmitOutcome::Accepted,
        bindgen::SubmitOutcome::Retry => ListenSubmitOutcome::Retry,
        bindgen::SubmitOutcome::Rejected => ListenSubmitOutcome::Rejected,
        bindgen::SubmitOutcome::AuthFailed => ListenSubmitOutcome::AuthFailed,
    }
}

fn to_stats_item(i: bindgen::StatsItem) -> StatsItem {
    StatsItem {
        name: i.name,
        subtitle: i.subtitle,
        plays: i.plays,
        minutes: i.minutes,
        image_url: i.image_url,
    }
}

fn to_listen_stats(s: bindgen::ListenStats) -> ListenStats {
    ListenStats {
        range: from_bindgen_range(s.range),
        total_plays: s.total_plays,
        total_minutes: s.total_minutes,
        streamed_plays: s.streamed_plays,
        offline_plays: s.offline_plays,
        current_streak_days: s.current_streak_days,
        top_tracks: s.top_tracks.into_iter().map(to_stats_item).collect(),
        top_artists: s.top_artists.into_iter().map(to_stats_item).collect(),
        top_albums: s.top_albums.into_iter().map(to_stats_item).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::plugin::storage::init_storage_manager;
    use crate::api::plugin::wasm_runtime::get_global_engine;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    fn event(id: &str, started_at: u64, source: ListenSource) -> ListenEvent {
        ListenEvent {
            event_id: id.to_string(),
            track_id: format!("test#{id}"),
            title: format!("Song {id}"),
            artists: vec!["Artist A".to_string(), "Artist B".to_string()],
            album: "Album X".to_string(),
            duration_ms: 200_000,
            listened_ms: 180_000,
            started_at,
            source,
            completed: true,
        }
    }

    fn call(plugin: &mut ListenTrackerPluginAdapter, cmd: ListenTrackerCommand) -> PluginResponse {
        plugin
            .handle_request(PluginRequest::ListenTracker(cmd))
            .expect("plugin call failed")
    }

    /// Exercises a real compiled plugin through the adapter.
    ///
    /// ```text
    /// LISTEN_TRACKER_WASM=/path/to/plugin.wasm \
    ///   cargo test listen_tracker -- --ignored --nocapture
    /// ```
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs a compiled listen-tracker plugin: set LISTEN_TRACKER_WASM"]
    async fn roundtrip_submit_and_stats() {
        let path = std::env::var("LISTEN_TRACKER_WASM")
            .expect("set LISTEN_TRACKER_WASM to a listen-tracker plugin.wasm");

        // In-memory stand-in for the app's persisted plugin storage.
        let mem: Arc<Mutex<HashMap<(String, String), String>>> = Arc::default();
        let (w, r) = (mem.clone(), mem);
        init_storage_manager(
            move |p, k, v| {
                w.lock().unwrap().insert((p.into(), k.into()), v.into());
                true
            },
            move |p, k| r.lock().unwrap().get(&(p.to_string(), k.to_string())).cloned(),
        )
        .await;

        let mut plugin =
            ListenTrackerPluginAdapter::load("test".into(), path, get_global_engine().clone())
                .await
                .expect("plugin failed to load");
            
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let batch = vec![
            event("1", now - 3_600, ListenSource::Streamed),
            event("2", now - 1_800, ListenSource::Offline),
            // Re-delivery of "1" must not double count.
            event("1", now - 3_600, ListenSource::Streamed),
        ];

        let PluginResponse::ListenSubmitResult(outcome) =
            call(&mut plugin, ListenTrackerCommand::SubmitListens { events: batch })
        else {
            panic!("unexpected response to SubmitListens");
        };
        assert_eq!(outcome, ListenSubmitOutcome::Accepted);

        let PluginResponse::ListenStatsResult(stats) = call(
            &mut plugin,
            ListenTrackerCommand::GetStats { range: StatsRange::Week },
        ) else {
            panic!("unexpected response to GetStats");
        };
        assert_eq!(stats.total_plays, 2, "duplicate event-id must be ignored");
        assert_eq!(stats.streamed_plays, 1);
        assert_eq!(stats.offline_plays, 1);
        assert_eq!(stats.top_artists.len(), 2);
    }

        /// Submits one listen variant at a time and reports which ones fail.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs a compiled listen-tracker plugin: set LISTEN_TRACKER_WASM"]
    async fn bisect_incorrect_type() {
        let path = std::env::var("LISTEN_TRACKER_WASM").expect("set LISTEN_TRACKER_WASM");

        // Same in-memory storage stand-in as the other test
        let mem: Arc<Mutex<HashMap<(String, String), String>>> = Arc::default();
        let (w, r) = (mem.clone(), mem);
        init_storage_manager(
            move |p, k, v| {
                w.lock().unwrap().insert((p.into(), k.into()), v.into());
                true
            },
            move |p, k| r.lock().unwrap().get(&(p.to_string(), k.to_string())).cloned(),
        )
        .await;

        /*let mut plugin =
            ListenTrackerPluginAdapter::load("test".into(), path, get_global_engine().clone())
                .await
                .expect("plugin failed to load");*/

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let mut variants: Vec<(&str, ListenEvent)> = Vec::new();
        variants.push(("control (all fields filled)", event("a", now - 100, ListenSource::Streamed)));

        let mut e = event("b", now - 200, ListenSource::Streamed);
        e.album = String::new();
        variants.push(("album = None", e));

        let mut e = event("c", now - 300, ListenSource::Streamed);
        e.duration_ms = 0;
        variants.push(("duration = None", e));

        let mut e = event("d", now - 400, ListenSource::Streamed);
        e.artists = vec![];
        variants.push(("artists = empty", e));

        let mut e = event("e", now - 500, ListenSource::Streamed);
        e.artists = vec!["SoFaygo".into(), "Pink Heartz".into(), "2022".into()];
        variants.push(("3 artists", e));

        let mut e = event("f", now - 600, ListenSource::Streamed);
        e.completed = false;
        variants.push(("completed = false", e));

        // Exact shape of the real listen from the app log
        variants.push((
            "REAL listen from the app",
            ListenEvent {
                event_id: "1796593051:content-resolver.bloomfactory.ytmusic::77ss0FCzyf8".into(),
                track_id: "content-resolver.bloomfactory.ytmusic::77ss0FCzyf8".into(),
                title: "Another One".into(),
                artists: vec!["SoFaygo".into(), "Pink Heartz".into(), "2022".into()],
                album: String::new(),
                duration_ms: 197_000,
                listened_ms: 110_840,
                started_at: 1_796_593_051,
                source: ListenSource::Streamed,
                completed: false,
            },
        ));

        let mut failed = Vec::new();
        for (name, ev) in variants {
            // Fresh plugin per variant: a panic can leave the old instance unusable
            let mut p = ListenTrackerPluginAdapter::load(
                "test".into(),
                path.clone(),
                get_global_engine().clone(),
            )
            .await
            .expect("plugin failed to load");

            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                p.handle_request(PluginRequest::ListenTracker(
                    ListenTrackerCommand::SubmitListens { events: vec![ev] },
                ))
            }));
            match outcome {
                Ok(Ok(_)) => println!("OK      {name}"),
                Ok(Err(e)) => {
                    println!("ERR     {name}: {e:?}");
                    failed.push(name);
                }
                Err(_) => {
                    println!("PANIC   {name}");
                    failed.push(name);
                }
            }
        }
        assert!(failed.is_empty(), "failing variants: {failed:?}");
    }
}
