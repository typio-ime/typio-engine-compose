# Development Setup

## Prerequisites

| Tool | Minimum version | Purpose |
|------|-----------------|---------|
| Rust | stable (edition 2021) | Builds the engine executable |
| cargo | bundled with Rust | Runs builds and tests |

## Build

```bash
cargo build
cargo build --release
```

| Profile | Artifact |
|---------|----------|
| Debug | `target/debug/typio-engine-compose` |
| Release | `target/release/typio-engine-compose` |

## Development Run

```bash
cargo build --release
```

`typio-engine-compose.toml` uses `command = "./target/release/typio-engine-compose"`,
so the release worker must exist before starting the host.

From the `typio-linux` repository:

```bash
LD_LIBRARY_PATH=../libtypio/target/release \
  ./build/src/typio --verbose \
  --engine-dir ../typio-engine-compose
```

See [How to Package the Engine for Distribution](../how-to/package-for-distribution.md)
for production installation.
