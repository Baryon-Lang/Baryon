//! Work shared by every core of the machine.

use crate::Database;
use std::sync::atomic::{AtomicUsize, Ordering};
use types::TypeDb;

/// Runs `query` on each of `items` on every core at once, so that asking for it again finds its
/// result ready. Each thread works on its own handle to the database; `salsa` shares the results
/// between them (roadmap 2.2.2). A thread takes the next item when it is done with one, since one
/// function may take a hundred times as long as another.
pub(super) fn on_every_core<T: Sync>(
    database: &Database,
    items: &[T],
    query: impl Fn(&dyn TypeDb, &T) + Sync,
) {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(items.len());
    if threads < 2 {
        return;
    }
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let handle = database.clone();
            let (next, query) = (&next, &query);
            scope.spawn(move || {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    query(&handle, item);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn each_item_is_done_once() {
        for count in [0, 2, 3, 500] {
            let items: Vec<usize> = (0..count).collect();
            let done = Mutex::new(Vec::new());
            on_every_core(&Database::default(), &items, |_, &item| {
                done.lock().unwrap().push(item);
            });
            let mut done = done.into_inner().unwrap();
            done.sort_unstable();
            // On one core nothing is done ahead of time.
            assert!(
                done == items || (done.is_empty() && cores() < 2),
                "{done:?}"
            );
        }
    }

    /// How many cores this machine has.
    fn cores() -> usize {
        std::thread::available_parallelism().map_or(1, usize::from)
    }

    #[test]
    fn one_item_is_left_to_the_caller() {
        on_every_core(&Database::default(), &[1], |_, _| {
            panic!("started a thread")
        });
    }
}
