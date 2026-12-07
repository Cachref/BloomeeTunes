import 'package:Bloomee/blocs/listen_stats/listen_stats_cubit.dart';
import 'package:Bloomee/core/theme/app_theme.dart';
import 'package:Bloomee/l10n/app_localizations.dart';
import 'package:Bloomee/src/rust/api/plugin/models.dart';
import 'package:flutter/material.dart';
import 'package:flutter_bloc/flutter_bloc.dart';

/// stats.fm-style listening stats, fed by a listen-tracker plugin.
class ListenStatsScreen extends StatelessWidget {
  final String pluginId;
  final FetchListenStats fetch;

  const ListenStatsScreen({
    super.key,
    required this.pluginId,
    required this.fetch,
  });

  @override
  Widget build(BuildContext context) {
    return BlocProvider(
      create: (_) =>
          ListenStatsCubit(pluginId: pluginId, fetch: fetch)..load(),
      child: const _StatsBody(),
    );
  }
}

class _StatsBody extends StatelessWidget {
  const _StatsBody();

  static String _rangeLabel(StatsRange r, AppLocalizations l) => switch (r) {
        StatsRange.week => l.listenStatsRangeWeek,
        StatsRange.month => l.listenStatsRangeMonth,
        StatsRange.sixMonths => l.listenStatsRangeSixMonths,
        StatsRange.year => l.listenStatsRangeYear,
        StatsRange.allTime => l.listenStatsRangeAllTime,
      };

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context)!;
    return Scaffold(
      backgroundColor: AppTheme.themeColor,
      appBar: AppBar(
        backgroundColor: AppTheme.themeColor,
        elevation: 0,
        title: Text(l.listenStatsTitle,
            style: AppTheme.primaryTextStyle
                .copyWith(fontSize: 22, color: AppTheme.primaryColor1)),
        iconTheme: const IconThemeData(color: AppTheme.primaryColor1),
      ),
      body: BlocBuilder<ListenStatsCubit, ListenStatsState>(
        builder: (context, state) {
          final cubit = context.read<ListenStatsCubit>();
          return RefreshIndicator(
            onRefresh: cubit.load,
            child: ListView(
              physics: const AlwaysScrollableScrollPhysics(),
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 32),
              children: [
                _RangeSelector(
                  selected: state.range,
                  labelOf: (r) => _rangeLabel(r, l),
                  onSelected: cubit.load,
                ),
                const SizedBox(height: 16),
                if (state.data == null && state.loading)
                  const Padding(
                    padding: EdgeInsets.only(top: 80),
                    child: Center(child: CircularProgressIndicator()),
                  )
                else if (state.data == null && state.error != null)
                  _Message(text: l.listenStatsError, detail: state.error)
                else if (state.data != null) ...[
                  if (state.error != null)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 8),
                      child: Text(l.listenStatsError,
                          style: AppTheme.secondoryTextStyle
                              .copyWith(color: AppTheme.accentColor2)),
                    ),
                  if (state.data!.isEmpty)
                    _Message(text: l.listenStatsEmpty)
                  else
                    AnimatedOpacity(
                      duration: const Duration(milliseconds: 150),
                      opacity: state.loading ? 0.5 : 1,
                      child: _Content(data: state.data!),
                    ),
                ],
              ],
            ),
          );
        },
      ),
    );
  }
}

class _RangeSelector extends StatelessWidget {
  final StatsRange selected;
  final String Function(StatsRange) labelOf;
  final ValueChanged<StatsRange> onSelected;

  const _RangeSelector({
    required this.selected,
    required this.labelOf,
    required this.onSelected,
  });

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          for (final r in StatsRange.values)
            Padding(
              padding: const EdgeInsets.only(right: 8),
              child: ChoiceChip(
                label: Text(labelOf(r)),
                selected: r == selected,
                showCheckmark: false,
                selectedColor: AppTheme.accentColor1,
                backgroundColor: Colors.white10,
                side: BorderSide.none,
                labelStyle: AppTheme.secondoryTextStyleMedium.copyWith(
                  color: r == selected ? Colors.black : AppTheme.primaryColor1,
                ),
                onSelected: (_) => onSelected(r),
              ),
            ),
        ],
      ),
    );
  }
}

class _Content extends StatelessWidget {
  final ListenStatsView data;
  const _Content({required this.data});

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context)!;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        _SummaryCard(data: data),
        _Section(title: l.listenStatsTopTracks, items: data.topTracks),
        _Section(title: l.listenStatsTopArtists, items: data.topArtists),
        _Section(title: l.listenStatsTopAlbums, items: data.topAlbums),
      ],
    );
  }
}

String _formatMinutes(int minutes, AppLocalizations l) {
  if (minutes < 60) return l.listenStatsMinutesShort(minutes);
  final h = minutes ~/ 60;
  final m = minutes % 60;
  return l.listenStatsHoursMinutesShort(h, m);
}

class _SummaryCard extends StatelessWidget {
  final ListenStatsView data;
  const _SummaryCard({required this.data});

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context)!;
    final total = data.streamedPlays + data.offlinePlays;
    final streamedFlex = total == 0 ? 1 : data.streamedPlays;
    final offlineFlex = total == 0 ? 0 : data.offlinePlays;

    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(18),
      decoration: BoxDecoration(
        color: Colors.white.withValues(alpha: 0.06),
        borderRadius: BorderRadius.circular(20),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.listenStatsListeningTime,
              style: AppTheme.secondoryTextStyle
                  .copyWith(color: Colors.white60, fontSize: 13)),
          const SizedBox(height: 4),
          Text(_formatMinutes(data.totalMinutes, l),
              style: AppTheme.primaryTextStyle
                  .copyWith(fontSize: 34, color: AppTheme.primaryColor1)),
          const SizedBox(height: 14),
          Row(
            children: [
              _Stat(label: l.listenStatsPlays, value: '${data.totalPlays}'),
              _Stat(
                  label: l.listenStatsStreak,
                  value: l.listenStatsStreakDays(data.streakDays)),
            ],
          ),
          const SizedBox(height: 18),
          ClipRRect(
            borderRadius: BorderRadius.circular(6),
            child: SizedBox(
              height: 8,
              child: Row(
                children: [
                  Expanded(
                    flex: streamedFlex,
                    child: Container(color: AppTheme.accentColor1),
                  ),
                  if (offlineFlex > 0)
                    Expanded(
                      flex: offlineFlex,
                      child: Container(color: AppTheme.accentColor2),
                    ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              _Legend(
                  color: AppTheme.accentColor1,
                  text: l.listenStatsStreamed(data.streamedPlays)),
              const SizedBox(width: 16),
              _Legend(
                  color: AppTheme.accentColor2,
                  text: l.listenStatsOffline(data.offlinePlays)),
            ],
          ),
        ],
      ),
    );
  }
}

class _Stat extends StatelessWidget {
  final String label;
  final String value;
  const _Stat({required this.label, required this.value});

  @override
  Widget build(BuildContext context) {
    return Expanded(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(value,
              style: AppTheme.secondoryTextStyleMedium
                  .copyWith(fontSize: 20, color: AppTheme.primaryColor1)),
          Text(label,
              style: AppTheme.secondoryTextStyle
                  .copyWith(fontSize: 12, color: Colors.white54)),
        ],
      ),
    );
  }
}

class _Legend extends StatelessWidget {
  final Color color;
  final String text;
  const _Legend({required this.color, required this.text});

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Container(
          width: 10,
          height: 10,
          decoration: BoxDecoration(color: color, shape: BoxShape.circle),
        ),
        const SizedBox(width: 6),
        Text(text,
            style: AppTheme.secondoryTextStyle
                .copyWith(fontSize: 12, color: Colors.white70)),
      ],
    );
  }
}

class _Section extends StatefulWidget {
  final String title;
  final List<StatsItem> items;
  const _Section({required this.title, required this.items});

  @override
  State<_Section> createState() => _SectionState();
}

class _SectionState extends State<_Section> {
  static const _collapsed = 10;
  bool _expanded = false;

  @override
  Widget build(BuildContext context) {
    final items = widget.items;
    if (items.isEmpty) return const SizedBox.shrink();
    final shown = _expanded ? items : items.take(_collapsed).toList();
    return Padding(
      padding: const EdgeInsets.only(top: 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(widget.title,
              style: AppTheme.primaryTextStyle
                  .copyWith(fontSize: 20, color: AppTheme.primaryColor1)),
          const SizedBox(height: 8),
          for (var i = 0; i < shown.length; i++)
            _ItemTile(rank: i + 1, item: shown[i]),
          if (items.length > _collapsed)
            TextButton(
              onPressed: () => setState(() => _expanded = !_expanded),
              child: Text(_expanded ? 'Show less' : 'Show all ${items.length}'),
            ),
        ],
      ),
    );
  }
}

class _ItemTile extends StatelessWidget {
  final int rank;
  final StatsItem item;
  const _ItemTile({required this.rank, required this.item});

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context)!;
    final subtitle = item.subtitle;
    final image = item.imageUrl;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Row(
        children: [
          SizedBox(
            width: 28,
            child: Text('$rank',
                style: AppTheme.primaryTextStyle.copyWith(
                    fontSize: 16,
                    color: rank <= 3
                        ? AppTheme.accentColor1light
                        : Colors.white38)),
          ),
          ClipRRect(
            borderRadius: BorderRadius.circular(8),
            child: SizedBox(
              width: 48,
              height: 48,
              child: image == null || image.isEmpty
                  ? const _ImageFallback()
                  : Image.network(
                      image,
                      fit: BoxFit.cover,
                      errorBuilder: (_, __, ___) => const _ImageFallback(),
                    ),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(item.name,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AppTheme.secondoryTextStyleMedium
                        .copyWith(fontSize: 15, color: AppTheme.primaryColor1)),
                if (subtitle != null && subtitle.isNotEmpty)
                  Text(subtitle,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AppTheme.secondoryTextStyle
                          .copyWith(fontSize: 12, color: Colors.white54)),
              ],
            ),
          ),
          const SizedBox(width: 8),
          Column(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Text(l.listenStatsPlaysCount(item.plays),
                  style: AppTheme.secondoryTextStyleMedium
                      .copyWith(fontSize: 13, color: AppTheme.primaryColor1)),
              Text(_formatMinutes(item.minutes, l),
                  style: AppTheme.secondoryTextStyle
                      .copyWith(fontSize: 11, color: Colors.white54)),
            ],
          ),
        ],
      ),
    );
  }
}

class _ImageFallback extends StatelessWidget {
  const _ImageFallback();

  @override
  Widget build(BuildContext context) => Container(
        color: Colors.white10,
        child: const Icon(Icons.music_note_rounded, color: Colors.white38),
      );
}

class _Message extends StatelessWidget {
  final String text;
  final String? detail;
  const _Message({required this.text, this.detail});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(top: 80),
      child: Column(
        children: [
          Text(text,
              textAlign: TextAlign.center,
              style: AppTheme.secondoryTextStyleMedium
                  .copyWith(fontSize: 16, color: AppTheme.primaryColor1)),
          if (detail != null) ...[
            const SizedBox(height: 8),
            Text(detail!,
                textAlign: TextAlign.center,
                maxLines: 4,
                overflow: TextOverflow.ellipsis,
                style: AppTheme.secondoryTextStyle
                    .copyWith(fontSize: 12, color: Colors.white38)),
          ],
        ],
      ),
    );
  }
}
