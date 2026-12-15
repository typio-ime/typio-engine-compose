# Compose Sequences

These sequences are available in compose mode (`Multi_key`, XKB dead keys, or `Shift+Alt`). Terminal exact sequences commit automatically; two-character diacritic rules (accent + letter) work in either order (e.g. `'` + `e` or `e` + `'` → `é`, `,` + `c` or `c` + `,` → `ç`); sequences with a longer extension (`--` / `---`, `..` / `...`) show both matches so you can press `Space` or keep typing.

## Acute accent — `'` (`dead_acute`)

| Keys | Result | Unicode |
|------|--------|---------|
| `'` `A` / `a` | Á / á | U+00C1 / U+00E1 |
| `'` `C` / `c` | Ć / ć | U+0106 / U+0107 |
| `'` `E` / `e` | É / é | U+00C9 / U+00E9 |
| `'` `G` / `g` | Ǵ / ǵ | U+01F4 / U+01F5 |
| `'` `I` / `i` | Í / í | U+00CD / U+00ED |
| `'` `k` | ḱ | U+1E31 |
| `'` `L` / `l` | Ĺ / ĺ | U+0139 / U+013A |
| `'` `m` | ḿ | U+1E3F |
| `'` `N` / `n` | Ń / ń | U+0143 / U+0144 |
| `'` `O` / `o` | Ó / ó | U+00D3 / U+00F3 |
| `'` `p` | ṕ | U+1E55 |
| `'` `R` / `r` | Ŕ / ŕ | U+0154 / U+0155 |
| `'` `S` / `s` | Ś / ś | U+015A / U+015B |
| `'` `U` / `u` | Ú / ú | U+00DA / U+00FA |
| `'` `Y` / `y` | Ý / ý | U+00DD / U+00FD |
| `'` `Z` / `z` | Ź / ź | U+0179 / U+017A |
| `'` `'` | ' | U+0027 |

## Grave accent — `` ` `` (`dead_grave`)

| Keys | Result | Unicode |
|------|--------|---------|
| `` ` `` `A` / `a` | À / à | U+00C0 / U+00E0 |
| `` ` `` `E` / `e` | È / è | U+00C8 / U+00E8 |
| `` ` `` `I` / `i` | Ì / ì | U+00CC / U+00EC |
| `` ` `` `O` / `o` | Ò / ò | U+00D2 / U+00F2 |
| `` ` `` `U` / `u` | Ù / ù | U+00D9 / U+00F9 |
| `` ` `` `` ` `` | ` | U+0060 |

## Circumflex and superscripts — `^` (`dead_circumflex`)

| Keys | Result | Unicode |
|------|--------|---------|
| `^` `A` / `a` | Â / â | U+00C2 / U+00E2 |
| `^` `E` / `e` | Ê / ê | U+00CA / U+00EA |
| `^` `I` / `i` | Î / î | U+00CE / U+00EE |
| `^` `O` / `o` | Ô / ô | U+00D4 / U+00F4 |
| `^` `U` / `u` | Û / û | U+00DB / U+00FB |
| `^` `^` | ^ | U+005E |
| `^` `0`..`9` | ⁰..⁹ | U+2070..U+2079 (¹²³ U+00B9/B2/B3) |
| `^` `+` / `-` | ⁺ / ⁻ | U+207A / U+207B |

## Diaeresis / Umlaut — `"` (`dead_diaeresis`)

| Keys | Result | Unicode |
|------|--------|---------|
| `"` `A` / `a` | Ä / ä | U+00C4 / U+00E4 |
| `"` `E` / `e` | Ë / ë | U+00CB / U+00EB |
| `"` `I` / `i` | Ï / ï | U+00CF / U+00EF |
| `"` `O` / `o` | Ö / ö | U+00D6 / U+00F6 |
| `"` `U` / `u` | Ü / ü | U+00DC / U+00FC |
| `"` `Y` / `y` | Ÿ / ÿ | U+0178 / U+00FF |
| `"` `"` | " | U+0022 |

## Tilde — `~` (`dead_tilde`)

| Keys | Result | Unicode |
|------|--------|---------|
| `~` `A` / `a` | Ã / ã | U+00C3 / U+00E3 |
| `~` `N` / `n` | Ñ / ñ | U+00D1 / U+00F1 |
| `~` `O` / `o` | Õ / õ | U+00D5 / U+00F5 |
| `~` `~` | ~ | U+007E |
| `~` `=` | ≈ | U+2248 |

## Cedilla, Ring, Stroke, and Macron

| Keys | Result | Unicode |
|------|--------|---------|
| `,` `C` / `c` | Ç / ç | U+00C7 / U+00E7 |
| `,` `,` | , | U+002C |
| `o` `A` / `a` | Å / å | U+00C5 / U+00E5 |
| `o` `o` | ° | U+00B0 |
| `/` `L` / `l` | Ł / ł | U+0141 / U+0142 |
| `/` `O` / `o` | Ø / ø | U+00D8 / U+00F8 |
| `_` `A` / `a`, `E` / `e`, `I` / `i`, `O` / `o`, `U` / `u` | Ā / ā, Ē / ē, Ī / ī, Ō / ō, Ū / ū | U+0100..U+016B |
| `_` `_` | _ | U+005F |
| `_` `0`..`9` | ₀..₉ | U+2080..U+2089 |

## Ligatures and Nordic / German Letters

| Keys | Result | Unicode |
|------|--------|---------|
| `s` `s` / `S` `S` | ß / ẞ | U+00DF / U+1E9E |
| `a` `e` / `A` `E` | æ / Æ | U+00E6 / U+00C6 |
| `o` `e` / `O` `E` | œ / Œ | U+0153 / U+0152 |
| `t` `h` / `T` `H` | þ / Þ | U+00FE / U+00DE |
| `d` `h` / `D` `H` | ð / Ð | U+00F0 / U+00D0 |

## Punctuation, Math, Arrows, Fractions, and Currency

| Keys | Result | Unicode |
|------|--------|---------|
| `?` `?` / `!` `!` | ¿ / ¡ | U+00BF / U+00A1 |
| `<` `<` / `>` `>` | « / » | U+00AB / U+00BB |
| `-` `-` / `-` `-` `-` | – / — | U+2013 / U+2014 |
| `.` `.` / `.` `.` `.` | · / … | U+00B7 / U+2026 |
| `!` `=` / `<` `=` / `>` `=` | ≠ / ≤ / ≥ | U+2260 / U+2264 / U+2265 |
| `+` `-` / `-` `+` / `=` `=` | ± / ∓ / ≡ | U+00B1 / U+2213 / U+2261 |
| `*` `*` / `:` `-` / `i` `n` `f` | × / ÷ / ∞ | U+00D7 / U+00F7 / U+221E |
| `-` `>` / `<` `-` / `=` `>` / `<` `>` | → / ← / ⇒ / ↔ | U+2192 / U+2190 / U+21D2 / U+2194 |
| `1` `/` `2`, `1` `/` `4`, `3` `/` `4` | ½, ¼, ¾ | U+00BD, U+00BC, U+00BE |
| `e` `=`, `L` `-`, `Y` `=`, `c` `/` | €, £, ¥, ¢ | U+20AC, U+00A3, U+00A5, U+00A2 |
| `(` `c` `)`, `(` `r` `)`, `t` `m`, `s` `e` `c` | ©, ®, ™, § | U+00A9, U+00AE, U+2122, U+00A7 |
