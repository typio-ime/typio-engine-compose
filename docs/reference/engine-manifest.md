# Engine Manifest

| Item | Value |
|------|-------|
| Manifest file | `typio-engine-compose.toml` |
| Protocol | `typio-engine-protocol` |
| Engine command | `typio-engine-compose` |
| Engine name | `compose` |
| Engine type | `keyboard` |
| Required capabilities | `preedit`, `candidates` |
| Optional capabilities | None |

| Transport | Engine Protocol v2, private fd 3 |
| Language | `en` |
| Modes | `latin` (`Abc`, idle pass-through), `compose` (`Cmp`, active compose session) |
| Config schema | `engines.compose.trigger` |
| Wire format | [Engine Protocol reference](https://github.com/typio-ime/typio/blob/main/docs/reference/engine-protocol.md) |
