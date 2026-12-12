# Engine Icons

`typio-engine-compose` provides a single symbolic icon asset that **must be installed separately** by the packager or system administrator. Cargo does not copy data files; the icon is shipped as a source asset only.

## Icon name

The engine reports:

```
typio-engine-compose
```

via the manifest’s `icon` field. The host resolves this name against the current icon theme.

## Source asset

| File | Path | Purpose |
|------|------|---------|
| Symbolic SVG | [`data/icons/hicolor/symbolic/apps/typio-engine-compose-symbolic.svg`](../../data/icons/hicolor/symbolic/apps/typio-engine-compose-symbolic.svg) | Adaptive monochrome icon for symbolic/icon-only themes. |

## Installation paths

### System-wide (packaged)

```text
/usr/share/icons/hicolor/
└── symbolic/apps/
    └── typio-engine-compose-symbolic.svg
```

### Bundled (next to the manifest)

```text
share/typio/engines/
├── typio-engine-compose.toml
└── icons/
    └── hicolor/
        └── symbolic/
            └── apps/
                └── typio-engine-compose-symbolic.svg
```

The host scans `<engine-dir>/icons/` and exposes it through the tray’s `IconThemePath`, so panels can resolve the symbolic icon automatically.

## See also

- [Typio engine discovery](https://github.com/typio-ime/typio/blob/main/docs/reference/engine-discovery.md)
