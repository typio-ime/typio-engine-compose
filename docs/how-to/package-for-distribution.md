# How to Package the Engine for Distribution

## Build a Release Worker

```bash
cargo build --release
```

## Install the Worker

```bash
install -Dm755 target/release/typio-engine-compose \
  <prefix>/<libexecdir>/typio/engines/typio-engine-compose
```

## Install the Manifest

```bash
install -Dm644 /dev/stdin \
  <prefix>/<datadir>/typio/engines/typio-engine-compose.toml <<'EOF'
name = "compose"
type = "keyboard"
display_name = "Compose"
description = "Latin keyboard engine with Shift+Alt compose picker."
author = "Typio"
icon = "typio-engine-compose"
language = "und"
command = "<prefix>/<libexecdir>/typio/engines/typio-engine-compose"
args = []
required = ["preedit", "candidates"]
optional = []
EOF
```

## Install the Icon

```bash
install -Dm644 data/icons/hicolor/symbolic/apps/typio-engine-compose-symbolic.svg \
  <prefix>/share/icons/hicolor/symbolic/apps/typio-engine-compose-symbolic.svg
```

## Installed Layout

```text
<prefix>/
├── <libexecdir>/
│   └── typio/
│       └── engines/
│           └── typio-engine-compose
└── share/
    ├── typio/
    │   └── engines/
    │       └── typio-engine-compose.toml
    └── icons/
        └── hicolor/
            └── symbolic/
                └── apps/
                    └── typio-engine-compose-symbolic.svg
```

## Verification

```bash
<prefix>/<libexecdir>/typio/engines/typio-engine-compose <<'EOF'
availability
shutdown
EOF
```

```text
AVAILABILITY	READY
END
```

## See Also

- [Engine manifest](../reference/engine-manifest.md)
