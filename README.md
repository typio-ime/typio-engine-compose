# typio-engine-compose

A Latin keyboard engine for Typio. It commits printable Unicode text directly
and provides a Shift+Alt compose picker for accented Latin characters
(`'` + `a` → `á`, `"` + `u` → `ü`, etc.).

This is **one of many** optional Typio keyboard engines, not a framework
default. The framework itself ships no engine and supports the zero-engine
state (unhandled keys pass through to the focused application unchanged).
Install this engine if you want Latin compose sequences.

## Role in the ecosystem

`typio-engine-compose` is a native Typio engine executable. The host discovers
`typio-engine-compose.toml`, starts the engine command declared by that
manifest, and exchanges Typio Engine Protocol frames over the private engine fd.

| What | Where |
|---|---|
| Engine implementation | [`src/main.rs`](src/main.rs) |
| Manifest | [`typio-engine-compose.toml`](typio-engine-compose.toml) |
| Host framework | [Typio runtime](https://github.com/typio-ime/typio/tree/main/crates/typio-runtime) |

## Build

```bash
cargo build --locked --release
```

The output is `target/release/typio-engine-compose`.

For a development host run, point the host at the repository root:

```bash
typio --engine-dir "$PWD"
```

## Test

```bash
cargo test --locked
typio-engine-check ./typio-engine-compose.toml
```

Unit tests cover the compose state machine.

## Key design points

- **Worker executable** — runs out of process from the daemon.
- **Manifest discovery** — `typio-engine-compose.toml` declares metadata,
  capabilities, and worker argv.
- **Compose rules** — simple static table (`'` + `a` -> `á`, etc.).
- **No runtime dependencies** — no dictionaries, model files, or shared engine
  library.

## License

MIT — see [`LICENSE`](LICENSE).
