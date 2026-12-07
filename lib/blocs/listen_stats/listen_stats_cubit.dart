import 'package:Bloomee/src/rust/api/plugin/models.dart';
import 'package:flutter_bloc/flutter_bloc.dart';

/// Signature of ListenTrackerService.fetchStats, so the cubit does not care
/// how the service is obtained.
typedef FetchListenStats = Future<ListenStats> Function(
    String pluginId, StatsRange range);

/// Plain-int view of [ListenStats] (the bridge hands u64 fields back as BigInt).
class ListenStatsView {
  final int totalPlays;
  final int totalMinutes;
  final int streamedPlays;
  final int offlinePlays;
  final int streakDays;
  final List<StatsItem> topTracks;
  final List<StatsItem> topArtists;
  final List<StatsItem> topAlbums;

  const ListenStatsView({
    required this.totalPlays,
    required this.totalMinutes,
    required this.streamedPlays,
    required this.offlinePlays,
    required this.streakDays,
    required this.topTracks,
    required this.topArtists,
    required this.topAlbums,
  });

  factory ListenStatsView.from(ListenStats s) => ListenStatsView(
        totalPlays: _toInt(s.totalPlays),
        totalMinutes: _toInt(s.totalMinutes),
        streamedPlays: _toInt(s.streamedPlays),
        offlinePlays: _toInt(s.offlinePlays),
        streakDays: _toInt(s.currentStreakDays),
        topTracks: s.topTracks,
        topArtists: s.topArtists,
        topAlbums: s.topAlbums,
      );

  bool get isEmpty => totalPlays == 0;

  static int _toInt(Object n) => n is BigInt ? n.toInt() : n as int;
}

class ListenStatsState {
  final StatsRange range;
  final bool loading;
  final String? error;
  final ListenStatsView? data;

  const ListenStatsState({
    required this.range,
    this.loading = false,
    this.error,
    this.data,
  });

  ListenStatsState copyWith({
    StatsRange? range,
    bool? loading,
    String? error,
    bool clearError = false,
    ListenStatsView? data,
  }) =>
      ListenStatsState(
        range: range ?? this.range,
        loading: loading ?? this.loading,
        error: clearError ? null : (error ?? this.error),
        data: data ?? this.data,
      );
}

class ListenStatsCubit extends Cubit<ListenStatsState> {
  final String pluginId;
  final FetchListenStats _fetch;
  int _token = 0;

  ListenStatsCubit({required this.pluginId, required FetchListenStats fetch})
      : _fetch = fetch,
        super(const ListenStatsState(range: StatsRange.month, loading: true));

  /// Loads [range] (or reloads the current one). Late answers from a range the
  /// user already left are dropped.
  Future<void> load([StatsRange? range]) async {
    final target = range ?? state.range;
    final token = ++_token;
    emit(state.copyWith(range: target, loading: true, clearError: true));
    try {
      final stats = await _fetch(pluginId, target);
      if (isClosed || token != _token) return;
      emit(state.copyWith(
          loading: false, data: ListenStatsView.from(stats)));
    } catch (e) {
      if (isClosed || token != _token) return;
      emit(state.copyWith(loading: false, error: e.toString()));
    }
  }
}
