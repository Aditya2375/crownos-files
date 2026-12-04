//! The two inline text edits: renaming an entry (F2) and typing a path (Ctrl+L).

use crownui::prelude::{Cx, Runtime};

use crate::{
    app::{
        listing::{AfterChange, resolve_after_change},
        navigation::open_dir,
        tasks::Task,
        virtual_folder::VirtualFolder,
    },
    state::Store,
    util::typed_path::{Typed, classify, looks_like_path, resolve},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Editing {
    Nothing,
    Rename(usize),
    Path,
}

pub fn start_rename(runtime: &mut Runtime, store: Store, position: usize) {
    let Some(name) = store.folder.with(runtime, |folder| {
        folder.get(position).map(|entry| entry.name.to_string())
    }) else {
        return;
    };
    store.edit_text.set(runtime, name);
    store.editing.set(runtime, Editing::Rename(position));
}

pub fn start_path_edit(runtime: &mut Runtime, store: Store) {
    let path = store.cwd.with(runtime, |dir| dir.display().to_string());
    store.edit_text.set(runtime, path);
    store.editing.set(runtime, Editing::Path);
}

/// Applies the edit in progress: renames the entry or opens the typed folder.
pub fn commit(cx: &mut Cx, store: Store) {
    let editing = store.editing.get(cx);
    if editing == Editing::Nothing {
        return;
    }
    let typed = store.edit_text.get(cx);
    store.editing.set(cx, Editing::Nothing);
    match editing {
        Editing::Rename(position) => rename(cx, store, position, typed),
        Editing::Path => {
            open_typed_path(cx, store, &typed);
        }
        Editing::Nothing => {}
    }
    store.file_area.focus(cx);
}

pub fn cancel(cx: &mut Cx, store: Store) {
    if store.editing.get(cx) != Editing::Nothing {
        store.editing.set(cx, Editing::Nothing);
    }
    store.file_area.focus(cx);
}

fn rename(runtime: &mut Runtime, store: Store, position: usize, typed: String) {
    let Some(path) = store.folder.with(runtime, |folder| {
        folder
            .get(position)
            .filter(|entry| !typed.is_empty() && entry.name != typed)
            .map(|entry| entry.path_in(folder.dir()))
    }) else {
        return;
    };
    store.after_change.update(runtime, |slot| {
        *slot = Some(AfterChange::Select(typed.as_str().into()));
    });
    store.run(
        runtime,
        Task::Rename {
            path,
            name: typed.into(),
        },
    );
}

/// Goes to the place `typed` names, from the location bar or the search box: a folder opens, a
/// file opens its folder with it selected, and nothing there says so in a toast. Returns whether
/// it went anywhere.
pub fn open_typed_path(cx: &mut Cx, store: Store, typed: &str) -> bool {
    let home = store.places.with(cx, |places| places.home.clone());
    // While Search results show, relative paths start from the folder being searched.
    let shown = store.cwd.get(cx);
    let base = match VirtualFolder::of(&shown) {
        Some(VirtualFolder::Search) => store.searching.scope(cx).unwrap_or(shown),
        _ => shown,
    };
    let path = resolve(typed, home.as_deref(), &base);
    match classify(path) {
        Typed::Folder(dir) => open_dir(cx, store, dir.into()),
        Typed::File { parent, name } => {
            store.after_change.update(cx, |slot| {
                *slot = Some(AfterChange::Select(name.to_string_lossy().as_ref().into()));
            });
            open_dir(cx, store, parent.into());
            // Already in that folder: nothing will be listed again to select it.
            resolve_after_change(cx, store);
        }
        Typed::Missing => {
            store
                .toasts
                .show(cx, format!("There is no folder at {}", typed.trim()));
            return false;
        }
    }
    true
}

/// Enter in the search box: a typed path goes there, anything else stays a search.
pub fn submit_search(cx: &mut Cx, store: Store) {
    let typed = store.query.get(cx);
    if !looks_like_path(&typed) {
        return;
    }
    if open_typed_path(cx, store, &typed) {
        store.file_area.focus(cx);
    }
}
