//! Which column a table is sorted by.

use std::cmp::Ordering;

use gpui::{App, ElementId, Entity, Window};

use super::TableHead;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Sorting for a table: a click on a heading sorts by its column, again reverses it, and a third
/// time clears it. Kept under `id`, from `initial`.
pub fn use_sort<K: Clone + PartialEq + 'static>(
    id: impl Into<ElementId>,
    initial: Option<(K, SortDirection)>,
    window: &mut Window,
    cx: &mut App,
) -> TableSort<K> {
    let store = window.use_keyed_state((id.into(), "sort"), cx, |_, _| initial);
    let by = store.read(cx).clone();
    TableSort { store, by }
}

/// See [`use_sort`].
pub struct TableSort<K: 'static> {
    store: Entity<Option<(K, SortDirection)>>,
    by: Option<(K, SortDirection)>,
}

impl<K: Clone + PartialEq + 'static> TableSort<K> {
    /// The column sorted by, and which way.
    pub fn by(&self) -> Option<&(K, SortDirection)> {
        self.by.as_ref()
    }

    /// Puts `rows` in order; `compare` compares two by a column. Equal ones keep theirs.
    pub fn sort<T>(&self, rows: &mut [T], compare: impl Fn(&K, &T, &T) -> Ordering) {
        match &self.by {
            Some((key, SortDirection::Asc)) => rows.sort_by(|a, b| compare(key, a, b)),
            Some((key, SortDirection::Desc)) => rows.sort_by(|a, b| compare(key, b, a)),
            None => {}
        }
    }

    /// Makes `head` the heading of column `key`.
    pub fn head(&self, key: K, head: TableHead) -> TableHead {
        let now = self.by.as_ref().filter(|(by, _)| *by == key).map(|by| by.1);
        let next = match now {
            None => Some((key, SortDirection::Asc)),
            Some(SortDirection::Asc) => Some((key, SortDirection::Desc)),
            Some(SortDirection::Desc) => None,
        };
        let store = self.store.clone();
        head.sort_direction(now).on_sort(move |window, cx| {
            store.update(cx, |by, _| *by = next.clone());
            window.refresh();
        })
    }
}
