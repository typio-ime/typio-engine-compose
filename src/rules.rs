/// A single static compose rule mapping an ASCII trigger sequence to a UTF-8 output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposeRule {
    pub seq: &'static str,
    pub output: &'static str,
    /// When `true`, this two-character diacritic rule also matches in reverse
    /// key order (e.g. `e'` matches `'e` -> `é`, `c,` matches `,c` -> `ç`),
    /// matching standard XCompose muscle memory.
    pub reversible: bool,
}

impl ComposeRule {
    const fn exact(seq: &'static str, output: &'static str) -> Self {
        Self {
            seq,
            output,
            reversible: false,
        }
    }

    const fn rev(seq: &'static str, output: &'static str) -> Self {
        Self {
            seq,
            output,
            reversible: true,
        }
    }

    fn matches_exact(&self, buffer: &str) -> bool {
        if self.seq == buffer {
            return true;
        }
        self.reversible && reverse_eq_pair(self.seq, buffer)
    }

    fn matches_prefix(&self, prefix: &str) -> bool {
        if self.seq.starts_with(prefix) {
            return true;
        }
        if !self.reversible {
            return false;
        }
        let mut p = prefix.chars();
        match (p.next(), p.next(), p.next()) {
            (Some(c0), None, None) => second_char(self.seq) == Some(c0),
            (Some(_), Some(_), None) => reverse_eq_pair(self.seq, prefix),
            _ => false,
        }
    }

    fn matches_strict_extension(&self, prefix: &str) -> bool {
        self.seq.len() > prefix.len() && self.seq.starts_with(prefix)
    }
}

fn second_char(seq: &str) -> Option<char> {
    let mut chars = seq.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(_), Some(second), None) => Some(second),
        _ => None,
    }
}

fn reverse_eq_pair(seq: &str, buffer: &str) -> bool {
    let mut s = seq.chars();
    let mut b = buffer.chars();
    match (s.next(), s.next(), s.next(), b.next(), b.next(), b.next()) {
        (Some(s0), Some(s1), None, Some(b0), Some(b1), None) => s0 == b1 && s1 == b0,
        _ => false,
    }
}

/// Result of looking up the current compose buffer against [`COMPOSE_RULES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookupOutcome {
    /// Unique exact match with no longer rule sharing this prefix — commit immediately.
    AutoCommit(&'static str),
    /// Candidate list to display (empty when no rule matches).
    Candidates(Vec<&'static ComposeRule>),
}

/// Mapping for a supported XKB dead key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadKey {
    /// Starter character inserted into the compose buffer to match [`COMPOSE_RULES`].
    pub starter: char,
    /// Standalone character committed when `Space` immediately follows the dead key.
    pub space_literal: &'static str,
}

/// Standard XKB dead keys mapped to their compose starter and standalone Space output.
pub fn dead_key(keysym: u32) -> Option<DeadKey> {
    match keysym {
        0xfe50 => Some(DeadKey {
            starter: '`',
            space_literal: "`",
        }), // XKB_KEY_dead_grave
        0xfe51 => Some(DeadKey {
            starter: '\'',
            space_literal: "'",
        }), // XKB_KEY_dead_acute
        0xfe52 => Some(DeadKey {
            starter: '^',
            space_literal: "^",
        }), // XKB_KEY_dead_circumflex
        0xfe53 => Some(DeadKey {
            starter: '~',
            space_literal: "~",
        }), // XKB_KEY_dead_tilde
        0xfe54 => Some(DeadKey {
            starter: '_',
            space_literal: "¯",
        }), // XKB_KEY_dead_macron
        0xfe57 => Some(DeadKey {
            starter: '"',
            space_literal: "\"",
        }), // XKB_KEY_dead_diaeresis
        0xfe58 => Some(DeadKey {
            starter: 'o',
            space_literal: "°",
        }), // XKB_KEY_dead_abovering
        0xfe5b => Some(DeadKey {
            starter: ',',
            space_literal: "¸",
        }), // XKB_KEY_dead_cedilla
        0xfe63 => Some(DeadKey {
            starter: '/',
            space_literal: "/",
        }), // XKB_KEY_dead_stroke
        _ => None,
    }
}

/// Maximum sequence length accepted before truncating runaway input.
pub const MAX_BUFFER_CHARS: usize = 4;

/// Static table of Latin diacritics, ligatures, typography, math, arrows,
/// fractions, superscripts/subscripts, and currency symbols.
pub const COMPOSE_RULES: &[ComposeRule] = &[
    // Acute accent (') — reversible with base letter
    ComposeRule::rev("'A", "Á"),
    ComposeRule::rev("'C", "Ć"),
    ComposeRule::rev("'E", "É"),
    ComposeRule::rev("'G", "Ǵ"),
    ComposeRule::rev("'I", "Í"),
    ComposeRule::rev("'L", "Ĺ"),
    ComposeRule::rev("'N", "Ń"),
    ComposeRule::rev("'O", "Ó"),
    ComposeRule::rev("'R", "Ŕ"),
    ComposeRule::rev("'S", "Ś"),
    ComposeRule::rev("'U", "Ú"),
    ComposeRule::rev("'Y", "Ý"),
    ComposeRule::rev("'Z", "Ź"),
    ComposeRule::rev("'a", "á"),
    ComposeRule::rev("'c", "ć"),
    ComposeRule::rev("'e", "é"),
    ComposeRule::rev("'g", "ǵ"),
    ComposeRule::rev("'i", "í"),
    ComposeRule::rev("'k", "ḱ"),
    ComposeRule::rev("'l", "ĺ"),
    ComposeRule::rev("'m", "ḿ"),
    ComposeRule::rev("'n", "ń"),
    ComposeRule::rev("'o", "ó"),
    ComposeRule::rev("'p", "ṕ"),
    ComposeRule::rev("'r", "ŕ"),
    ComposeRule::rev("'s", "ś"),
    ComposeRule::rev("'u", "ú"),
    ComposeRule::rev("'y", "ý"),
    ComposeRule::rev("'z", "ź"),
    ComposeRule::exact("''", "'"),
    // Grave accent (`) — reversible with base letter
    ComposeRule::rev("`A", "À"),
    ComposeRule::rev("`E", "È"),
    ComposeRule::rev("`I", "Ì"),
    ComposeRule::rev("`O", "Ò"),
    ComposeRule::rev("`U", "Ù"),
    ComposeRule::rev("`a", "à"),
    ComposeRule::rev("`e", "è"),
    ComposeRule::rev("`i", "ì"),
    ComposeRule::rev("`o", "ò"),
    ComposeRule::rev("`u", "ù"),
    ComposeRule::exact("``", "`"),
    // Circumflex (^) and superscripts
    ComposeRule::rev("^A", "Â"),
    ComposeRule::rev("^E", "Ê"),
    ComposeRule::rev("^I", "Î"),
    ComposeRule::rev("^O", "Ô"),
    ComposeRule::rev("^U", "Û"),
    ComposeRule::rev("^a", "â"),
    ComposeRule::rev("^e", "ê"),
    ComposeRule::rev("^i", "î"),
    ComposeRule::rev("^o", "ô"),
    ComposeRule::rev("^u", "û"),
    ComposeRule::exact("^^", "^"),
    ComposeRule::exact("^0", "⁰"),
    ComposeRule::exact("^1", "¹"),
    ComposeRule::exact("^2", "²"),
    ComposeRule::exact("^3", "³"),
    ComposeRule::exact("^4", "⁴"),
    ComposeRule::exact("^5", "⁵"),
    ComposeRule::exact("^6", "⁶"),
    ComposeRule::exact("^7", "⁷"),
    ComposeRule::exact("^8", "⁸"),
    ComposeRule::exact("^9", "⁹"),
    ComposeRule::exact("^+", "⁺"),
    ComposeRule::exact("^-", "⁻"),
    // Diaeresis / Umlaut (") — reversible with base letter
    ComposeRule::rev("\"A", "Ä"),
    ComposeRule::rev("\"E", "Ë"),
    ComposeRule::rev("\"I", "Ï"),
    ComposeRule::rev("\"O", "Ö"),
    ComposeRule::rev("\"U", "Ü"),
    ComposeRule::rev("\"Y", "Ÿ"),
    ComposeRule::rev("\"a", "ä"),
    ComposeRule::rev("\"e", "ë"),
    ComposeRule::rev("\"i", "ï"),
    ComposeRule::rev("\"o", "ö"),
    ComposeRule::rev("\"u", "ü"),
    ComposeRule::rev("\"y", "ÿ"),
    ComposeRule::exact("\"\"", "\""),
    // Tilde (~) — reversible with base letter
    ComposeRule::rev("~A", "Ã"),
    ComposeRule::rev("~N", "Ñ"),
    ComposeRule::rev("~O", "Õ"),
    ComposeRule::rev("~a", "ã"),
    ComposeRule::rev("~n", "ñ"),
    ComposeRule::rev("~o", "õ"),
    ComposeRule::exact("~~", "~"),
    ComposeRule::exact("~=", "≈"),
    // Cedilla (,) — reversible with base letter
    ComposeRule::rev(",C", "Ç"),
    ComposeRule::rev(",c", "ç"),
    ComposeRule::exact(",,", ","),
    // Ring (o) and degree
    ComposeRule::rev("oA", "Å"),
    ComposeRule::rev("oa", "å"),
    ComposeRule::exact("oo", "°"),
    // Stroke (/) — reversible with base letter
    ComposeRule::rev("/L", "Ł"),
    ComposeRule::rev("/O", "Ø"),
    ComposeRule::rev("/l", "ł"),
    ComposeRule::rev("/o", "ø"),
    // Ligatures and Nordic / German letters
    ComposeRule::exact("ss", "ß"),
    ComposeRule::exact("SS", "ẞ"),
    ComposeRule::exact("ae", "æ"),
    ComposeRule::exact("AE", "Æ"),
    ComposeRule::exact("oe", "œ"),
    ComposeRule::exact("OE", "Œ"),
    ComposeRule::exact("th", "þ"),
    ComposeRule::exact("TH", "Þ"),
    ComposeRule::exact("dh", "ð"),
    ComposeRule::exact("DH", "Ð"),
    // Punctuation and typography
    ComposeRule::exact("??", "¿"),
    ComposeRule::exact("!!", "¡"),
    ComposeRule::exact("<<", "«"),
    ComposeRule::exact(">>", "»"),
    ComposeRule::exact("--", "–"),
    ComposeRule::exact("---", "—"),
    ComposeRule::exact("..", "·"),
    ComposeRule::exact("...", "…"),
    // Math and arrows
    ComposeRule::exact("!=", "≠"),
    ComposeRule::exact("<=", "≤"),
    ComposeRule::exact(">=", "≥"),
    ComposeRule::exact("+-", "±"),
    ComposeRule::exact("-+", "∓"),
    ComposeRule::exact("==", "≡"),
    ComposeRule::exact("**", "×"),
    ComposeRule::exact(":-", "÷"),
    ComposeRule::exact("->", "→"),
    ComposeRule::exact("<-", "←"),
    ComposeRule::exact("=>", "⇒"),
    ComposeRule::exact("<>", "↔"),
    ComposeRule::exact("inf", "∞"),
    // Macrons and subscripts (_)
    ComposeRule::rev("_A", "Ā"),
    ComposeRule::rev("_E", "Ē"),
    ComposeRule::rev("_I", "Ī"),
    ComposeRule::rev("_O", "Ō"),
    ComposeRule::rev("_U", "Ū"),
    ComposeRule::rev("_a", "ā"),
    ComposeRule::rev("_e", "ē"),
    ComposeRule::rev("_i", "ī"),
    ComposeRule::rev("_o", "ō"),
    ComposeRule::rev("_u", "ū"),
    ComposeRule::exact("__", "_"),
    ComposeRule::exact("_0", "₀"),
    ComposeRule::exact("_1", "₁"),
    ComposeRule::exact("_2", "₂"),
    ComposeRule::exact("_3", "₃"),
    ComposeRule::exact("_4", "₄"),
    ComposeRule::exact("_5", "₅"),
    ComposeRule::exact("_6", "₆"),
    ComposeRule::exact("_7", "₇"),
    ComposeRule::exact("_8", "₈"),
    ComposeRule::exact("_9", "₉"),
    // Fractions
    ComposeRule::exact("1/2", "½"),
    ComposeRule::exact("1/4", "¼"),
    ComposeRule::exact("3/4", "¾"),
    // Currency and legal
    ComposeRule::exact("e=", "€"),
    ComposeRule::exact("L-", "£"),
    ComposeRule::exact("Y=", "¥"),
    ComposeRule::exact("c/", "¢"),
    ComposeRule::exact("(c)", "©"),
    ComposeRule::exact("(r)", "®"),
    ComposeRule::exact("tm", "™"),
    ComposeRule::exact("sec", "§"),
];

/// Returns `true` iff at least one rule matches `prefix` (forward or reversible).
pub fn has_prefix_match(prefix: &str) -> bool {
    !prefix.is_empty() && COMPOSE_RULES.iter().any(|rule| rule.matches_prefix(prefix))
}

/// Returns the rule matching `buffer` exactly (forward or reversible), if any.
pub fn lookup_exact(buffer: &str) -> Option<&'static ComposeRule> {
    COMPOSE_RULES.iter().find(|rule| rule.matches_exact(buffer))
}

/// Resolve `buffer` against [`COMPOSE_RULES`].
///
/// - Empty buffer yields an empty candidate list.
/// - Exact match (forward or reversible) with no longer rule sharing the prefix
///   yields [`LookupOutcome::AutoCommit`].
/// - A single character scans two-character rules in table order where either
///   position matches (putting common diacritics ahead of punctuation/currency
///   when browsing by base letter), then appends longer sequences starting with
///   that character, deduplicated by output.
/// - Longer buffers place any exact match first, followed by strict prefix
///   extensions (e.g. `--` shows `–` first and `—` for `---` second).
pub fn lookup(buffer: &str) -> LookupOutcome {
    if buffer.is_empty() {
        return LookupOutcome::Candidates(Vec::new());
    }

    let exact = COMPOSE_RULES.iter().find(|rule| rule.matches_exact(buffer));
    let has_longer = COMPOSE_RULES
        .iter()
        .any(|rule| rule.matches_strict_extension(buffer));

    if let Some(rule) = exact {
        if !has_longer {
            return LookupOutcome::AutoCommit(rule.output);
        }
    }

    let mut matches: Vec<&'static ComposeRule> = Vec::new();
    let mut push_unique = |rule: &'static ComposeRule| {
        if !matches
            .iter()
            .any(|existing| existing.output == rule.output)
        {
            matches.push(rule);
        }
    };

    if buffer.chars().count() == 1 {
        let ch = buffer.chars().next().unwrap();
        // Table order naturally places common diacritics ahead of punctuation
        // and currency symbols when searching by base letter (e.g. `a` -> á, à, â...).
        for rule in COMPOSE_RULES {
            let mut chars = rule.seq.chars();
            if let (Some(first), Some(second), None) = (chars.next(), chars.next(), chars.next()) {
                if first == ch || second == ch {
                    push_unique(rule);
                }
            }
        }
        for rule in COMPOSE_RULES {
            if rule.seq.starts_with(ch) {
                push_unique(rule);
            }
        }
        return LookupOutcome::Candidates(matches);
    }

    if let Some(rule) = exact {
        push_unique(rule);
    }

    for rule in COMPOSE_RULES {
        if rule.matches_strict_extension(buffer) {
            push_unique(rule);
        }
    }

    LookupOutcome::Candidates(matches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn static_rules_have_no_forward_or_reverse_collisions() {
        let mut seen: HashSet<String> = HashSet::new();
        for rule in COMPOSE_RULES {
            assert!(!rule.seq.is_empty(), "empty compose sequence");
            assert!(!rule.output.is_empty(), "empty compose output");
            assert!(
                rule.seq.chars().count() <= MAX_BUFFER_CHARS,
                "sequence '{}' exceeds MAX_BUFFER_CHARS",
                rule.seq
            );
            assert!(
                seen.insert(rule.seq.to_string()),
                "duplicate forward sequence '{}'",
                rule.seq
            );
            if rule.reversible {
                let chars: Vec<char> = rule.seq.chars().collect();
                assert_eq!(
                    chars.len(),
                    2,
                    "reversible rule '{}' must be two characters",
                    rule.seq
                );
                assert_ne!(
                    chars[0], chars[1],
                    "reversible rule '{}' has identical characters",
                    rule.seq
                );
                let reversed: String = [chars[1], chars[0]].into_iter().collect();
                assert!(
                    seen.insert(reversed.clone()),
                    "reverse sequence '{}' of '{}' collides with another rule",
                    reversed,
                    rule.seq
                );
            }
        }
    }

    #[test]
    fn exact_terminal_sequences_auto_commit() {
        assert_eq!(lookup("'e"), LookupOutcome::AutoCommit("é"));
        assert_eq!(lookup("^1"), LookupOutcome::AutoCommit("¹"));
        assert_eq!(lookup("---"), LookupOutcome::AutoCommit("—"));
        assert_eq!(lookup("1/2"), LookupOutcome::AutoCommit("½"));
        assert_eq!(lookup("_a"), LookupOutcome::AutoCommit("ā"));
    }

    #[test]
    fn reverse_diacritic_sequences_auto_commit() {
        assert_eq!(lookup("e'"), LookupOutcome::AutoCommit("é"));
        assert_eq!(lookup("a`"), LookupOutcome::AutoCommit("à"));
        assert_eq!(lookup("e^"), LookupOutcome::AutoCommit("ê"));
        assert_eq!(lookup("u\""), LookupOutcome::AutoCommit("ü"));
        assert_eq!(lookup("n~"), LookupOutcome::AutoCommit("ñ"));
        assert_eq!(lookup("c,"), LookupOutcome::AutoCommit("ç"));
        assert_eq!(lookup("ao"), LookupOutcome::AutoCommit("å"));
        assert_eq!(lookup("o/"), LookupOutcome::AutoCommit("ø"));
        assert_eq!(lookup("a_"), LookupOutcome::AutoCommit("ā"));
    }

    #[test]
    fn exact_sequence_with_longer_extension_shows_both() {
        let LookupOutcome::Candidates(cands) = lookup("--") else {
            panic!("expected candidates for '--'");
        };
        assert_eq!(cands[0].output, "–");
        assert!(cands.iter().any(|r| r.seq == "---" && r.output == "—"));
    }

    #[test]
    fn single_char_lookup_finds_accented_variants_deduped() {
        let LookupOutcome::Candidates(cands) = lookup("a") else {
            panic!("expected candidates for 'a'");
        };
        let outputs: Vec<&str> = cands.iter().map(|r| r.output).collect();
        for expected in ["á", "à", "â", "ä", "ã", "å", "æ", "ā"] {
            assert!(
                outputs.contains(&expected),
                "missing {expected} in {outputs:?}"
            );
        }
        let unique: HashSet<&str> = outputs.iter().copied().collect();
        assert_eq!(unique.len(), outputs.len(), "duplicate candidate outputs");
    }

    #[test]
    fn dead_key_mappings_cover_standard_xkb_dead_keys() {
        assert_eq!(
            dead_key(0xfe50).map(|d| (d.starter, d.space_literal)),
            Some(('`', "`"))
        );
        assert_eq!(
            dead_key(0xfe51).map(|d| (d.starter, d.space_literal)),
            Some(('\'', "'"))
        );
        assert_eq!(
            dead_key(0xfe52).map(|d| (d.starter, d.space_literal)),
            Some(('^', "^"))
        );
        assert_eq!(
            dead_key(0xfe53).map(|d| (d.starter, d.space_literal)),
            Some(('~', "~"))
        );
        assert_eq!(
            dead_key(0xfe54).map(|d| (d.starter, d.space_literal)),
            Some(('_', "¯"))
        );
        assert_eq!(
            dead_key(0xfe57).map(|d| (d.starter, d.space_literal)),
            Some(('"', "\""))
        );
        assert_eq!(
            dead_key(0xfe58).map(|d| (d.starter, d.space_literal)),
            Some(('o', "°"))
        );
        assert_eq!(
            dead_key(0xfe5b).map(|d| (d.starter, d.space_literal)),
            Some((',', "¸"))
        );
        assert_eq!(
            dead_key(0xfe63).map(|d| (d.starter, d.space_literal)),
            Some(('/', "/"))
        );
        assert_eq!(dead_key(b'a' as u32), None);
    }
}
