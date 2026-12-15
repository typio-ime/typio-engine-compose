use std::collections::{BTreeSet, HashMap};

use typio_engine_protocol::{
    Availability, Candidate, Composition, KeyEvent, KeyResult, KeyState, Mode, ModeSalience,
    PreeditFormat, PreeditSegment, Reply, ReplyRecord, Request, MOD_ALT, MOD_CTRL, MOD_SHIFT,
    MOD_SUPER,
};

use crate::chord::{ShiftAltChord, KEY_ALT_L, KEY_ALT_R, KEY_SHIFT_L, KEY_SHIFT_R};
use crate::config::ComposeConfig;
use crate::rules::{self, ComposeRule, LookupOutcome, MAX_BUFFER_CHARS};

pub const PAGE_SIZE: usize = 9;

const KEY_BACKSPACE: u32 = 0xff08;
const KEY_TAB: u32 = 0xff09;
const KEY_ISO_LEFT_TAB: u32 = 0xfe20;
const KEY_RETURN: u32 = 0xff0d;
const KEY_KP_ENTER: u32 = 0xff8d;
const KEY_ESCAPE: u32 = 0xff1b;
const KEY_SPACE: u32 = 0x0020;
const KEY_MULTI_KEY: u32 = 0xff20;

const KEY_HOME: u32 = 0xff50;
const KEY_LEFT: u32 = 0xff51;
const KEY_UP: u32 = 0xff52;
const KEY_RIGHT: u32 = 0xff53;
const KEY_DOWN: u32 = 0xff54;
const KEY_PAGE_UP: u32 = 0xff55;
const KEY_PAGE_DOWN: u32 = 0xff56;
const KEY_END: u32 = 0xff57;

const KEY_CONTROL_L: u32 = 0xffe3;
const KEY_CONTROL_R: u32 = 0xffe4;
const KEY_CAPS_LOCK: u32 = 0xffe5;
const KEY_SUPER_L: u32 = 0xffeb;
const KEY_SUPER_R: u32 = 0xffec;
const KEY_NUM_LOCK: u32 = 0xff7f;

#[derive(Default)]
struct ContextState {
    composing: bool,
    dead_key_literal: Option<&'static str>,
    buffer: String,
    candidates: Vec<&'static ComposeRule>,
    page: usize,
    selected: usize,
    swallowed_presses: BTreeSet<u32>,
}

impl ContextState {
    fn enter_compose(&mut self, dead_key_literal: Option<&'static str>) {
        self.composing = true;
        self.dead_key_literal = dead_key_literal;
        self.buffer.clear();
        self.candidates.clear();
        self.page = 0;
        self.selected = 0;
    }

    fn exit_compose(&mut self) -> bool {
        let was_active = self.composing;
        self.composing = false;
        self.dead_key_literal = None;
        self.buffer.clear();
        self.candidates.clear();
        self.page = 0;
        self.selected = 0;
        was_active
    }

    fn page_count(&self) -> usize {
        if self.candidates.is_empty() {
            0
        } else {
            self.candidates.len().div_ceil(PAGE_SIZE)
        }
    }

    fn current_page_slice(&self) -> &[&'static ComposeRule] {
        let start = self.page * PAGE_SIZE;
        if start >= self.candidates.len() {
            return &[];
        }
        let end = (start + PAGE_SIZE).min(self.candidates.len());
        &self.candidates[start..end]
    }

    fn selected_rule(&self) -> Option<&'static ComposeRule> {
        self.current_page_slice().get(self.selected).copied()
    }

    fn clamp_selection(&mut self) {
        let pages = self.page_count();
        if pages == 0 {
            self.page = 0;
            self.selected = 0;
            return;
        }
        if self.page >= pages {
            self.page = pages - 1;
        }
        let len = self.current_page_slice().len();
        if self.selected >= len {
            self.selected = len.saturating_sub(1);
        }
    }

    fn push_composition(&self, records: &mut Vec<ReplyRecord>) {
        let preedit_text = if self.buffer.is_empty() {
            "·".to_string()
        } else {
            self.buffer.clone()
        };
        let cursor_pos = preedit_text.chars().count() as i32;
        let segments = vec![PreeditSegment {
            text: preedit_text,
            format: PreeditFormat::Underline,
        }];

        let page_items = self.current_page_slice();
        let candidates = page_items
            .iter()
            .map(|rule| Candidate {
                text: rule.output.to_string(),
                comment: Some(rule.seq.to_string()),
                label: None,
            })
            .collect::<Vec<_>>();
        let selected = if candidates.is_empty() {
            -1
        } else {
            self.selected as i32
        };
        let has_prev = self.page > 0;
        let has_next = (self.page + 1) * PAGE_SIZE < self.candidates.len();

        records.push(ReplyRecord::Composition(Composition {
            segments,
            cursor_pos,
            candidates,
            page: self.page as i32,
            page_size: PAGE_SIZE as i32,
            total: self.candidates.len() as i32,
            selected,
            has_prev,
            has_next,
            // Engine owns navigation, paging, digit disambiguation, and raw
            // commit as a single source of truth; CommitCandidate still serves
            // direct pointer/external selection.
            host_managed_selection: 0,
        }));
    }
}

/// Core stateful compose engine driven by the Engine Protocol loop.
pub struct ComposeEngine {
    config_dir: String,
    config: ComposeConfig,
    availability: Availability,
    chord: ShiftAltChord,
    contexts: HashMap<u64, ContextState>,
}

impl ComposeEngine {
    pub fn new(config_dir: String) -> Self {
        Self {
            config_dir,
            config: ComposeConfig::default(),
            availability: Availability::Uninitialized,
            chord: ShiftAltChord::default(),
            contexts: HashMap::new(),
        }
    }

    #[cfg(test)]
    pub fn with_config(config: ComposeConfig) -> Self {
        Self {
            config_dir: String::new(),
            config,
            availability: Availability::Ready,
            chord: ShiftAltChord::default(),
            contexts: HashMap::new(),
        }
    }

    pub fn handle_request(&mut self, request: Request) -> Reply {
        let mut records = Vec::new();
        let mut emit_mode_for: Option<u64> = None;

        match request {
            Request::Initialize => match ComposeConfig::load_from_dir(&self.config_dir) {
                Ok(config) => {
                    self.config = config;
                    self.availability = Availability::Ready;
                    records.push(ReplyRecord::Ok);
                }
                Err(error) => {
                    self.availability = Availability::Failed;
                    records.push(ReplyRecord::Error(error));
                }
            },
            Request::ReloadConfig => match ComposeConfig::load_from_dir(&self.config_dir) {
                Ok(config) => {
                    self.config = config;
                    if !self.config.trigger.allows_compose() {
                        self.clear_all_contexts(&mut records);
                    }
                    self.chord.reset();
                    records.push(ReplyRecord::Ok);
                }
                Err(error) => {
                    records.push(ReplyRecord::Error(error));
                }
            },
            Request::Deactivate => {
                self.chord.reset();
                self.clear_all_contexts(&mut records);
                records.push(ReplyRecord::Ok);
            }
            Request::FocusIn(ctx_id) => {
                self.chord.reset();
                records.push(ReplyRecord::Ok);
                emit_mode_for = Some(ctx_id);
            }
            Request::FocusOut(ctx_id) | Request::Reset(ctx_id) => {
                self.chord.reset();
                self.reset_context(ctx_id, &mut records);
                records.push(ReplyRecord::Ok);
                emit_mode_for = Some(ctx_id);
            }
            Request::Cancel(_) | Request::ListCommands => {
                records.push(ReplyRecord::Ok);
            }
            Request::Availability => {
                records.push(ReplyRecord::Availability(self.availability));
            }
            Request::ListModes => {
                records.push(ReplyRecord::Mode(latin_mode(true)));
            }
            Request::GetActiveMode(ctx_id) => {
                records.push(ReplyRecord::ActiveMode(self.active_mode(ctx_id)));
            }
            Request::SetActiveMode { context_id, .. } => {
                records.push(ReplyRecord::Ok);
                emit_mode_for = Some(context_id);
            }
            Request::CommitCandidate { context_id, index } => {
                if index >= 0 && self.commit_candidate(context_id, index as usize, &mut records) {
                    records.push(ReplyRecord::Ok);
                    emit_mode_for = Some(context_id);
                } else {
                    records.push(ReplyRecord::Error("invalid candidate".to_string()));
                }
            }
            Request::ProcessKey(event) => {
                let ctx_id = event.context_id;
                self.process_key(&event, &mut records);
                emit_mode_for = Some(ctx_id);
            }
            Request::InvokeCommand(_) | Request::ProcessAudio(_) => {
                records.push(ReplyRecord::Error("NOT_SUPPORTED".to_string()));
            }
            Request::Shutdown => unreachable!("Shutdown is handled by the transport loop"),
        }

        if let Some(ctx_id) = emit_mode_for {
            records.push(ReplyRecord::ActiveMode(self.active_mode(ctx_id)));
        }

        Reply { records }
    }

    fn active_mode(&self, ctx_id: u64) -> Mode {
        if self.contexts.get(&ctx_id).is_some_and(|ctx| ctx.composing) {
            compose_mode(true)
        } else {
            latin_mode(true)
        }
    }

    fn reset_context(&mut self, ctx_id: u64, records: &mut Vec<ReplyRecord>) {
        if let Some(ctx) = self.contexts.remove(&ctx_id) {
            if ctx.composing {
                records.push(ReplyRecord::Clear);
            }
        }
    }

    fn clear_all_contexts(&mut self, records: &mut Vec<ReplyRecord>) {
        let any_cleared = self.contexts.values().any(|ctx| ctx.composing);
        self.contexts.clear();
        if any_cleared {
            records.push(ReplyRecord::Clear);
        }
    }

    fn commit_candidate(
        &mut self,
        ctx_id: u64,
        page_index: usize,
        records: &mut Vec<ReplyRecord>,
    ) -> bool {
        let Some(ctx) = self.contexts.get_mut(&ctx_id) else {
            return false;
        };
        if !ctx.composing {
            return false;
        }
        let global_index = ctx.page * PAGE_SIZE + page_index;
        let Some(rule) = ctx.candidates.get(global_index).copied() else {
            return false;
        };
        ctx.exit_compose();
        records.push(ReplyRecord::Commit(rule.output.to_string()));
        records.push(ReplyRecord::Clear);
        true
    }

    fn process_key(&mut self, event: &KeyEvent, records: &mut Vec<ReplyRecord>) {
        if !self.config.trigger.allows_compose() {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        let chord_fired = if self.config.trigger.allows_shift_alt() {
            self.chord
                .observe(event.keysym, event.state, event.modifiers)
        } else {
            false
        };

        let ctx = self.contexts.entry(event.context_id).or_default();

        if chord_fired {
            if ctx.composing {
                ctx.exit_compose();
                records.push(ReplyRecord::Clear);
            } else {
                ctx.enter_compose(None);
                ctx.push_composition(records);
            }
            // Modifier release always passes through so application modifier state stays balanced.
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        if event.state == KeyState::Release {
            if is_modifier_keysym(event.keysym) {
                records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            } else if ctx.swallowed_presses.remove(&event.keycode) {
                records.push(ReplyRecord::KeyResult(KeyResult::Handled));
            } else {
                records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            }
            return;
        }

        // Press events from here down.
        if is_modifier_keysym(event.keysym) {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        // Standard XKB Compose key (Multi_key).
        if event.keysym == KEY_MULTI_KEY && !has_blocking_modifiers(event.modifiers) {
            ctx.swallowed_presses.insert(event.keycode);
            if !event.is_repeat {
                if ctx.composing {
                    ctx.exit_compose();
                    records.push(ReplyRecord::Clear);
                } else {
                    ctx.enter_compose(None);
                    ctx.push_composition(records);
                }
            }
            records.push(ReplyRecord::KeyResult(KeyResult::Handled));
            return;
        }

        // Standard XKB dead keys (dead_acute, dead_grave, ...).
        if let Some(dead) = rules::dead_key(event.keysym) {
            if !has_blocking_modifiers(event.modifiers) {
                ctx.swallowed_presses.insert(event.keycode);
                if !event.is_repeat {
                    if !ctx.composing {
                        ctx.enter_compose(Some(dead.space_literal));
                    }
                    append_char_and_update(ctx, dead.starter, records);
                }
                records.push(ReplyRecord::KeyResult(KeyResult::Handled));
                return;
            }
        }

        if !ctx.composing {
            // Pass-through Latin mode: let the host forward native key events.
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        // In compose mode, any Ctrl/Alt/Super shortcut cancels compose and passes through.
        if has_blocking_modifiers(event.modifiers) {
            ctx.exit_compose();
            records.push(ReplyRecord::Clear);
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        ctx.swallowed_presses.insert(event.keycode);
        process_composing_key(ctx, event, records);
    }
}

fn process_composing_key(ctx: &mut ContextState, event: &KeyEvent, records: &mut Vec<ReplyRecord>) {
    match event.keysym {
        KEY_ESCAPE => {
            ctx.exit_compose();
            records.push(ReplyRecord::Clear);
        }
        KEY_BACKSPACE => {
            let popped = ctx.buffer.pop();
            if popped.is_none() || (ctx.buffer.is_empty() && ctx.dead_key_literal.is_some()) {
                ctx.exit_compose();
                records.push(ReplyRecord::Clear);
            } else {
                refresh_candidates(ctx);
                ctx.push_composition(records);
            }
        }
        KEY_RETURN | KEY_KP_ENTER => {
            let raw = ctx.buffer.clone();
            ctx.exit_compose();
            if !raw.is_empty() {
                records.push(ReplyRecord::Commit(raw));
            }
            records.push(ReplyRecord::Clear);
        }
        KEY_SPACE => {
            if let Some(literal) = ctx.dead_key_literal {
                if ctx.buffer.chars().count() == 1 {
                    ctx.exit_compose();
                    records.push(ReplyRecord::Commit(literal.to_string()));
                    records.push(ReplyRecord::Clear);
                    records.push(ReplyRecord::KeyResult(KeyResult::Handled));
                    return;
                }
            }
            if let Some(rule) = ctx.selected_rule() {
                ctx.exit_compose();
                records.push(ReplyRecord::Commit(rule.output.to_string()));
                records.push(ReplyRecord::Clear);
            } else {
                let raw = ctx.buffer.clone();
                ctx.exit_compose();
                if !raw.is_empty() {
                    records.push(ReplyRecord::Commit(raw));
                }
                records.push(ReplyRecord::Clear);
            }
        }
        KEY_UP | KEY_LEFT | KEY_ISO_LEFT_TAB => {
            move_prev(ctx);
            ctx.push_composition(records);
        }
        KEY_DOWN | KEY_RIGHT => {
            move_next(ctx);
            ctx.push_composition(records);
        }
        KEY_TAB => {
            if (event.modifiers & MOD_SHIFT) != 0 {
                move_prev(ctx);
            } else {
                move_next(ctx);
            }
            ctx.push_composition(records);
        }
        KEY_PAGE_UP => {
            if ctx.page > 0 {
                ctx.page -= 1;
                ctx.selected = 0;
                ctx.clamp_selection();
                ctx.push_composition(records);
            }
        }
        KEY_PAGE_DOWN => {
            if ctx.page + 1 < ctx.page_count() {
                ctx.page += 1;
                ctx.selected = 0;
                ctx.clamp_selection();
                ctx.push_composition(records);
            }
        }
        KEY_HOME => {
            if !ctx.candidates.is_empty() {
                ctx.selected = 0;
                ctx.push_composition(records);
            }
        }
        KEY_END => {
            let len = ctx.current_page_slice().len();
            if len > 0 {
                ctx.selected = len - 1;
                ctx.push_composition(records);
            }
        }
        0x0031..=0x0039 => {
            let digit = (event.keysym - 0x0030) as u8;
            let digit_ch = (b'0' + digit) as char;
            let mut probe = ctx.buffer.clone();
            probe.push(digit_ch);

            // Sequence continuations (e.g. `^1` -> `¹`, `_2` -> `₂`, `1/2` -> `½`)
            // always take precedence over index selection.
            if rules::has_prefix_match(&probe) {
                append_char_and_update(ctx, digit_ch, records);
            } else if let Some(rule) = ctx.current_page_slice().get((digit - 1) as usize).copied() {
                ctx.exit_compose();
                records.push(ReplyRecord::Commit(rule.output.to_string()));
                records.push(ReplyRecord::Clear);
            } else {
                append_char_and_update(ctx, digit_ch, records);
            }
        }
        _ => {
            if event.unicode >= 0x20 && event.unicode != 0x7f {
                if let Some(ch) = char::from_u32(event.unicode) {
                    append_char_and_update(ctx, ch, records);
                }
            }
        }
    }

    records.push(ReplyRecord::KeyResult(KeyResult::Handled));
}

fn append_char_and_update(ctx: &mut ContextState, ch: char, records: &mut Vec<ReplyRecord>) {
    if ctx.buffer.chars().count() >= MAX_BUFFER_CHARS {
        return;
    }
    ctx.buffer.push(ch);
    match rules::lookup(&ctx.buffer) {
        LookupOutcome::AutoCommit(output) => {
            ctx.exit_compose();
            records.push(ReplyRecord::Commit(output.to_string()));
            records.push(ReplyRecord::Clear);
        }
        LookupOutcome::Candidates(matches) => {
            ctx.candidates = matches;
            ctx.page = 0;
            ctx.selected = 0;
            ctx.push_composition(records);
        }
    }
}

fn refresh_candidates(ctx: &mut ContextState) {
    ctx.candidates = match rules::lookup(&ctx.buffer) {
        LookupOutcome::AutoCommit(_) => {
            // Backspacing back onto an exact sequence displays it rather than
            // unexpectedly committing while the user is editing.
            rules::lookup_exact(&ctx.buffer).into_iter().collect()
        }
        LookupOutcome::Candidates(matches) => matches,
    };
    ctx.page = 0;
    ctx.selected = 0;
    ctx.clamp_selection();
}

fn move_prev(ctx: &mut ContextState) {
    if ctx.candidates.is_empty() {
        return;
    }
    if ctx.selected > 0 {
        ctx.selected -= 1;
    } else if ctx.page > 0 {
        ctx.page -= 1;
        ctx.selected = ctx.current_page_slice().len().saturating_sub(1);
    }
}

fn move_next(ctx: &mut ContextState) {
    let page_len = ctx.current_page_slice().len();
    if page_len == 0 {
        return;
    }
    if ctx.selected + 1 < page_len {
        ctx.selected += 1;
    } else if ctx.page + 1 < ctx.page_count() {
        ctx.page += 1;
        ctx.selected = 0;
    }
}

fn is_modifier_keysym(keysym: u32) -> bool {
    matches!(
        keysym,
        KEY_SHIFT_L
            | KEY_SHIFT_R
            | KEY_ALT_L
            | KEY_ALT_R
            | KEY_CONTROL_L
            | KEY_CONTROL_R
            | KEY_SUPER_L
            | KEY_SUPER_R
            | KEY_CAPS_LOCK
            | KEY_NUM_LOCK
    )
}

fn has_blocking_modifiers(modifiers: u32) -> bool {
    (modifiers & (MOD_CTRL | MOD_ALT | MOD_SUPER)) != 0
}

fn latin_mode(is_active: bool) -> Mode {
    Mode {
        id: "latin".to_string(),
        label: "Latin".to_string(),
        display_label: Some("Abc".to_string()),
        icon: None,
        profile_id: None,
        profile_label: None,
        description: None,
        is_active,
        salience: ModeSalience::Quiet,
    }
}

fn compose_mode(is_active: bool) -> Mode {
    Mode {
        id: "compose".to_string(),
        label: "Compose".to_string(),
        display_label: Some("Cmp".to_string()),
        icon: None,
        profile_id: None,
        profile_label: None,
        description: None,
        is_active,
        salience: ModeSalience::Quiet,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TriggerMode;

    fn key(
        ctx: u64,
        state: KeyState,
        keycode: u32,
        keysym: u32,
        mods: u32,
        unicode: u32,
    ) -> Request {
        Request::ProcessKey(KeyEvent {
            context_id: ctx,
            state,
            keycode,
            keysym,
            modifiers: mods,
            unicode,
            time: 1,
            is_repeat: false,
            base_keysym: keysym,
        })
    }

    fn press_char(ctx: u64, keycode: u32, ch: char) -> Request {
        key(ctx, KeyState::Press, keycode, ch as u32, 0, ch as u32)
    }

    fn key_result(reply: &Reply) -> KeyResult {
        reply
            .records
            .iter()
            .find_map(|r| match r {
                ReplyRecord::KeyResult(res) => Some(*res),
                _ => None,
            })
            .expect("missing KeyResult")
    }

    fn committed_text(reply: &Reply) -> Option<&str> {
        reply.records.iter().find_map(|r| match r {
            ReplyRecord::Commit(text) => Some(text.as_str()),
            _ => None,
        })
    }

    fn has_clear(reply: &Reply) -> bool {
        reply
            .records
            .iter()
            .any(|r| matches!(r, ReplyRecord::Clear))
    }

    fn composition(reply: &Reply) -> Option<&Composition> {
        reply.records.iter().find_map(|r| match r {
            ReplyRecord::Composition(comp) => Some(comp),
            _ => None,
        })
    }

    fn active_mode_id(reply: &Reply) -> Option<&str> {
        reply.records.iter().find_map(|r| match r {
            ReplyRecord::ActiveMode(mode) => Some(mode.id.as_str()),
            _ => None,
        })
    }

    #[test]
    fn idle_mode_passes_plain_keys_through_without_committing() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());
        let reply = engine.handle_request(press_char(1, 30, 'a'));
        assert_eq!(key_result(&reply), KeyResult::NotHandled);
        assert_eq!(committed_text(&reply), None);
        assert_eq!(active_mode_id(&reply), Some("latin"));
    }

    #[test]
    fn multi_key_auto_commits_and_swallows_matching_release() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());

        let r1 = engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        assert_eq!(key_result(&r1), KeyResult::Handled);
        assert_eq!(active_mode_id(&r1), Some("compose"));
        assert_eq!(composition(&r1).unwrap().segments[0].text, "·");

        let r1_rel = engine.handle_request(key(1, KeyState::Release, 100, KEY_MULTI_KEY, 0, 0));
        assert_eq!(key_result(&r1_rel), KeyResult::Handled);

        let r2 = engine.handle_request(press_char(1, 40, '\''));
        assert_eq!(key_result(&r2), KeyResult::Handled);
        assert_eq!(committed_text(&r2), None);
        let comp = composition(&r2).unwrap();
        assert_eq!(comp.segments[0].text, "'");
        assert_eq!(comp.candidates.len(), PAGE_SIZE);
        assert!(comp.has_next);
        assert!(!comp.has_prev);

        let r3 = engine.handle_request(press_char(1, 18, 'e'));
        assert_eq!(key_result(&r3), KeyResult::Handled);
        assert_eq!(committed_text(&r3), Some("é"));
        assert!(has_clear(&r3));
        assert_eq!(active_mode_id(&r3), Some("latin"));

        // Matching release of the final key is swallowed symmetrically.
        let r3_rel =
            engine.handle_request(key(1, KeyState::Release, 18, b'e' as u32, 0, b'e' as u32));
        assert_eq!(key_result(&r3_rel), KeyResult::Handled);
    }

    #[test]
    fn reverse_diacritic_typing_auto_commits() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        engine.handle_request(press_char(1, 18, 'e'));
        let reply = engine.handle_request(press_char(1, 40, '\''));
        assert_eq!(key_result(&reply), KeyResult::Handled);
        assert_eq!(committed_text(&reply), Some("é"));
        assert!(has_clear(&reply));

        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        engine.handle_request(press_char(1, 46, 'c'));
        let cedilla = engine.handle_request(press_char(1, 51, ','));
        assert_eq!(committed_text(&cedilla), Some("ç"));
        assert!(has_clear(&cedilla));
    }

    #[test]
    fn multi_key_repeat_does_not_flicker_compose_mode() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());
        let first = engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        assert_eq!(active_mode_id(&first), Some("compose"));

        let repeat = engine.handle_request(Request::ProcessKey(KeyEvent {
            context_id: 1,
            state: KeyState::Press,
            keycode: 100,
            keysym: KEY_MULTI_KEY,
            modifiers: 0,
            unicode: 0,
            time: 2,
            is_repeat: true,
            base_keysym: KEY_MULTI_KEY,
        }));
        assert_eq!(key_result(&repeat), KeyResult::Handled);
        assert_eq!(active_mode_id(&repeat), Some("compose"));
    }

    #[test]
    fn shift_alt_triggers_on_release_and_never_breaks_shift_alt_f() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());

        // Shift+Alt+F must stay in Latin mode and pass every key through.
        assert_eq!(
            key_result(&engine.handle_request(key(
                1,
                KeyState::Press,
                42,
                KEY_SHIFT_L,
                MOD_SHIFT,
                0
            ))),
            KeyResult::NotHandled
        );
        assert_eq!(
            key_result(&engine.handle_request(key(
                1,
                KeyState::Press,
                56,
                KEY_ALT_L,
                MOD_SHIFT | MOD_ALT,
                0
            ))),
            KeyResult::NotHandled
        );
        assert_eq!(
            key_result(&engine.handle_request(key(
                1,
                KeyState::Press,
                33,
                b'F' as u32,
                MOD_SHIFT | MOD_ALT,
                b'F' as u32
            ))),
            KeyResult::NotHandled
        );
        assert_eq!(
            active_mode_id(&engine.handle_request(key(
                1,
                KeyState::Release,
                56,
                KEY_ALT_L,
                MOD_SHIFT,
                0
            ))),
            Some("latin")
        );
        assert_eq!(
            active_mode_id(&engine.handle_request(key(
                1,
                KeyState::Release,
                42,
                KEY_SHIFT_L,
                0,
                0
            ))),
            Some("latin")
        );

        // Clean Alt->Shift tap toggles compose on release.
        engine.handle_request(key(1, KeyState::Press, 56, KEY_ALT_L, MOD_ALT, 0));
        let mid = engine.handle_request(key(
            1,
            KeyState::Press,
            42,
            KEY_SHIFT_L,
            MOD_SHIFT | MOD_ALT,
            0,
        ));
        assert_eq!(active_mode_id(&mid), Some("latin"));
        let fired = engine.handle_request(key(1, KeyState::Release, 42, KEY_SHIFT_L, MOD_ALT, 0));
        assert_eq!(key_result(&fired), KeyResult::NotHandled);
        assert_eq!(active_mode_id(&fired), Some("compose"));
        engine.handle_request(key(1, KeyState::Release, 56, KEY_ALT_L, 0, 0));
    }

    #[test]
    fn digit_sequence_takes_precedence_over_candidate_index_pick() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        let circumflex = engine.handle_request(press_char(1, 7, '^'));
        assert!(!composition(&circumflex).unwrap().candidates.is_empty());

        // `^` + `1` must commit superscript `¹`, not pick candidate #1 (`Â`).
        let reply = engine.handle_request(press_char(1, 2, '1'));
        assert_eq!(key_result(&reply), KeyResult::Handled);
        assert_eq!(committed_text(&reply), Some("¹"));
        assert!(has_clear(&reply));

        // Whereas `a` + `1` has no rule starting with `a1`, so `1` picks candidate #1 (`á`).
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        engine.handle_request(press_char(1, 30, 'a'));
        let pick = engine.handle_request(press_char(1, 2, '1'));
        assert_eq!(committed_text(&pick), Some("á"));
        assert!(has_clear(&pick));
    }

    #[test]
    fn enter_commits_raw_buffer_and_never_leaks_return_to_app() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());

        // Empty compose + Enter: cancels cleanly without leaking Return.
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        let empty_enter = engine.handle_request(key(1, KeyState::Press, 28, KEY_RETURN, 0, 0));
        assert_eq!(key_result(&empty_enter), KeyResult::Handled);
        assert_eq!(committed_text(&empty_enter), None);
        assert!(has_clear(&empty_enter));
        assert_eq!(active_mode_id(&empty_enter), Some("latin"));

        // Non-empty buffer + Enter: commits raw buffer text.
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        engine.handle_request(press_char(1, 44, 'z'));
        engine.handle_request(press_char(1, 44, 'z'));
        let raw_enter = engine.handle_request(key(1, KeyState::Press, 28, KEY_RETURN, 0, 0));
        assert_eq!(key_result(&raw_enter), KeyResult::Handled);
        assert_eq!(committed_text(&raw_enter), Some("zz"));
        assert!(has_clear(&raw_enter));
    }

    #[test]
    fn dead_key_supports_auto_commit_space_literal_and_backspace_exit() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());

        // dead_acute + e -> é
        let d1 = engine.handle_request(key(1, KeyState::Press, 40, 0xfe51, 0, 0));
        assert_eq!(key_result(&d1), KeyResult::Handled);
        assert_eq!(active_mode_id(&d1), Some("compose"));
        let e1 = engine.handle_request(press_char(1, 18, 'e'));
        assert_eq!(committed_text(&e1), Some("é"));
        assert!(has_clear(&e1));

        // dead_acute + Space -> literal '
        engine.handle_request(key(1, KeyState::Press, 40, 0xfe51, 0, 0));
        let sp = engine.handle_request(key(1, KeyState::Press, 57, KEY_SPACE, 0, 0x20));
        assert_eq!(key_result(&sp), KeyResult::Handled);
        assert_eq!(committed_text(&sp), Some("'"));
        assert!(has_clear(&sp));

        // dead_abovering + a -> å, dead_abovering + Space -> ° (not 'o')
        engine.handle_request(key(1, KeyState::Press, 41, 0xfe58, 0, 0));
        let aring = engine.handle_request(press_char(1, 30, 'a'));
        assert_eq!(committed_text(&aring), Some("å"));
        engine.handle_request(key(1, KeyState::Press, 41, 0xfe58, 0, 0));
        let degree = engine.handle_request(key(1, KeyState::Press, 57, KEY_SPACE, 0, 0x20));
        assert_eq!(committed_text(&degree), Some("°"));
        assert!(has_clear(&degree));

        // dead_macron + Space -> ¯, dead_cedilla + Space -> ¸
        engine.handle_request(key(1, KeyState::Press, 42, 0xfe54, 0, 0));
        let macron = engine.handle_request(key(1, KeyState::Press, 57, KEY_SPACE, 0, 0x20));
        assert_eq!(committed_text(&macron), Some("¯"));
        engine.handle_request(key(1, KeyState::Press, 43, 0xfe5b, 0, 0));
        let cedilla = engine.handle_request(key(1, KeyState::Press, 57, KEY_SPACE, 0, 0x20));
        assert_eq!(committed_text(&cedilla), Some("¸"));

        // dead_acute + Backspace -> exits immediately
        engine.handle_request(key(1, KeyState::Press, 40, 0xfe51, 0, 0));
        let bs = engine.handle_request(key(1, KeyState::Press, 14, KEY_BACKSPACE, 0, 0));
        assert_eq!(key_result(&bs), KeyResult::Handled);
        assert!(has_clear(&bs));
        assert_eq!(active_mode_id(&bs), Some("latin"));
    }

    #[test]
    fn pagination_navigation_and_commit_candidate_use_page_offset() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        let first = engine.handle_request(press_char(1, 40, '\''));
        let comp0 = composition(&first).unwrap();
        assert_eq!(comp0.page, 0);
        assert!(comp0.has_next);
        assert!(!comp0.has_prev);
        assert_eq!(comp0.candidates[0].text, "Á");
        assert_eq!(comp0.candidates[0].comment.as_deref(), Some("'A"));

        let next_page = engine.handle_request(key(1, KeyState::Press, 109, KEY_PAGE_DOWN, 0, 0));
        let comp1 = composition(&next_page).unwrap();
        assert_eq!(comp1.page, 1);
        assert!(comp1.has_prev);
        let expected_page1_first = comp1.candidates[0].text.clone();
        assert_ne!(expected_page1_first, "Á");

        let commit = engine.handle_request(Request::CommitCandidate {
            context_id: 1,
            index: 0,
        });
        assert_eq!(committed_text(&commit), Some(expected_page1_first.as_str()));
        assert!(has_clear(&commit));
        assert_eq!(active_mode_id(&commit), Some("latin"));
    }

    #[test]
    fn focus_out_deactivate_and_blocking_shortcuts_clean_up_compose() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());

        // FocusOut clears compose state and evicts the context entry.
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        let fout = engine.handle_request(Request::FocusOut(1));
        assert!(has_clear(&fout));
        assert_eq!(active_mode_id(&fout), Some("latin"));
        assert!(engine.contexts.is_empty());

        // Deactivate clears compose state and evicts all contexts.
        engine.handle_request(key(2, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        let deact = engine.handle_request(Request::Deactivate);
        assert!(has_clear(&deact));
        assert!(engine.contexts.is_empty());
        assert_eq!(
            active_mode_id(&engine.handle_request(Request::GetActiveMode(2))),
            Some("latin")
        );

        // Ctrl+C while composing cancels compose and passes Ctrl+C through.
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        let ctrl_c = engine.handle_request(key(1, KeyState::Press, 46, b'c' as u32, MOD_CTRL, 0));
        assert_eq!(key_result(&ctrl_c), KeyResult::NotHandled);
        assert!(has_clear(&ctrl_c));
        assert_eq!(active_mode_id(&ctrl_c), Some("latin"));
    }

    #[test]
    fn trigger_modes_respect_multi_key_only_and_disabled() {
        let mut multi_only = ComposeEngine::with_config(ComposeConfig {
            trigger: TriggerMode::MultiKey,
        });
        multi_only.handle_request(key(1, KeyState::Press, 42, KEY_SHIFT_L, MOD_SHIFT, 0));
        multi_only.handle_request(key(
            1,
            KeyState::Press,
            56,
            KEY_ALT_L,
            MOD_SHIFT | MOD_ALT,
            0,
        ));
        let rel = multi_only.handle_request(key(1, KeyState::Release, 56, KEY_ALT_L, MOD_SHIFT, 0));
        assert_eq!(active_mode_id(&rel), Some("latin"));
        let mk = multi_only.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        assert_eq!(active_mode_id(&mk), Some("compose"));

        let mut disabled = ComposeEngine::with_config(ComposeConfig {
            trigger: TriggerMode::Disabled,
        });
        let mk_disabled =
            disabled.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        assert_eq!(key_result(&mk_disabled), KeyResult::NotHandled);
        assert_eq!(active_mode_id(&mk_disabled), Some("latin"));
    }

    #[test]
    fn contexts_are_isolated() {
        let mut engine = ComposeEngine::with_config(ComposeConfig::default());
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        assert_eq!(
            active_mode_id(&engine.handle_request(Request::GetActiveMode(1))),
            Some("compose")
        );
        assert_eq!(
            active_mode_id(&engine.handle_request(Request::GetActiveMode(2))),
            Some("latin")
        );
        assert_eq!(
            key_result(&engine.handle_request(press_char(2, 30, 'a'))),
            KeyResult::NotHandled
        );
    }

    #[test]
    fn reload_config_updates_trigger_and_preserves_old_config_on_error() {
        let dir =
            std::env::temp_dir().join(format!("typio-compose-reload-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("core.toml");
        std::fs::write(&path, "[engines.compose]\ntrigger = \"multi_key\"\n").unwrap();

        let mut engine = ComposeEngine::new(dir.to_string_lossy().into_owned());
        let init = engine.handle_request(Request::Initialize);
        assert!(matches!(init.records[0], ReplyRecord::Ok));
        assert_eq!(engine.config.trigger, TriggerMode::MultiKey);

        // Invalid config fails reload and preserves the previous valid config.
        std::fs::write(&path, "[engines.compose]\ntrigger = \"bogus\"\n").unwrap();
        let bad = engine.handle_request(Request::ReloadConfig);
        assert!(matches!(bad.records[0], ReplyRecord::Error(_)));
        assert_eq!(engine.config.trigger, TriggerMode::MultiKey);

        // Valid reload to disabled clears active compose state.
        engine.handle_request(key(1, KeyState::Press, 100, KEY_MULTI_KEY, 0, 0));
        std::fs::write(&path, "[engines.compose]\ntrigger = \"disabled\"\n").unwrap();
        let ok = engine.handle_request(Request::ReloadConfig);
        assert!(has_clear(&ok));
        assert_eq!(engine.config.trigger, TriggerMode::Disabled);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
