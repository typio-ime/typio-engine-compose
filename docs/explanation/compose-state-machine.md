# Compose State Machine

`typio-engine-compose` is a pass-through Latin keyboard engine with an on-demand compose picker. This page explains the per-context state machine and design boundaries.

## States

Each input context (`context_id`) independently sits in one of two states:

| State | Mode ID | Behavior |
|-------|---------|----------|
| Idle (Latin) | `latin` (`Abc`) | Every ordinary key returns `KeyResult::NotHandled`, letting the host forward native keyboard events (preserving app shortcuts, key repeat, terminals, and games). |
| Composing | `compose` (`Cmp`) | Keys build a compose sequence in preedit (`·` when empty), auto-committing terminal matches or presenting paginated candidates. |

## Triggers

When `engines.compose.trigger` is not `"disabled"`:

1. **XKB `Multi_key`** (`0xff20`): toggles compose mode on press (ignoring key repeat).
2. **XKB Dead Keys** (`dead_grave`, `dead_acute`, `dead_circumflex`, `dead_tilde`, `dead_macron`, `dead_diaeresis`, `dead_abovering`, `dead_cedilla`, `dead_stroke`): enter compose mode with the corresponding starter character seeded. Pressing `Space` right after a dead key commits its standalone character (e.g. `'` for `dead_acute`, `°` for `dead_abovering`, `¯` for `dead_macron`, `¸` for `dead_cedilla`).
3. **Release-triggered `Shift+Alt`** (when `trigger = "shift+alt"`): order-independent (`Shift`→`Alt` or `Alt`→`Shift`). Modifier keys themselves always return `NotHandled`. Any intervening non-`Shift`/`Alt` key or foreign modifier (`Ctrl`/`Super`) taints the gesture so chords such as `Shift+Alt+F` never fire.

## Lookup, Auto-Commit, and Disambiguation

- **Single character**: scans the curated static table in table order so common diacritics appear first when searching by base letter (`a` → `á`, `à`, `â`, `ä`, `ã`, `å`, `æ`, `ā`), deduplicated by output, followed by 3-character sequences sharing the starter.
- **Terminal exact match**: when the buffer exactly matches a rule and no longer rule shares that prefix (e.g. `'e` → `é`, `^1` → `¹`, `---` → `—`, `1/2` → `½`), the engine commits immediately and emits `Clear`.
- **Ambiguous exact match**: when a longer rule shares the prefix (e.g. `--` → `–` vs `---` → `—`), the exact match is placed first and extensions follow so the user can either press `Space` or keep typing.
- **Digit keys `1`–`9`**: if `buffer + digit` is a prefix of any rule (e.g. `^1`, `_2`, `1/2`), the digit extends the sequence; otherwise it picks candidate 1–9 on the current page.

## Engine-Owned Selection and Paging

The engine sets `host_managed_selection = 0` and owns navigation, 9-item pagination (`page`, `has_prev`, `has_next`), raw `Enter` commit, and digit disambiguation as a single source of truth. `Request::CommitCandidate` remains implemented using `page * 9 + index` for pointer selection on the candidate panel, emitting both `Commit` and `Clear`.

## Lifecycle and Cleanup

- `FocusOut(ctx)` and `Reset(ctx)` clear compose state and swallowed-press tracking for `ctx`, emitting `Clear` when active.
- `Deactivate` clears all contexts and resets the chord detector.
- Blocking shortcuts (`Ctrl`/`Alt`/`Super` + key) pressed while composing cancel compose cleanly (`Clear`) and return `NotHandled` so the shortcut reaches the application.
- Swallowed press keycodes are tracked per context so the matching key release after an auto-commit or cancel is consumed symmetrically.

## See also

- [ADR-0003](../adr/0003-passthrough-idle-and-engine-owned-compose.md) — rationale for pass-through idle mode, release-triggered chords, and engine-owned selection.
