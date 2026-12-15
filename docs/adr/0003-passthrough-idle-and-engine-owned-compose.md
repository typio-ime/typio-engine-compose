# ADR-0003: Pass-Through Idle Mode, Release-Triggered Chords, and Engine-Owned Compose Selection

## Status

Accepted (amends [ADR-0002](0002-static-compose-table.md) to support 2- and 3-character static rules)

## Context

With Typio retiring layout-only languages (`keyboard = "none"`), `typio-engine-compose`
serves as a primary daily-driver Latin keyboard engine alongside CJK engines such as
Rime. The earlier MVP implementation had several structural defects for production use:

1. Idle printable keys were consumed and committed via `text-input-v3` (`Handled` +
   `Commit`), breaking native key events, key repeat, games, terminals, and single-key
   application shortcuts.
2. `Shift+Alt` fired immediately on `Alt` press (and only in `Shift`→`Alt` order),
   hijacking every `Shift+Alt+<key>` application shortcut.
3. Delegating `HOST_SEL_ALL` to the host caused `Enter` (raw commit) to leak straight to
   applications and prevented numeric compose sequences (`^1`, `^2`, `^3`) from ever
   being typed because the host intercepted digits for index picking.
4. `FocusOut`, `Deactivate`, and `Cancel` did not clear compose state, and
   `CommitCandidate` omitted `Clear`, leaving stale candidate UI.
5. Candidate lists had no pagination and no configuration schema.

## Decision

Rebuild the engine cleanly around four invariants:

1. **Idle mode is pure pass-through (`KeyResult::NotHandled`).** Plain Latin typing
   never synthesizes `Commit`; the host forwards native key events through the virtual
   keyboard.
2. **Standard, non-conflicting compose triggers.** Support XKB `Multi_key`, standard
   XKB dead keys, and an order-independent, release-triggered `Shift+Alt` detector that
   never consumes modifier keys and taints on any intervening key or foreign modifier.
   Expose a single `engines.compose.trigger` config key (`"shift+alt"`, `"multi_key"`,
   `"disabled"`) with live `ReloadConfig`.
3. **Engine-owned selection, pagination, and auto-commit.** Set
   `host_managed_selection = 0` so the engine is the single source of truth for 9-item
   paging, candidate navigation, raw `Enter` commit, and digit disambiguation (rule
   continuations win over index picks). Terminal exact sequences auto-commit
   immediately; `CommitCandidate` remains supported with page-offset mapping for
   pointer clicks.
4. **Complete per-context lifecycle hygiene.** Isolate state by `context_id`, always
   pair `Commit` with `Clear`, reset on `FocusOut`/`Reset`/`Deactivate`/blocking
   shortcuts, and symmetrically consume releases for swallowed presses.

## Rejected Alternatives

- **Keep `Commit` for idle ASCII keys.** Rejected: breaks native key-event consumers
  and application-native repeat while adding unnecessary IPC commit transactions.
- **Embed a full X11 `~/.XCompose` parser.** Rejected: requires expanding Landlock
  sandbox read permissions and maintaining a large legacy X11 DSL parser for marginal
  gain; a curated static table with 2- and 3-character rules plus XKB dead keys covers
  everyday Latin and technical typing with minimal complexity.
- **Keep `host_managed_selection` enabled for `compose`.** Rejected: the host cannot
  know whether a digit continues a compose rule (`^1`) or picks an index, and `compose`
  lookup latency is sub-millisecond so host-side navigation provides no benefit over
  single-source-of-truth engine ownership.

## Consequences

- **Positive**: Native Latin typing compatibility matches ungrabbed keyboard behavior;
  application shortcuts (`Shift+Alt+F`, `Ctrl+C`, etc.) never collide; terminal compose
  sequences require zero extra confirmation keys; multi-page candidate lists and
  numeric rules work reliably.
- **Negative**: `typio-engine-check`'s plain-ASCII probe emits a non-fatal warning
  (`engine legally declined a plain ASCII key`), which is expected and documented by
  the protocol contract for pass-through engines.
