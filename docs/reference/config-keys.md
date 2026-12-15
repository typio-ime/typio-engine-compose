# Configuration Keys

The engine reads its settings from `[engines.compose]` in `<config_dir>/core.toml` on `Initialize` and `ReloadConfig`, and publishes this schema during `EngineHello`.

| Key | Type | Default | Allowed Values | Description |
|-----|------|---------|----------------|-------------|
| `engines.compose.trigger` | `string` | `"shift+alt"` | `"shift+alt"`, `"multi_key"`, `"disabled"` | Controls how compose mode is triggered. `"shift+alt"` enables XKB `Multi_key`, XKB dead keys, and release-triggered `Shift+Alt`. `"multi_key"` enables only `Multi_key` and XKB dead keys. `"disabled"` passes every key through without entering compose mode. |

## Notes

- Invalid values fail `Initialize` / `ReloadConfig` with an error; on `ReloadConfig` failure the previously active configuration stays in effect.
- Switching to `"disabled"` via `ReloadConfig` cancels any in-flight compose session and emits `Clear`.
- Unknown keys in `core.toml` are ignored.
