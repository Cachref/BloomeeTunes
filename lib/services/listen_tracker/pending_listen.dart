import 'package:Bloomee/src/rust/api/plugin/models.dart';

/// A counted listen waiting to be delivered to a listen-tracker plugin.
///
/// Stored as JSON in the persistent queue (never as Rust/FRB types, so the
/// on-disk format survives bridge regeneration).
class PendingListen {
  const PendingListen({
    required this.eventId,
    required this.trackId,
    required this.title,
    required this.artists,
    required this.startedAt,
    required this.listenedMs,
    required this.offline,
    required this.completed,
    this.album,
    this.durationMs,
  });

  /// Stable idempotency key: the same listen always has the same id, so
  /// at-least-once delivery cannot double count.
  final String eventId;
  final String trackId;
  final String title;
  final List<String> artists;
  final String? album;
  final int? durationMs;
  final int listenedMs;

  /// Unix seconds when this listen started.
  final int startedAt;

  /// True when played from a downloaded/local file, false when streamed.
  final bool offline;
  final bool completed;

  Map<String, dynamic> toMap() => {
        'id': eventId,
        'tid': trackId,
        'title': title,
        'artists': artists,
        'album': album,
        'dur': durationMs,
        'ms': listenedMs,
        'at': startedAt,
        'off': offline,
        'done': completed,
      };

  factory PendingListen.fromMap(Map<String, dynamic> m) => PendingListen(
        eventId: m['id'] as String,
        trackId: m['tid'] as String,
        title: m['title'] as String,
        artists: (m['artists'] as List).cast<String>(),
        album: m['album'] as String?,
        durationMs: m['dur'] as int?,
        listenedMs: m['ms'] as int,
        startedAt: m['at'] as int,
        offline: m['off'] as bool,
        completed: m['done'] as bool,
      );

  ListenEvent toEvent() => ListenEvent(
        eventId: eventId,
        trackId: trackId,
        title: title,
        artists: artists,
        album: album,
        durationMs: durationMs == null ? null : BigInt.from(durationMs!),
        listenedMs: BigInt.from(listenedMs),
        startedAt: BigInt.from(startedAt),
        source: offline ? ListenSource.offline : ListenSource.streamed,
        completed: completed,
      );

  /// Stable id for a listen of [trackId] that started at [startedAt].
  static String idFor(String trackId, int startedAt) => '$startedAt:$trackId';
}
