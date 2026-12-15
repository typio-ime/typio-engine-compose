# How to Use Compose Mode

In idle mode `typio-engine-compose` passes every key through natively. Enter compose mode whenever you need accented Latin letters, dashes, arrows, fractions, superscripts, subscripts, or currency symbols.

## Trigger compose mode

Use any of the following triggers (depending on `engines.compose.trigger`):

- **Tap and release `Shift+Alt`** (either order; default mode `"shift+alt"`). Holding a third key (such as `Shift+Alt+F`) taints the gesture so application shortcuts are never intercepted.
- **Press XKB `Multi_key`** (Compose key) — works in both `"shift+alt"` and `"multi_key"` modes.
- **Press an XKB dead key** (e.g. `dead_acute`, `dead_grave`, `dead_circumflex`, `dead_diaeresis`, `dead_tilde`, `dead_macron`, `dead_cedilla`, `dead_abovering`, `dead_stroke`) — immediately seeds the compose buffer.

## Compose and commit

1. Focus a text field and trigger compose mode. A `·` preedit marker appears.
2. Type a complete sequence such as `'` followed by `e` → `é` commits automatically and compose mode exits.
3. Or type a single base character (such as `a`) to browse matching variants (`á`, `à`, `â`, `ä`, `ã`, `å`, `æ`, `ā`) with their trigger sequences shown as comments, then pick with `1`–`9`, arrow keys + `Space`, or click.
4. For sequences that have a longer extension (such as `--` → `–` and `---` → `—`), press `Space` to commit the shorter match or keep typing to auto-commit the longer one.

## Keys in compose mode

| Key | Action |
|-----|--------|
| `Up` / `Left` / `Shift+Tab` | Previous candidate (crosses to previous page at page start) |
| `Down` / `Right` / `Tab` | Next candidate (crosses to next page at page end) |
| `PageUp` / `PageDown` | Previous / next page (9 candidates per page) |
| `Home` / `End` | First / last candidate on the current page |
| `Space` | Commit the highlighted candidate (or literal symbol immediately after a dead key; or raw buffer when no candidates exist) |
| `Enter` / `KP_Enter` | Commit the raw preedit buffer as-is (or cancel when empty) |
| `1`–`9` | Continue a numeric compose sequence (e.g. `^1` → `¹`, `_2` → `₂`, `1/2` → `½`) when one matches; otherwise commit candidate 1–9 on the current page |
| `Backspace` | Delete last buffer character; exits when empty (or immediately on a single dead-key starter) |
| `Escape` | Cancel and close compose mode |
| `Ctrl`/`Alt`/`Super` + key | Cancel compose mode and pass the shortcut through to the application |

## Configure or disable the trigger

Set `engines.compose.trigger` in `core.toml` (see [Configuration keys](../reference/config-keys.md)):

```toml
[engines.compose]
trigger = "multi_key" # or "shift+alt" (default) or "disabled"
```

## See also

- [Compose sequences reference](../reference/compose-sequences.md) — full table of supported combinations.
- [Compose state machine](../explanation/compose-state-machine.md) — how pass-through, triggers, auto-commit, and paging work.
