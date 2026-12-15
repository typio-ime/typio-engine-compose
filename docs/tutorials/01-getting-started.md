# Getting Started with typio-engine-compose

1. Follow the [build instructions](../../README.md) in a fresh checkout.
2. Run `typio-engine-check ./typio-engine-compose.toml` from the checkout. Protocol and resource checks should pass (the plain-ASCII check emits a warning because idle mode passes keys through natively).
3. Start Typio with `--engine-dir "$PWD"` and select the Compose keyboard.
4. Tap and release `Shift+Alt` (or press XKB `Multi_key`) in a text field, then type `'` followed by `a` (or `a` followed by `'`) — `á` commits automatically.
