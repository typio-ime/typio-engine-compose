use typio_engine_protocol::{KeyState, MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_SUPER};

pub const KEY_SHIFT_L: u32 = 0xffe1;
pub const KEY_SHIFT_R: u32 = 0xffe2;
pub const KEY_ALT_L: u32 = 0xffe9;
pub const KEY_ALT_R: u32 = 0xffea;

/// Release-triggered, order-independent `Shift+Alt` detector.
///
/// Modifier keys themselves are never consumed. Pressing any non-`Shift`/`Alt`
/// key (or holding `Ctrl`/`Super`) taints the gesture so application shortcuts
/// such as `Shift+Alt+F` or `Alt+Shift+Tab` never toggle the compose picker.
#[derive(Debug, Default, Clone)]
pub struct ShiftAltChord {
    shift_held: bool,
    alt_held: bool,
    both_held: bool,
    tainted: bool,
    already_triggered: bool,
}

impl ShiftAltChord {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Observe one key event and return `true` iff this release completes an
    /// untainted `Shift+Alt` toggle gesture.
    pub fn observe(&mut self, keysym: u32, state: KeyState, modifiers: u32) -> bool {
        let is_shift = matches!(keysym, KEY_SHIFT_L | KEY_SHIFT_R);
        let is_alt = matches!(keysym, KEY_ALT_L | KEY_ALT_R);

        if !is_shift && !is_alt {
            if state == KeyState::Press {
                self.tainted = true;
            }
            return false;
        }

        let foreign_mods = (modifiers & (MOD_CTRL | MOD_SUPER)) != 0;

        match state {
            KeyState::Press => {
                // Reconcile stale held flags against the authoritative modifier
                // mask in case a previous modifier release was consumed by the
                // host (e.g. a Ctrl+Shift language-switch chord).
                if is_shift && (modifiers & MOD_ALT) == 0 {
                    self.alt_held = false;
                }
                if is_alt && (modifiers & MOD_SHIFT) == 0 {
                    self.shift_held = false;
                }

                let starting_fresh = (is_shift && !self.alt_held) || (is_alt && !self.shift_held);
                if starting_fresh {
                    self.both_held = false;
                    self.tainted = foreign_mods;
                    self.already_triggered = false;
                } else if foreign_mods {
                    self.tainted = true;
                }
                if is_shift {
                    self.shift_held = true;
                }
                if is_alt {
                    self.alt_held = true;
                }
                if self.shift_held && self.alt_held {
                    self.both_held = true;
                }
                false
            }
            KeyState::Release => {
                let fired = !foreign_mods
                    && self.both_held
                    && !self.tainted
                    && !self.already_triggered
                    && ((is_shift && self.shift_held) || (is_alt && self.alt_held));
                if fired {
                    self.already_triggered = true;
                }
                if is_shift {
                    self.shift_held = false;
                }
                if is_alt {
                    self.alt_held = false;
                }
                if !self.shift_held && !self.alt_held {
                    self.both_held = false;
                    self.tainted = false;
                    self.already_triggered = false;
                }
                fired
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_on_release_in_either_modifier_order_once() {
        let mut chord = ShiftAltChord::default();
        // Shift -> Alt -> release Alt -> release Shift
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Press, MOD_SHIFT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Press, MOD_SHIFT | MOD_ALT));
        assert!(chord.observe(KEY_ALT_L, KeyState::Release, MOD_SHIFT));
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Release, 0));

        // Alt -> Shift -> release Shift -> release Alt
        assert!(!chord.observe(KEY_ALT_R, KeyState::Press, MOD_ALT));
        assert!(!chord.observe(KEY_SHIFT_R, KeyState::Press, MOD_SHIFT | MOD_ALT));
        assert!(chord.observe(KEY_SHIFT_R, KeyState::Release, MOD_ALT));
        assert!(!chord.observe(KEY_ALT_R, KeyState::Release, 0));
    }

    #[test]
    fn non_modifier_key_taints_chord_for_app_shortcuts() {
        let mut chord = ShiftAltChord::default();
        // Shift + Alt + F (e.g. IDE format shortcut) must never fire.
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Press, MOD_SHIFT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Press, MOD_SHIFT | MOD_ALT));
        assert!(!chord.observe(b'F' as u32, KeyState::Press, MOD_SHIFT | MOD_ALT));
        assert!(!chord.observe(b'F' as u32, KeyState::Release, MOD_SHIFT | MOD_ALT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Release, MOD_SHIFT));
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Release, 0));
    }

    #[test]
    fn foreign_modifiers_taint_chord() {
        let mut chord = ShiftAltChord::default();
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Press, MOD_CTRL | MOD_SHIFT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Press, MOD_CTRL | MOD_SHIFT | MOD_ALT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Release, MOD_CTRL | MOD_SHIFT));
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Release, MOD_CTRL));
    }

    #[test]
    fn lone_modifier_never_fires() {
        let mut chord = ShiftAltChord::default();
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Press, MOD_SHIFT));
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Release, 0));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Press, MOD_ALT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Release, 0));
    }

    #[test]
    fn recovers_cleanly_after_host_suppressed_modifier_release() {
        let mut chord = ShiftAltChord::default();
        // Simulate Ctrl+Shift where the host suppresses Shift release.
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Press, MOD_CTRL | MOD_SHIFT));
        // A subsequent standalone Alt tap must not fire using stale shift_held.
        assert!(!chord.observe(KEY_ALT_L, KeyState::Press, MOD_ALT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Release, 0));
        // A subsequent Shift+Alt chord must fire cleanly.
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Press, MOD_SHIFT));
        assert!(!chord.observe(KEY_ALT_L, KeyState::Press, MOD_SHIFT | MOD_ALT));
        assert!(chord.observe(KEY_ALT_L, KeyState::Release, MOD_SHIFT));
        assert!(!chord.observe(KEY_SHIFT_L, KeyState::Release, 0));
    }
}
