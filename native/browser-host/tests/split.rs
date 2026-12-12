use enderloom_browser_host::{Focus, Key, Side, Split, Update};

fn user_layout() -> Split {
    Split::new(1018, 0.61, Side::Right).unwrap()
}

fn dragging() -> Split {
    let mut pane = user_layout();
    assert!(pane.begin(7, 900, Focus::Content));
    pane.moved(7, 970);
    let preview = pane.preview();
    assert!(preview.redraw && !preview.save);
    assert_eq!(pane.left(), 680);
    assert_eq!(pane.saved_ratio(), 0.61);
    pane.moved(7, 985);
    pane
}

fn assert_restored(mut pane: Split, result: Update) {
    assert_eq!(
        result,
        Update {
            redraw: true,
            save: false,
            focus: Some(Focus::Content)
        }
    );
    assert_eq!(pane.left(), 610);
    assert_eq!(pane.saved_ratio(), 0.61);
    assert_eq!(pane.preview(), Update::default());
    assert_eq!(pane.release(7, 0), Update::default());
}

#[test]
fn pointer_cancel() {
    let mut s = dragging();
    let result = s.cancel(7);
    assert_restored(s, result);
}

#[test]
fn lost_capture_keeps_divider_focus() {
    let mut s = user_layout();
    assert!(s.begin(7, 900, Focus::Divider));
    s.moved(7, 970);
    s.preview();
    assert_eq!(
        s.cancel(7),
        Update {
            redraw: true,
            save: false,
            focus: Some(Focus::Divider)
        }
    );
    assert_eq!(s.left(), 610);
    assert_eq!(s.cancel(7), Update::default());
}

#[test]
fn escape() {
    let mut s = dragging();
    let result = s.key(Key::Escape);
    assert_restored(s, result);
}

#[test]
fn foreign_pointer_does_not_steal_drag() {
    let mut s = dragging();
    assert!(!s.begin(8, 0, Focus::Divider));
    s.moved(8, 0);
    assert_eq!(s.release(8, 0), Update::default());
    assert_eq!(s.cancel(8), Update::default());
    assert_eq!(s.left(), 680);
    assert!(s.release(7, 960).save);
    assert_eq!(s.left(), 670);
}

#[test]
fn release_overrides_pending_move() {
    let mut s = dragging();
    assert_eq!(
        s.release(7, 960),
        Update {
            redraw: true,
            save: true,
            focus: Some(Focus::Content)
        }
    );
    assert_eq!(s.preview(), Update::default());
    assert_eq!(s.left(), 670);
    let reopened = Split::new(1018, s.saved_ratio(), s.browser()).unwrap();
    assert_eq!(reopened.left(), s.left());
}

#[test]
fn zero_edge_clamps_instead_of_resetting() {
    let mut s = dragging();
    assert!(s.release(7, 290).save);
    assert_eq!(s.left(), 260);
}

#[test]
fn stationary_click_does_not_save() {
    let mut s = user_layout();
    s.begin(7, 900, Focus::Content);
    assert_eq!(
        s.release(7, 900),
        Update {
            focus: Some(Focus::Content),
            ..Update::default()
        }
    );
}

#[test]
fn coalesced_burst_redraws_once_and_commits_once() {
    let mut s = user_layout();
    s.begin(7, 900, Focus::Content);
    for i in 1..=250 {
        s.moved(7, 900 + i / 5);
    }
    assert_eq!(s.left(), 610);
    assert_eq!(
        s.preview(),
        Update {
            redraw: true,
            ..Update::default()
        }
    );
    assert_eq!(s.left(), 660);
    assert_eq!(s.saved_ratio(), 0.61);
    assert_eq!(
        s.release(7, 950),
        Update {
            redraw: false,
            save: true,
            focus: Some(Focus::Content)
        }
    );
    assert_eq!(s.saved_ratio(), 0.66);
}

fn key(input: Key, left: u32, browser: Side) {
    let mut s = user_layout();
    assert_eq!(
        s.key(input),
        Update {
            redraw: true,
            save: true,
            focus: Some(Focus::Divider)
        }
    );
    assert_eq!((s.left(), s.browser()), (left, browser));
}

#[test]
fn space_resets() {
    key(Key::Reset, 500, Side::Right);
}
#[test]
fn arrow_left() {
    key(Key::StepLeft, 590, Side::Right);
}
#[test]
fn shift_arrow_right() {
    key(Key::LargeRight, 690, Side::Right);
}
#[test]
fn home() {
    key(Key::Home, 260, Side::Right);
}
#[test]
fn end() {
    key(Key::End, 740, Side::Right);
}
#[test]
fn enter_swaps() {
    key(Key::Swap, 610, Side::Left);
}

#[test]
fn focus_loss_rolls_back_without_stealing_focus() {
    let mut s = dragging();
    assert_eq!(s.key(Key::Swap), Update::default());
    assert_eq!(
        s.blur(),
        Update {
            redraw: true,
            ..Update::default()
        }
    );
    assert_eq!((s.left(), s.browser()), (610, Side::Right));
}

#[test]
fn narrow_and_unusual_inputs_stay_bounded() {
    assert!(Split::new(337, 0.5, Side::Left).is_none());
    assert!(Split::new(1018, f64::NAN, Side::Left).is_none());
    let mut s = user_layout();
    assert!(s.begin(7, i32::MIN, Focus::Divider));
    assert!(s.release(7, i32::MAX).save);
    assert_eq!(s.left(), 740);
    assert!(!s.key(Key::StepRight).save);
    assert!(s.key(Key::LargeLeft).save);
    assert_eq!(s.left(), 660);
}
