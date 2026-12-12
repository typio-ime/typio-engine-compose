use std::fs::File;
use std::os::fd::FromRawFd;

use typio_engine_protocol::{
    read_frame, write_frame, Availability, Candidate, Composition, EngineHello, EngineKind, Frame,
    HostHello, KeyEvent, KeyResult, KeyState, MessageType, Mode, ModeSalience, PreeditFormat,
    PreeditSegment, Reply, ReplyRecord, Request, ENGINE_PROTOCOL_FD, MOD_ALT, MOD_CTRL, MOD_SUPER,
};

const KEY_BACKSPACE: u32 = 0xff08;
const KEY_RETURN: u32 = 0xff0d;
const KEY_KP_ENTER: u32 = 0xff8d;
const KEY_ESCAPE: u32 = 0xff1b;
const KEY_SPACE: u32 = 0x20;
const KEY_SHIFT_L: u32 = 0xffe1;
const KEY_SHIFT_R: u32 = 0xffe2;
const KEY_ALT_L: u32 = 0xffe9;
const KEY_ALT_R: u32 = 0xffea;

const HOST_SEL_ALL: u32 = 0x0f;

const COMPOSE_RULES: &[(u32, u32, u32)] = &[
    (b'\'' as u32, b'A' as u32, 0x00C1),
    (b'\'' as u32, b'C' as u32, 0x0106),
    (b'\'' as u32, b'E' as u32, 0x00C9),
    (b'\'' as u32, b'G' as u32, 0x01F4),
    (b'\'' as u32, b'I' as u32, 0x00CD),
    (b'\'' as u32, b'L' as u32, 0x0139),
    (b'\'' as u32, b'N' as u32, 0x0143),
    (b'\'' as u32, b'O' as u32, 0x00D3),
    (b'\'' as u32, b'R' as u32, 0x0154),
    (b'\'' as u32, b'S' as u32, 0x015A),
    (b'\'' as u32, b'U' as u32, 0x00DA),
    (b'\'' as u32, b'Y' as u32, 0x00DD),
    (b'\'' as u32, b'Z' as u32, 0x0179),
    (b'\'' as u32, b'a' as u32, 0x00E1),
    (b'\'' as u32, b'c' as u32, 0x0107),
    (b'\'' as u32, b'e' as u32, 0x00E9),
    (b'\'' as u32, b'g' as u32, 0x01F5),
    (b'\'' as u32, b'i' as u32, 0x00ED),
    (b'\'' as u32, b'k' as u32, 0x1E31),
    (b'\'' as u32, b'l' as u32, 0x013A),
    (b'\'' as u32, b'm' as u32, 0x1E3F),
    (b'\'' as u32, b'n' as u32, 0x0144),
    (b'\'' as u32, b'o' as u32, 0x00F3),
    (b'\'' as u32, b'p' as u32, 0x1E55),
    (b'\'' as u32, b'r' as u32, 0x0155),
    (b'\'' as u32, b's' as u32, 0x015B),
    (b'\'' as u32, b'u' as u32, 0x00FA),
    (b'\'' as u32, b'y' as u32, 0x00FD),
    (b'\'' as u32, b'z' as u32, 0x017A),
    (b'`' as u32, b'A' as u32, 0x00C0),
    (b'`' as u32, b'E' as u32, 0x00C8),
    (b'`' as u32, b'I' as u32, 0x00CC),
    (b'`' as u32, b'O' as u32, 0x00D2),
    (b'`' as u32, b'U' as u32, 0x00D9),
    (b'`' as u32, b'a' as u32, 0x00E0),
    (b'`' as u32, b'e' as u32, 0x00E8),
    (b'`' as u32, b'i' as u32, 0x00EC),
    (b'`' as u32, b'o' as u32, 0x00F2),
    (b'`' as u32, b'u' as u32, 0x00F9),
    (b'^' as u32, b'A' as u32, 0x00C2),
    (b'^' as u32, b'E' as u32, 0x00CA),
    (b'^' as u32, b'I' as u32, 0x00CE),
    (b'^' as u32, b'O' as u32, 0x00D4),
    (b'^' as u32, b'U' as u32, 0x00DB),
    (b'^' as u32, b'a' as u32, 0x00E2),
    (b'^' as u32, b'e' as u32, 0x00EA),
    (b'^' as u32, b'i' as u32, 0x00EE),
    (b'^' as u32, b'o' as u32, 0x00F4),
    (b'^' as u32, b'u' as u32, 0x00FB),
    (b'"' as u32, b'A' as u32, 0x00C4),
    (b'"' as u32, b'E' as u32, 0x00CB),
    (b'"' as u32, b'I' as u32, 0x00CF),
    (b'"' as u32, b'O' as u32, 0x00D6),
    (b'"' as u32, b'U' as u32, 0x00DC),
    (b'"' as u32, b'Y' as u32, 0x0178),
    (b'"' as u32, b'a' as u32, 0x00E4),
    (b'"' as u32, b'e' as u32, 0x00EB),
    (b'"' as u32, b'i' as u32, 0x00EF),
    (b'"' as u32, b'o' as u32, 0x00F6),
    (b'"' as u32, b'u' as u32, 0x00FC),
    (b'"' as u32, b'y' as u32, 0x00FF),
    (b'~' as u32, b'A' as u32, 0x00C3),
    (b'~' as u32, b'N' as u32, 0x00D1),
    (b'~' as u32, b'O' as u32, 0x00D5),
    (b'~' as u32, b'a' as u32, 0x00E3),
    (b'~' as u32, b'n' as u32, 0x00F1),
    (b'~' as u32, b'o' as u32, 0x00F5),
    (b',' as u32, b'C' as u32, 0x00C7),
    (b',' as u32, b'c' as u32, 0x00E7),
    (b'/' as u32, b'L' as u32, 0x0141),
    (b'/' as u32, b'O' as u32, 0x00D8),
    (b'/' as u32, b'l' as u32, 0x0142),
    (b'/' as u32, b'o' as u32, 0x00F8),
    (b'?' as u32, b'?' as u32, 0x00BF),
    (b'!' as u32, b'!' as u32, 0x00A1),
    (b'<' as u32, b'<' as u32, 0x00AB),
    (b'>' as u32, b'>' as u32, 0x00BB),
    (b'\'' as u32, b'\'' as u32, 0x0027),
    (b'`' as u32, b'`' as u32, 0x0060),
    (b'"' as u32, b'"' as u32, 0x0022),
    (b'^' as u32, b'^' as u32, 0x005E),
    (b'~' as u32, b'~' as u32, 0x007E),
    (b',' as u32, b',' as u32, 0x002C),
    (b'-' as u32, b'-' as u32, 0x2013),
    (b'-' as u32, b'=' as u32, 0x2014),
    (b'.' as u32, b'.' as u32, 0x2026),
    (b'~' as u32, b'=' as u32, 0x2248),
    (b'!' as u32, b'=' as u32, 0x2260),
    (b'<' as u32, b'=' as u32, 0x2264),
    (b'>' as u32, b'=' as u32, 0x2265),
    (b'-' as u32, b'+' as u32, 0x2213),
    (b'^' as u32, b'1' as u32, 0x00B9),
    (b'^' as u32, b'2' as u32, 0x00B2),
    (b'^' as u32, b'3' as u32, 0x00B3),
    (b'+' as u32, b'-' as u32, 0x00B1),
    (b'=' as u32, b'=' as u32, 0x2261),
    (b'*' as u32, b'*' as u32, 0x00D7),
    (b'o' as u32, b'o' as u32, 0x00B0),
    (b'O' as u32, b'O' as u32, 0x00B0),
    (b's' as u32, b's' as u32, 0x00DF),
    (b'S' as u32, b'S' as u32, 0x1E9E),
    (b'a' as u32, b'e' as u32, 0x00E6),
    (b'o' as u32, b'e' as u32, 0x0153),
    (b'A' as u32, b'E' as u32, 0x00C6),
    (b'O' as u32, b'E' as u32, 0x0152),
];

#[derive(Default)]
struct Worker {
    picker: ComposePicker,
    shift_chord_pending: bool,
}

#[derive(Default)]
struct ComposePicker {
    active: bool,
    buffer: String,
    candidates: Vec<String>,
    selected: i32,
}

impl ComposePicker {
    fn activate(&mut self) {
        self.active = true;
        self.buffer.clear();
        self.candidates.clear();
        self.selected = -1;
    }

    fn deactivate(&mut self) {
        self.active = false;
        self.buffer.clear();
        self.candidates.clear();
        self.selected = -1;
    }

    fn append_char(&mut self, codepoint: u32) {
        if self.buffer.chars().count() >= 2 {
            return;
        }
        self.buffer
            .push(char::from_u32(codepoint).unwrap_or('\u{fffd}'));
        self.search();
    }

    fn backspace(&mut self) -> bool {
        if self.buffer.is_empty() {
            return false;
        }
        self.buffer.pop();
        self.search();
        true
    }

    fn search(&mut self) {
        self.candidates.clear();
        self.selected = -1;
        let chars: Vec<u32> = self.buffer.chars().map(|c| c as u32).collect();
        match chars.as_slice() {
            [base] => {
                for &(first, second, result) in COMPOSE_RULES {
                    if first == *base || second == *base {
                        self.candidates.push(codepoint_to_string(result));
                    }
                }
            }
            [first, second] => {
                for &(rule_first, rule_second, result) in COMPOSE_RULES {
                    if rule_first == *first && rule_second == *second {
                        self.candidates.push(codepoint_to_string(result));
                    }
                }
            }
            _ => {}
        }
        if !self.candidates.is_empty() {
            self.selected = 0;
        }
    }
}

fn main() {
    let mut protocol = unsafe { File::from_raw_fd(ENGINE_PROTOCOL_FD) };
    let mut worker = Worker::default();

    let hello = EngineHello {
        engine: "compose".to_string(),
        kind: EngineKind::Keyboard,
        schema: Vec::new(),
    };
    if write_frame(
        &mut protocol,
        &Frame::new(MessageType::EngineHello, 0, hello.encode()),
    )
    .is_err()
    {
        return;
    }

    let Ok(host_frame) = read_frame(&mut protocol) else {
        return;
    };
    if host_frame.message_type != MessageType::HostHello
        || host_frame.request_id != 0
        || !matches!(HostHello::decode(&host_frame.payload), Ok(host)
            if host.engine == hello.engine && host.kind == hello.kind)
    {
        let _ = write_frame(
            &mut protocol,
            &Frame::new(
                MessageType::Error,
                host_frame.request_id,
                b"expected valid host hello".to_vec(),
            ),
        );
        return;
    }

    while let Ok(frame) = read_frame(&mut protocol) {
        if frame.message_type != MessageType::Request || frame.request_id == 0 {
            let _ = write_frame(
                &mut protocol,
                &Frame::new(
                    MessageType::Error,
                    frame.request_id,
                    b"expected request".to_vec(),
                ),
            );
            continue;
        }
        let Ok(request) = Request::decode(&frame.payload) else {
            let _ = write_frame(
                &mut protocol,
                &Frame::new(
                    MessageType::Error,
                    frame.request_id,
                    b"malformed request".to_vec(),
                ),
            );
            continue;
        };
        if request == Request::Shutdown {
            break;
        }
        let reply = worker.handle_request(request);
        let _ = write_frame(
            &mut protocol,
            &Frame::new(MessageType::Response, frame.request_id, reply.encode()),
        );
    }
}

impl Worker {
    fn handle_request(&mut self, request: Request) -> Reply {
        let mut records = Vec::new();
        let emit_mode = match request {
            Request::Initialize
            | Request::Deactivate
            | Request::FocusOut(_)
            | Request::ReloadConfig
            | Request::ListCommands
            | Request::Cancel(_) => {
                records.push(ReplyRecord::Ok);
                false
            }
            Request::FocusIn(_) | Request::SetActiveMode { .. } => {
                records.push(ReplyRecord::Ok);
                true
            }
            Request::Reset(_) => {
                self.reset(&mut records);
                records.push(ReplyRecord::Ok);
                true
            }
            Request::Availability => {
                records.push(ReplyRecord::Availability(Availability::Ready));
                false
            }
            Request::ListModes => {
                records.push(ReplyRecord::Mode(compose_mode()));
                false
            }
            Request::GetActiveMode(_) => {
                records.push(ReplyRecord::ActiveMode(compose_mode()));
                false
            }
            Request::InvokeCommand(_) | Request::ProcessAudio(_) => {
                records.push(ReplyRecord::Error("NOT_SUPPORTED".to_string()));
                false
            }
            Request::CommitCandidate { index, .. } => {
                if index >= 0 && self.commit_candidate(index as usize, &mut records) {
                    records.push(ReplyRecord::Ok);
                } else {
                    records.push(ReplyRecord::Error("invalid candidate".to_string()));
                }
                false
            }
            Request::ProcessKey(event) => {
                self.process_key(&event, &mut records);
                true
            }
            Request::Shutdown => unreachable!(),
        };
        if emit_mode {
            records.push(ReplyRecord::ActiveMode(compose_mode()));
        }
        Reply { records }
    }

    fn process_key(&mut self, event: &KeyEvent, records: &mut Vec<ReplyRecord>) {
        let is_shift = event.keysym == KEY_SHIFT_L || event.keysym == KEY_SHIFT_R;
        let is_alt = event.keysym == KEY_ALT_L || event.keysym == KEY_ALT_R;

        if event.state != KeyState::Press {
            if is_shift {
                self.shift_chord_pending = false;
            }
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        if is_shift {
            self.shift_chord_pending = true;
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        if is_alt {
            if self.shift_chord_pending {
                self.shift_chord_pending = false;
                if self.picker.active {
                    self.reset(records);
                } else {
                    self.picker.activate();
                    self.push_composition(records);
                }
                records.push(ReplyRecord::KeyResult(KeyResult::Handled));
            } else {
                records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            }
            return;
        }

        self.shift_chord_pending = false;
        if has_blocking_modifiers(event.modifiers) {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        if self.picker.active {
            self.process_picker_key(event, records);
            return;
        }

        if event.unicode >= 0x20 && event.unicode != 0x7f {
            records.push(ReplyRecord::KeyResult(KeyResult::Handled));
            records.push(ReplyRecord::Commit(codepoint_to_string(event.unicode)));
        } else {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
        }
    }

    fn process_picker_key(&mut self, event: &KeyEvent, records: &mut Vec<ReplyRecord>) {
        if event.keysym == KEY_ESCAPE {
            self.reset(records);
            records.push(ReplyRecord::KeyResult(KeyResult::Handled));
            return;
        }

        if event.keysym == KEY_BACKSPACE {
            if self.picker.backspace() {
                self.push_composition(records);
            } else {
                self.reset(records);
            }
            records.push(ReplyRecord::KeyResult(KeyResult::Handled));
            return;
        }

        if event.keysym == KEY_SPACE || event.keysym == KEY_RETURN || event.keysym == KEY_KP_ENTER {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        if !self.picker.candidates.is_empty() && (0x30..=0x39).contains(&event.keysym) {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
            return;
        }

        if event.unicode >= 0x20 && event.unicode != 0x7f {
            self.picker.append_char(event.unicode);
            self.push_composition(records);
            records.push(ReplyRecord::KeyResult(KeyResult::Handled));
        } else {
            records.push(ReplyRecord::KeyResult(KeyResult::NotHandled));
        }
    }

    fn commit_candidate(&mut self, index: usize, records: &mut Vec<ReplyRecord>) -> bool {
        let Some(text) = self.picker.candidates.get(index).cloned() else {
            return false;
        };
        self.picker.deactivate();
        records.push(ReplyRecord::Commit(text));
        true
    }

    fn reset(&mut self, records: &mut Vec<ReplyRecord>) {
        if self.picker.active {
            records.push(ReplyRecord::Clear);
        }
        self.picker.deactivate();
    }

    fn push_composition(&self, records: &mut Vec<ReplyRecord>) {
        let segments = if self.picker.buffer.is_empty() {
            Vec::new()
        } else {
            vec![PreeditSegment {
                text: self.picker.buffer.clone(),
                format: PreeditFormat::Underline,
            }]
        };
        let candidates = self
            .picker
            .candidates
            .iter()
            .map(|text| Candidate {
                text: text.clone(),
                comment: None,
                label: None,
            })
            .collect::<Vec<_>>();
        let count = candidates.len() as i32;
        records.push(ReplyRecord::Composition(Composition {
            segments,
            cursor_pos: self.picker.buffer.chars().count() as i32,
            candidates,
            page: 0,
            page_size: count,
            total: count,
            selected: self.picker.selected,
            has_prev: false,
            has_next: false,
            host_managed_selection: HOST_SEL_ALL,
        }));
    }
}

fn compose_mode() -> Mode {
    Mode {
        id: "compose".to_string(),
        label: "Compose".to_string(),
        display_label: Some("Abc".to_string()),
        icon: None,
        profile_id: None,
        profile_label: None,
        description: None,
        is_active: true,
        salience: ModeSalience::Quiet,
    }
}

fn has_blocking_modifiers(modifiers: u32) -> bool {
    (modifiers & (MOD_CTRL | MOD_ALT | MOD_SUPER)) != 0
}

fn codepoint_to_string(codepoint: u32) -> String {
    char::from_u32(codepoint).unwrap_or('\u{fffd}').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picker_search_base_a() {
        let mut picker = ComposePicker::default();
        picker.append_char('a' as u32);
        assert!(picker.candidates.iter().any(|c| c == "á"));
        assert!(picker.candidates.iter().any(|c| c == "à"));
        assert!(picker.candidates.iter().any(|c| c == "â"));
        assert!(picker.candidates.iter().any(|c| c == "ä"));
        assert!(picker.candidates.iter().any(|c| c == "ã"));
        assert!(picker.candidates.iter().any(|c| c == "æ"));
    }

    #[test]
    fn picker_exact_sequence() {
        let mut picker = ComposePicker::default();
        picker.append_char('\'' as u32);
        picker.append_char('e' as u32);
        assert_eq!(picker.candidates, vec!["é"]);
    }
}
