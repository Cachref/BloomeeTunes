import 'dart:async';
import 'dart:convert';
import 'dart:developer';
import 'dart:math' as math;

import 'package:Bloomee/services/db/dao/cache_dao.dart';
import 'package:Bloomee/services/listen_tracker/pending_listen.dart';
import 'package:Bloomee/src/rust/api/plugin/models.dart';

/// Persistent, serialised outbox of listens for ONE listen-tracker plugin.
///
/// Every counted listen is written to disk first, whether the device is online
/// or not, then delivered in batches. That is what makes offline listens
/// (downloaded tracks, or streams played while the tracker's service is
/// unreachable) reach the plugin later, oldest first.
///
/// Mirrors `ScrobbleQueue` (one row per item, exponential backoff) but is
/// decoupled from any backend: delivery is the injected [submit] function.
class ListenQueue {
  ListenQueue({
    required CacheDAO cacheDao,
    required this.pluginId,
    required this.submit,
  })  : _dao = cacheDao,
        _prefix = '$keyPrefix$pluginId:';

  /// Row key prefix shared by all plugins' queues.
  static const keyPrefix = 'listenq:';
  static const maxBatch = 50;
  static const _maxQueued = 10000;

  final String pluginId;

  /// Delivers a batch. Must not throw; map failures to [ListenSubmitOutcome.retry].
  final Future<ListenSubmitOutcome> Function(List<PendingListen> batch) submit;

  final CacheDAO _dao;
  final String _prefix;

  Future<void> _chain = Future.value();
  Timer? _retryTimer;
  int _failures = 0;
  int _seq = 0;
  bool _authPaused = false;
  bool _disposed = false;

  Future<T> _serial<T>(Future<T> Function() action) {
    final r = _chain.then((_) => action());
    _chain = r.then<void>((_) {}, onError: (_) {});
    return r;
  }

  Future<void> enqueue(PendingListen listen) async {
    await _serial(() async {
      // Sorted by key: oldest listen first, even when backlog arrives late.
      final key =
          '$_prefix${listen.startedAt.toString().padLeft(12, '0')}-${(_seq++).toString().padLeft(6, '0')}';
      await _dao.putCache(key, jsonEncode(listen.toMap()));
      print('[LT] queue: stored $key');
    });
    unawaited(flush());
  }

  Future<int> pendingCount() async =>
      (await _dao.getCacheByPrefix(_prefix)).length;

  /// Retry now (app start, connectivity regained, user action).
  void kick() {
    _authPaused = false;
    _failures = 0;
    unawaited(flush());
  }

  Future<void> clear() => _serial(() async {
        final rows = await _dao.getCacheByPrefix(_prefix);
        await _dao.removeCacheKeys(rows.map((r) => r.key).toList());
        _retryTimer?.cancel();
        _failures = 0;
      });

  Future<void> flush() => _serial(() async {
        if (_disposed || _authPaused) return;
        _retryTimer?.cancel();

        while (!_disposed) {
          final rows = await _dao.getCacheByPrefix(_prefix, limit: maxBatch);
          print('[LT] flush: ${rows.length} row(s), paused=$_authPaused');
          if (rows.isEmpty) {
            _failures = 0;
            return;
          }
          final batch = <PendingListen>[];
          final goodKeys = <String>[];
          final badKeys = <String>[];
          for (final r in rows) {
            try {
              batch.add(PendingListen.fromMap(
                  jsonDecode(r.value) as Map<String, dynamic>));
              goodKeys.add(r.key);
            } catch (_) {
              badKeys.add(r.key); // corrupt row: drop it, never block the queue
            }
          }
          if (badKeys.isNotEmpty) await _dao.removeCacheKeys(badKeys);
          if (batch.isEmpty) continue;

          print('[LT] submitting ${batch.length}');
          final outcome = await submit(batch);
          print('[LT] outcome: $outcome');
          switch (outcome) {
            case ListenSubmitOutcome.accepted:
              await _dao.removeCacheKeys(goodKeys);
              _failures = 0;
              break;
            case ListenSubmitOutcome.rejected:
              log('Dropping rejected batch (${batch.length}) for $pluginId',
                  name: 'ListenTracker');
              await _dao.removeCacheKeys(goodKeys);
              break;
            case ListenSubmitOutcome.retry:
              _scheduleRetry();
              return;
            case ListenSubmitOutcome.authFailed:
              _authPaused = true; // resumes via kick() after re-auth
              log('Listen delivery paused for $pluginId: auth failed',
                  name: 'ListenTracker');
              return;
          }
        }
      }).then((_) => _trim());

  Future<void> _trim() async {
    final rows = await _dao.getCacheByPrefix(_prefix);
    if (rows.length > _maxQueued) {
      await _dao.removeCacheKeys(
          rows.take(rows.length - _maxQueued).map((r) => r.key).toList());
    }
  }

  void _scheduleRetry() {
    _failures++;
    final secs = math.min(30 * 60, 15 * math.pow(2, _failures - 1).toInt());
    _retryTimer?.cancel();
    _retryTimer = Timer(Duration(seconds: secs), () => unawaited(flush()));
    log('Listen delivery retry for $pluginId in ${secs}s',
        name: 'ListenTracker');
  }

  void dispose() {
    _disposed = true;
    _retryTimer?.cancel();
  }
}
