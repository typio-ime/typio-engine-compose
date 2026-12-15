# typio-engine-compose

A pass-through Latin keyboard engine for Typio with built-in compose input
(`'` + `e` → `é`, `"` + `u` → `ü`, `---` → `—`, `^1` → `¹`, etc.).

In normal typing mode every key passes through natively (`NotHandled`) so
application shortcuts, key repeat, terminals, and games behave identically to
native keyboard input. Compose mode activates via XKB `Multi_key`, XKB dead
keys, or a release-triggered `Shift+Alt` chord (configurable via
`engines.compose.trigger`).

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
| Engine implementation | [`src/`](src/) |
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

- **Worker executable** — runs out of process from the daemon over Engine Protocol v2.
- **Native pass-through idle mode** — plain Latin typing returns `NotHandled` so the host forwards native key events.
- **Zero-conflict triggers** — XKB `Multi_key`, XKB dead keys, and release-triggered `Shift+Alt` (configurable via `engines.compose.trigger` with live `ReloadConfig`).
- **Engine-owned picker & auto-commit** — terminal sequences auto-commit immediately, ambiguous prefixes and single-character searches paginate 9 per page with sequence hints, and digit continuations (`^1`, `_2`, `1/2`) never collide with index selection.

## License

MIT — see [`LICENSE`](LICENSE).
