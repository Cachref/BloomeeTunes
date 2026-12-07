import 'dart:async';
import 'dart:convert';
import 'dart:developer';

import 'package:Bloomee/blocs/media_player/bloomee_player_cubit.dart';
import 'package:Bloomee/core/constants/sentinel_values.dart';
import 'package:Bloomee/core/models/exported.dart';
import 'package:Bloomee/services/db/dao/cache_dao.dart';
import 'package:Bloomee/services/listen_tracker/listen_tracker_service.dart';
import 'package:Bloomee/services/listen_tracker/pending_listen.dart';
import 'package:Bloomee/services/plugin/plugin_event_bus.dart';
import 'package:Bloomee/services/scrobble/playback_session_tracker.dart';
import 'package:bloc/bloc.dart';
import 'package:connectivity_plus/connectivity_plus.dart';

/// Feeds counted listens to listen-tracker plugins.
///
/// Uses the same [PlaybackSessionTracker] as Last.fm scrobbling, so "what is
/// a listen" is defined in exactly one place, and it sits on the player engine
/// so it sees streamed AND downloaded/local playback alike. Each listen is
/// tagged offline/streamed from the player's `isOffline` flag at the moment
/// the listen is counted.
///
/// The state is the number of loaded trackers, which lets UI show or hide
/// tracker-dependent entry points.
class ListenTrackerCubit extends Cubit<int> {
  ListenTrackerCubit({
    required this.playerCubit,
    required CacheDAO cacheDao,
    required this.service,
  })  : _cacheDao = cacheDao,
        super(0) {
    _tracker = PlaybackSessionTracker<Track>(
      keyOf: (t) => isTrackNull(t) ? '' : '${t.id}|${t.title}',
      durationSecOf: _durationSec,
      onNowPlaying: (_) {},
      onScrobble: _onCounted,
      onSessionEnd: _onSessionEnd,
    );
    _wirePlayerEvents();
    unawaited(_start());
  }

  final BloomeePlayerCubit playerCubit;
  final ListenTrackerService service;
  final CacheDAO _cacheDao;

  late final PlaybackSessionTracker<Track> _tracker;
  final List<StreamSubscription> _subs = [];

  /// Durable marker for the listen currently in progress, written the moment
  /// it is counted. If the app is killed before the session ends, the next
  /// launch still delivers it (with the minimum listened time).
  static const _openKey = 'listentracker:open';
  bool _openOffline = false;
  /// Whether the in-progress listen was counted from a local file.
  bool _recovered = false;

  Future<void> _start() async {
    await service.pruneOrphans();
    await refresh(); // recovery happens inside refresh() once a tracker is loaded
  }

  Future<void> refresh() async {
    final loaded = (await service.loadedTrackerIds()).length;
    print('[LT] loaded trackers: $loaded');
    if (!isClosed) emit(loaded);
    if (loaded > 0 && !_recovered) {
      _recovered = true; // set before the await, so concurrent refreshes can't recover twice
      await _recoverOpenListen();
    }
    await service.kick();
  }

  void _wirePlayerEvents() {
    final player = playerCubit.bloomeePlayer;
    final engine = player.engine;
    void sample() {
      final t = player.currentMedia;
      _tracker.update(
        track: isTrackNull(t) ? null : t,
        playing: engine.playing,
      );
    }

    _subs
      ..add(engine.playingStream.listen((_) => sample()))
      ..add(engine.stateStream.listen((_) => sample()))
      ..add(engine.durationStream.listen((_) => sample()))
      ..add(engine.completionStream.listen((_) {
        sample();
        _tracker.onCompleted();
      }))
      ..add(PluginEventBus.instance.events.listen((_) => unawaited(refresh())))
      ..add(Connectivity().onConnectivityChanged.listen((r) {
        if (!r.contains(ConnectivityResult.none)) unawaited(service.kick());
      }));
    sample();
  }

  // ── Listen lifecycle ───────────────────────────────────────────────────────

  /// The listen threshold was just crossed: remember it durably.
  void _onCounted(Track track, int startedAt) {
        print('[LT] listen counted: ${track.title} offline=${playerCubit.bloomeePlayer.isOffline.value}');
    _openOffline = playerCubit.bloomeePlayer.isOffline.value;
    final minMs = (_tracker.elapsed).inMilliseconds;
    unawaited(_cacheDao.putCache(
      _openKey,
      jsonEncode(_toPending(track, startedAt, minMs, completed: false).toMap()),
    ));
  }

  /// A counted listen finished: deliver it with the real listened time.
  void _onSessionEnd(Track track, int startedAt, Duration listened) {
    print('[LT] session end: ${track.title}, listened ${listened.inSeconds}s');
    final durMs = track.durationMs?.toInt();
    final ms = listened.inMilliseconds;
    // Within 10% of the end (or no duration to compare against) counts as completed.
    final completed = durMs != null && durMs > 0 && ms >= durMs * 0.9;
    final listen = _toPending(track, startedAt, ms, completed: completed);
    unawaited(service.record(listen).then((_) => _cacheDao.removeCache(_openKey)));
  }

    PendingListen _toPending(Track t, int startedAt, int ms,
        {required bool completed}) {
      final album = t.album?.title.trim();
      final albumKey = (album ?? '').toLowerCase();
      final titleKey = t.title.trim().toLowerCase();
      final yearRe = RegExp(r'^(19|20)\d{2}$');

      // Sources sometimes put the release year or the album name into the
      // artist list. Drop those, plus empty names and duplicates.
      final seen = <String>{};
      final artists = <String>[];
      for (final a in t.artists) {
        final name = a.name.trim();
        final key = name.toLowerCase();
        if (name.isEmpty) continue;
        if (yearRe.hasMatch(name)) continue;
        if (albumKey.isNotEmpty && key == albumKey) continue;
        if (key == titleKey) continue;
        if (seen.add(key)) artists.add(name);
      }

      // Some sources (YouTube Music) give "Artist, Artist, Album" with no
      // separate album field. When the album is missing and there is more than
      // one entry, the last one is the album.
      String? resolvedAlbum = (album == null || album.isEmpty) ? null : album;
      if (resolvedAlbum == null && artists.length >= 2) {
        resolvedAlbum = artists.removeLast();
      }

      return PendingListen(
        eventId: PendingListen.idFor(t.id, startedAt),
        trackId: t.id,
        title: t.title,
        artists: artists,
        album: resolvedAlbum,
        durationMs: t.durationMs?.toInt(),
        listenedMs: ms,
        startedAt: startedAt,
        offline: _openOffline,
        completed: completed,
      );
    }

  Future<void> _recoverOpenListen() async {
    try {
      final raw = await _cacheDao.getCacheValue(_openKey);
      if (raw == null || raw.isEmpty) return;
      await service.record(
        PendingListen.fromMap(jsonDecode(raw) as Map<String, dynamic>),
      );
      await _cacheDao.removeCache(_openKey);
    } catch (e) {
      log('Could not recover interrupted listen: $e', name: 'ListenTracker');
      await _cacheDao.removeCache(_openKey);
    }
  }

  int _durationSec(Track t) {
    final ms = t.durationMs?.toInt();
    return ms != null ? ms ~/ 1000 : 0;
  }

  @override
  Future<void> close() async {
    for (final s in _subs) {
      await s.cancel();
    }
    _tracker.dispose();
    service.dispose();
    return super.close();
  }
}
