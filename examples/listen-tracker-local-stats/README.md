# Local Listen Stats (example listen-tracker plugin)

Reference implementation of Bloomee's `listen-tracker` plugin type. It stores
every counted listen — streamed **and** offline — in the plugin's persistent
storage and computes top tracks/artists/albums, totals and the current streak
for the in-app stats screen. No network access.

The interface lives in [`docs/plugins/listen-tracker/listen-tracker.wit`](../../docs/plugins/listen-tracker/listen-tracker.wit).

## Build

```bash
rustup target add wasm32-wasip1
cargo install wasm-tools

cargo build --release --target wasm32-wasip1
wasm-tools component new \
  target/wasm32-wasip1/release/listen_tracker_local_stats.wasm \
  -o plugin.wasm
```

## Package (`.bex` = zstd-compressed tar, flat layout)

```bash
cp ../../docs/plugins/listen-tracker/listen-tracker.wit plugin.wit
tar -cf - manifest.json plugin.wasm plugin.wit | zstd -o local-listen-stats.bex
```

Install the `.bex` from the app's plugin manager.

## Test the host adapter against your build

```bash
cd ../../rust
LISTEN_TRACKER_WASM=../examples/listen-tracker-local-stats/plugin.wasm \
  cargo test listen_tracker -- --ignored --nocapture
```

> Not yet built or run end to end: the environment this was written in could
> not download the `wasm32-wasip1` target. The Rust sources type-check and the
> pure-logic unit tests pass on the host (`cargo test` in this directory).
