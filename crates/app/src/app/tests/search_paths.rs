//! Typing a path in the search box and pressing Enter goes there.

use crowntest::{Role, role, text};

use super::window::{Window, window};
use crate::app::{fixtures::LAUNCH, listing::AfterChange};

fn submit(window: &mut Window, typed: &str) {
    window
        .app
        .focus(role(Role::SearchField))
        .type_text(typed)
        .press_key("Enter")
        .settle();
}

fn current(window: &mut Window) -> std::path::PathBuf {
    window.store.dir(window.app.ui().cx()).to_path_buf()
}

fn query(window: &mut Window) -> String {
    window.store.query.get(window.app.ui().cx())
}

#[test]
fn an_absolute_folder_path_opens_the_folder_and_clears_the_search() {
    let mut window = window();
    let documents = window.dir("Documents");
    submit(&mut window, &documents.display().to_string());
    assert_eq!(current(&mut window), documents.to_path_buf());
    assert_eq!(query(&mut window), "");
}

#[test]
fn a_tilde_path_opens_a_folder_under_home() {
    let mut window = window();
    submit(&mut window, "~/Downloads");
    assert_eq!(current(&mut window), window.dir("Downloads").to_path_buf());
}

#[test]
fn a_relative_path_is_taken_from_the_open_folder() {
    let mut window = window();
    submit(&mut window, "../");
    assert_eq!(current(&mut window), window.dir("Documents").to_path_buf());
    submit(&mut window, "./Launch/Renders");
    assert_eq!(
        current(&mut window),
        window.dir("Documents/Launch/Renders").to_path_buf()
    );
}

#[test]
fn a_file_path_opens_its_folder_with_the_file_selected() {
    let mut window = window();
    std::fs::write(window.dir(LAUNCH).join("keynote.pdf"), "x").expect("a file");
    submit(&mut window, "./keynote.pdf");
    assert_eq!(current(&mut window), window.dir(LAUNCH).to_path_buf());
    assert_eq!(window.selected(), ["keynote.pdf"]);
    assert_eq!(query(&mut window), "");
}

#[test]
fn a_file_in_another_folder_opens_that_folder_and_selects_it() {
    let mut window = window();
    std::fs::write(window.dir("Documents").join("todo.txt"), "x").expect("a file");
    submit(&mut window, "~/Documents/todo.txt");
    assert_eq!(current(&mut window), window.dir("Documents").to_path_buf());
    let pending = window
        .store
        .after_change
        .with(window.app.ui().cx(), Clone::clone);
    assert_eq!(pending, Some(AfterChange::Select("todo.txt".into())));
}

#[test]
fn a_path_with_nothing_there_shows_the_same_toast_as_the_location_bar() {
    let mut window = window();
    window
        .app
        .focus(role(Role::SearchField))
        .type_text("/no/such/place")
        .settle();
    window.app.press_key("Enter").advance_ms(16);
    assert!(window.shows(text("There is no folder at /no/such/place")));
    // Nowhere to go: the search stays as it was, the typed path kept for fixing.
    assert_eq!(query(&mut window), "/no/such/place");
}

#[test]
fn a_plain_word_keeps_searching() {
    let mut window = window();
    submit(&mut window, "Render");
    assert_eq!(query(&mut window), "Render");
    assert!(window.last_search().is_some());
}
