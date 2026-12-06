import 'dart:async';
import 'dart:developer';

import 'package:Bloomee/services/db/dao/cache_dao.dart';
import 'package:Bloomee/services/listen_tracker/listen_queue.dart';
import 'package:Bloomee/services/listen_tracker/pending_listen.dart';
import 'package:Bloomee/services/plugin/plugin_service.dart';
import 'package:Bloomee/src/rust/api/plugin/commands.dart';
import 'package:Bloomee/src/rust/api/plugin/models.dart';
import 'package:Bloomee/src/rust/api/plugin/types.dart';

/// Fans counted listens out to every loaded listen-tracker plugin.
///
/// Each plugin gets its own persistent [ListenQueue], so one slow or failing
/// tracker never blocks another, and listens made offline are delivered once
/// the tracker is reachable again.
///
/// Application-lifetime singleton (see ARCHITECTURE.md, Service Layer).
class ListenTrackerService {
  ListenTrackerService({
    required CacheDAO cacheDao,
    required PluginService pluginService,
  })  : _cacheDao = cacheDao,
        _plugins = pluginService;

  final CacheDAO _cacheDao;
  final PluginService _plugins;
  final Map<String, ListenQueue> _queues = {};
  bool _disposed = false;

  /// IDs of installed listen-tracker plugins that are currently loaded.
  Future<List<String>> loadedTrackerIds() async {
    final loaded = _plugins.getLoadedPlugins().toSet();
    final all = await _plugins.getAvailablePlugins();
    return all
        .where((p) =>
            p.pluginType == PluginType.listenTracker &&
            loaded.contains(p.manifest.id))
        .map((p) => p.manifest.id)
        .toList();
  }

  /// Queue [listen] for every loaded tracker. A no-op when none is loaded:
  /// trackers only see listens made while they were installed and enabled.
  Future<void> record(PendingListen listen) async {
    if (_disposed) return;
    try {
      final ids = await loadedTrackerIds();
      print('[LT] record: ${listen.title}, loaded trackers = $ids');
      for (final id in ids) {
        await _queueFor(id).enqueue(listen);
      }
    } catch (e) {
      log('Failed to record listen: $e', name: 'ListenTracker');
    }
  }

  /// Retry delivery everywhere (app start, connectivity regained).
  Future<void> kick() async {
    if (_disposed) return;
    try {
      for (final id in await loadedTrackerIds()) {
        _queueFor(id).kick();
      }
    } catch (e) {
      log('Failed to kick queues: $e', name: 'ListenTracker');
    }
  }

  /// Drop queued listens of plugins that are no longer installed, so a deleted
  /// tracker cannot leave undeliverable rows behind forever.
  Future<void> pruneOrphans() async {
    try {
      final installed =
          (await _plugins.getAvailablePlugins()).map((p) => p.manifest.id);
      final keep = installed.toSet();
      final rows = await _cacheDao.getCacheByPrefix(ListenQueue.keyPrefix);
      final orphaned = rows.where((r) {
        final id = r.key.substring(ListenQueue.keyPrefix.length).split(':').first;
        return !keep.contains(id);
      }).map((r) => r.key);
      await _cacheDao.removeCacheKeys(orphaned.toList());
    } catch (e) {
      log('Failed to prune orphaned listens: $e', name: 'ListenTracker');
    }
  }

  /// Number of listens still waiting for [pluginId].
  Future<int> pendingFor(String pluginId) => _queueFor(pluginId).pendingCount();

  /// Ask [pluginId] for its statistics. Throws when the plugin does not
  /// support stats (a forward-only tracker) or fails.
  Future<ListenStats> fetchStats(String pluginId, StatsRange range) async {
    final response = await _plugins.execute(
      pluginId: pluginId,
      request: PluginRequest.listenTracker(
        ListenTrackerCommand.getStats(range: range),
      ),
    );
    if (response is PluginResponse_ListenStatsResult) return response.field0;
    throw StateError('Unexpected response from $pluginId: $response');
  }

  ListenQueue _queueFor(String pluginId) => _queues.putIfAbsent(
        pluginId,
        () => ListenQueue(
          cacheDao: _cacheDao,
          pluginId: pluginId,
          submit: (batch) => _submit(pluginId, batch),
        ),
      );

  Future<ListenSubmitOutcome> _submit(
      String pluginId, List<PendingListen> batch) async {
    try {
      print('[LT] first event: ${batch.first.toMap()}');
      final response = await _plugins.execute(
        pluginId: pluginId,
        request: PluginRequest.listenTracker(
          ListenTrackerCommand.submitListens(
            events: batch.map((l) => l.toEvent()).toList(),
          ),
        ),
      );
      print('[LT] raw response: ${response.runtimeType} -> $response');
      if (response is PluginResponse_ListenSubmitResult) {
        final outcome = response.field0;
        print('[LT] delivered ${batch.length} -> $outcome');
        if (outcome == ListenSubmitOutcome.accepted) {
          // Ask the plugin what it stored, to prove the whole chain works
          try {
            final s = await fetchStats(pluginId, StatsRange.allTime);
            print('[LT] stats: ${s.totalPlays} plays '
                '(${s.streamedPlays} streamed, ${s.offlinePlays} offline), '
                '${s.totalMinutes} min, '
                'top: ${s.topTracks.map((t) => t.name).join(", ")}');
          } catch (e) {
            print('[LT] fetchStats failed: $e');
          }
        }
        return outcome;
      }
      return ListenSubmitOutcome.retry;
    } catch (e) {
      print('[LT] submit failed: $e');
      log('Tracker $pluginId submit failed: $e', name: 'ListenTracker');
      return ListenSubmitOutcome.retry;
    }
  }

  void dispose() {
    _disposed = true;
    for (final q in _queues.values) {
      q.dispose();
    }
    _queues.clear();
  }
}
