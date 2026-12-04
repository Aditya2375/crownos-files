//! The two-finger swipe over the files that goes back and forward.

use crowntest::{Role, role};
use crownui::prelude::{Point, Vector};

use super::window::{Window, window};
use crate::app::fixtures::LAUNCH;

/// Where the fingers rest: in the middle of the files, clear of the sidebar and the toolbar.
fn over_files(_: &mut Window) -> Point {
    Point::new(700.0, 400.0)
}

fn swipe(window: &mut Window, dx: f32, steps: u32) {
    let at = over_files(window);
    window
        .app
        .finger_scroll(at, Vector::new(dx, 0.5), steps)
        .finger_lift(at)
        .settle();
}

fn in_documents() -> Window {
    let mut window = window();
    window
        .app
        .click(role(Role::Button).name("Documents"))
        .settle();
    window.engine_commands();
    window
}

fn back_is_disabled(window: &mut Window) -> bool {
    window
        .app
        .find(role(Role::Button).name("Back"))
        .states
        .disabled
}

#[test]
fn a_long_swipe_toward_the_start_goes_back() {
    let mut window = in_documents();
    assert!(!back_is_disabled(&mut window));
    swipe(&mut window, -12.0, 9);
    assert_eq!(window.store.dir(window.app.ui().cx()), window.dir(LAUNCH));
    assert!(back_is_disabled(&mut window));
}

#[test]
fn a_long_swipe_toward_the_end_goes_forward_again() {
    let mut window = in_documents();
    swipe(&mut window, -12.0, 9);
    swipe(&mut window, 12.0, 9);
    assert_eq!(
        window.store.dir(window.app.ui().cx()),
        window.dir("Documents")
    );
}

#[test]
fn letting_go_early_stays_where_it_is() {
    let mut window = in_documents();
    swipe(&mut window, -12.0, 4);
    assert_eq!(
        window.store.dir(window.app.ui().cx()),
        window.dir("Documents")
    );
}

#[test]
fn a_swipe_with_no_history_does_nothing() {
    let mut window = window();
    assert!(back_is_disabled(&mut window));
    swipe(&mut window, -12.0, 20);
    assert_eq!(window.store.dir(window.app.ui().cx()), window.dir(LAUNCH));
    swipe(&mut window, 12.0, 20);
    assert_eq!(window.store.dir(window.app.ui().cx()), window.dir(LAUNCH));
}
