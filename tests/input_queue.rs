//! Host tests for the bounded evdev queue and US keymap.

use kernel_gfx::input::{
    EVENT_QUEUE_CAPACITY, EventQueue, EventRecord, EventType, InputEvent, KeyAction, Modifiers,
    PushOutcome, ascii, key, key_action, key_state, modifier_for_key, syn,
};

fn key_event(code: u16, value: i32) -> InputEvent {
    InputEvent::new(EventType::Key, code, value)
}

fn report() -> InputEvent {
    InputEvent::new(EventType::Syn, syn::SYN_REPORT, 0)
}

#[test]
fn syn_report_batches_reads() {
    let mut queue = EventQueue::new();
    assert_eq!(
        queue.push(key_event(key::A, key_state::PRESS)),
        PushOutcome::Queued
    );
    assert!(queue.pending_batch());
    assert_eq!(queue.push(report()), PushOutcome::Queued);
    assert!(!queue.pending_batch());
    assert_eq!(queue.batches(), 1);

    assert_eq!(
        queue.push(key_event(key::A, key_state::RELEASE)),
        PushOutcome::Queued
    );
    assert_eq!(queue.push(report()), PushOutcome::Queued);

    let mut out = [EventRecord::EMPTY; 8];
    let first = queue.read(&mut out);
    assert_eq!(first.count, 2);
    assert!(first.batch_complete);
    assert!(!first.syn_dropped);
    assert_eq!(out[0].event.code, key::A);
    assert_eq!(out[1].event.code, syn::SYN_REPORT);

    let second = queue.read(&mut out);
    assert_eq!(second.count, 2);
    assert!(second.batch_complete);
    assert!(queue.is_empty());
    assert_eq!(queue.batches(), 2);

    let mut empty = [EventRecord::EMPTY; 4];
    let partial = queue.read(&mut empty);
    assert_eq!(partial.count, 0);
    assert!(!partial.batch_complete);
}

#[test]
fn partial_batch_is_visible() {
    let mut queue = EventQueue::new();
    queue.push(key_event(key::B, key_state::PRESS));
    let mut out = [EventRecord::EMPTY; 4];
    let read = queue.read(&mut out);
    assert_eq!(read.count, 1);
    assert!(!read.batch_complete);
    assert!(queue.pending_batch(), "no SYN_REPORT closed the batch");
}

#[test]
fn overflow_drops_new_events_and_marks_syn_dropped() {
    let mut queue = EventQueue::with_who(7);
    queue.set_now(12, 34);
    assert_eq!(
        queue.push(key_event(key::SHIFT_LEFT, key_state::PRESS)),
        PushOutcome::Queued
    );
    assert!(queue.modifiers().contains(Modifiers::SHIFT));
    for index in 0..EVENT_QUEUE_CAPACITY - 1 {
        let event = key_event((index & 0x7fff) as u16, key_state::PRESS);
        assert_eq!(queue.push(event), PushOutcome::Queued);
    }
    assert!(queue.is_full());
    assert_eq!(queue.dropped(), 0);

    assert_eq!(
        queue.push(key_event(key::A, key_state::PRESS)),
        PushOutcome::Dropped
    );
    assert_eq!(queue.dropped(), 1);
    assert_eq!(queue.len(), EVENT_QUEUE_CAPACITY);
    assert_eq!(queue.modifiers(), Modifiers::NONE);

    let mut out = [EventRecord::EMPTY; 4];
    let read = queue.read(&mut out);
    assert_eq!(read.count, 1);
    assert!(read.syn_dropped);
    assert_eq!(out[0].who, 7);
    assert_eq!(out[0].event.type_, EventType::Syn.as_u16());
    assert_eq!(out[0].event.code, syn::SYN_DROPPED);
    assert_eq!(out[0].event.sec, 12);
    assert_eq!(out[0].event.usec, 34);
    assert_eq!(queue.len(), EVENT_QUEUE_CAPACITY);

    let first = queue.pop().expect("queued event");
    assert_eq!(first.event.code, key::SHIFT_LEFT);
}

#[test]
fn timestamp_and_who_are_preserved() {
    let mut queue = EventQueue::with_who(3);
    queue.set_now(11, 22);

    queue.push(key_event(key::A, key_state::PRESS).stamped(5, 6));
    queue.push_at(7, 8, key_event(key::B, key_state::PRESS));
    queue.push_with_who(9, key_event(key::C, key_state::PRESS));
    queue.push_now(key_event(key::D, key_state::PRESS));

    let first = queue.pop().expect("first");
    assert_eq!((first.who, first.event.sec, first.event.usec), (3, 5, 6));
    let second = queue.pop().expect("second");
    assert_eq!((second.who, second.event.sec, second.event.usec), (3, 7, 8));
    let third = queue.pop().expect("third");
    assert_eq!((third.who, third.event.sec, third.event.usec), (9, 0, 0));
    let fourth = queue.pop().expect("fourth");
    assert_eq!(
        (fourth.who, fourth.event.sec, fourth.event.usec),
        (3, 11, 22)
    );
    assert!(queue.pop().is_none());
}

#[test]
fn modifiers_track_press_release_and_caps() {
    let mut queue = EventQueue::with_who(1);
    queue.push(key_event(key::SHIFT_LEFT, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::SHIFT));
    queue.push(key_event(key::CTRL_LEFT, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::CTRL));
    queue.push(key_event(key::ALT_RIGHT, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::ALT));
    queue.push(key_event(key::SHIFT_LEFT, key_state::RELEASE));
    assert!(!queue.modifiers().contains(Modifiers::SHIFT));
    queue.push(key_event(key::SHIFT_LEFT, key_state::REPEAT));
    assert!(!queue.modifiers().contains(Modifiers::SHIFT));

    queue.push(key_event(key::CAPS_LOCK, key_state::PRESS));
    assert!(queue.modifiers().contains(Modifiers::CAPS));
    queue.push(key_event(key::CAPS_LOCK, key_state::RELEASE));
    assert!(queue.modifiers().contains(Modifiers::CAPS));
    queue.push(key_event(key::CAPS_LOCK, key_state::PRESS));
    assert!(!queue.modifiers().contains(Modifiers::CAPS));

    assert_eq!(modifier_for_key(key::SHIFT_RIGHT), Some(Modifiers::SHIFT));
    assert_eq!(modifier_for_key(key::A), None);
}

#[test]
fn ascii_keymap_covers_text_and_controls() {
    assert_eq!(ascii(key::A, Modifiers::NONE), Some(b'a'));
    assert_eq!(ascii(key::A, Modifiers::SHIFT), Some(b'A'));
    assert_eq!(ascii(key::A, Modifiers::CAPS), Some(b'A'));
    assert_eq!(
        ascii(key::A, Modifiers::SHIFT | Modifiers::CAPS),
        Some(b'a')
    );
    assert_eq!(ascii(key::Z, Modifiers::NONE), Some(b'z'));
    assert_eq!(ascii(key::M, Modifiers::SHIFT), Some(b'M'));

    assert_eq!(ascii(key::DIGIT_1, Modifiers::NONE), Some(b'1'));
    assert_eq!(ascii(key::DIGIT_0, Modifiers::NONE), Some(b'0'));
    assert_eq!(ascii(key::DIGIT_9, Modifiers::NONE), Some(b'9'));
    assert_eq!(ascii(key::DIGIT_1, Modifiers::SHIFT), Some(b'!'));
    assert_eq!(ascii(8, Modifiers::SHIFT), Some(b'&'));

    assert_eq!(ascii(key::ENTER, Modifiers::NONE), Some(b'\n'));
    assert_eq!(ascii(key::BACKSPACE, Modifiers::NONE), Some(0x08));
    assert_eq!(ascii(key::SPACE, Modifiers::NONE), Some(b' '));
    assert_eq!(ascii(key::TAB, Modifiers::NONE), Some(b'\t'));
    assert_eq!(ascii(key::ESC, Modifiers::NONE), Some(0x1b));
    assert_eq!(ascii(key::MINUS, Modifiers::SHIFT), Some(b'_'));
    assert_eq!(ascii(key::UP, Modifiers::NONE), None);
    assert_eq!(ascii(key::F1, Modifiers::NONE), None);
}

#[test]
fn key_action_maps_arrows_and_editing() {
    assert_eq!(
        key_action(key::LEFT, Modifiers::NONE),
        Some(KeyAction::Left)
    );
    assert_eq!(
        key_action(key::RIGHT, Modifiers::NONE),
        Some(KeyAction::Right)
    );
    assert_eq!(key_action(key::UP, Modifiers::NONE), Some(KeyAction::Up));
    assert_eq!(
        key_action(key::DOWN, Modifiers::NONE),
        Some(KeyAction::Down)
    );
    assert_eq!(
        key_action(key::HOME, Modifiers::NONE),
        Some(KeyAction::Home)
    );
    assert_eq!(
        key_action(key::DELETE, Modifiers::NONE),
        Some(KeyAction::Delete)
    );
    assert_eq!(
        key_action(key::A, Modifiers::SHIFT),
        Some(KeyAction::Ascii(b'A'))
    );
    assert_eq!(key_action(key::F2, Modifiers::NONE), None);
}
