//! The open connections, each under the number that compiled code knows it by.
//!
//! As with windows, the number is looked up on every call and is never an address: nothing stops
//! a program from making a value of its own with any number in it, or from keeping the number of
//! a connection that has closed. Such a number finds nothing here, and the call fails. Numbers
//! count up and are never used again.
//!
//! This table and the lock of each connection in it are the only state of connections that
//! threads share (decision 0021). A thread that waits for bytes holds the lock of that connection
//! alone.

use super::Connection;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Every open connection of the program.
static CONNECTIONS: Mutex<Connections> = Mutex::new(Connections {
    last: 0,
    open: BTreeMap::new(),
});

/// The connections and the number given last.
struct Connections {
    /// The number of the newest connection; the first is 1.
    last: i64,
    /// Each by its number.
    open: BTreeMap<i64, Arc<Mutex<Held>>>,
}

/// A connection, or what is left of one that failed.
#[derive(Default)]
struct Held {
    /// The connection, until something fails.
    connection: Option<Connection>,
    /// What failed, until [`take_failure`] hands it over.
    failure: String,
}

/// What `lock` guards. A thread that panicked with it has ended the program already.
fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Connects as [`Connection::open`] does and gives the connection's number, 1 or more, also when
/// that failed: [`failure`] then says why, and [`close`] is needed all the same.
pub(crate) fn open(host: &str, port: u16, limit: f64) -> i64 {
    let held = match Connection::open(host, port, limit) {
        Ok(connection) => Held {
            connection: Some(connection),
            failure: String::new(),
        },
        Err(failure) => Held {
            connection: None,
            failure,
        },
    };
    let mut connections = locked(&CONNECTIONS);
    connections.last += 1;
    let number = connections.last;
    connections.open.insert(number, Arc::new(Mutex::new(held)));
    number
}

/// Closes the connection `number`, if it is open.
pub(crate) fn close(number: i64) {
    // The table's lock is free again before the connection closes.
    let connection = locked(&CONNECTIONS).open.remove(&number);
    drop(connection);
}

/// What `work` gives for the connection `number`, or `None` when it is not open or has failed. A
/// failure of `work` closes the connection and is kept for [`failure`].
pub(crate) fn with<T>(
    number: i64,
    work: impl FnOnce(&mut Connection) -> Result<T, String>,
) -> Option<T> {
    let held = locked(&CONNECTIONS).open.get(&number).map(Arc::clone)?;
    let mut held = locked(&held);
    match work(held.connection.as_mut()?) {
        Ok(result) => Some(result),
        Err(failure) => {
            held.connection = None;
            held.failure = failure;
            None
        }
    }
}

/// How many bytes say what failed in the connection `number`, 0 when nothing did.
pub(crate) fn failure(number: i64) -> usize {
    let held = locked(&CONNECTIONS).open.get(&number).map(Arc::clone);
    held.map_or(0, |held| locked(&held).failure.len())
}

/// Hands over what failed in the connection `number`, once.
pub(crate) fn take_failure(number: i64) -> String {
    let held = locked(&CONNECTIONS).open.get(&number).map(Arc::clone);
    held.map(|held| std::mem::take(&mut locked(&held).failure))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number that no open connection has finds nothing, and closing it does nothing.
    #[test]
    fn numbers_without_a_connection_find_nothing() {
        for number in [i64::MIN, -1, 0, i64::MAX] {
            close(number);
            assert_eq!(with(number, |_| Ok(())), None);
            assert_eq!(failure(number), 0);
            assert_eq!(take_failure(number), "");
        }
    }

    /// A connection that could not be opened keeps the reason until it is asked for.
    #[test]
    fn a_failure_is_handed_over_once() {
        let number = open("127.0.0.1", 9, 0.0);
        assert!(number > 0);
        assert_eq!(with(number, |_| Ok(())), None);
        assert!(failure(number) > 0);
        assert_eq!(
            take_failure(number),
            "a time limit must be more than 0 seconds"
        );
        assert_eq!(failure(number), 0);
        close(number);
    }
}
