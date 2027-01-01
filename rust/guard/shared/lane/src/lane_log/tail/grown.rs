// WHAT A READER MAKES OF A LOG'S ROWS, KEPT AND ADDED TO. The logs only grow, so a reader that sorts a log's lines (each repair's ejections, the
// last owed line of each) has every line but the last few sorted from its reading before. It went through all of them at each pick of the
// lane's runner, some 0.2 s of a processor over 110,000 lines (S3538). Here what it made is kept with how many rows it was made of, and the
// rows added since are put to it alone.
//
// KEPT FOR THE KEPT ROWS ALONE ([`super::read`]): rows read whole, as a command's are, are gone through once and nothing is held. A log that
// was parsed again from its start is another log's rows, told by [`Rows::log`]. An unended last line is put to a copy, never to what is kept.
// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches

use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::Rows;

// What is kept: the log it was made of, how many of its rows, and what was made.
type Made<T> = (Arc<()>, usize, Arc<T>);

// One reader's, of the one log its process follows.
pub struct Grown<T>(Mutex<Option<Made<T>>>);

impl<T: Clone + Default> Default for Grown<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Default> Grown<T> {
    // Nothing made yet.
    #[must_use]
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    // What `add` makes of `rows`, each put to it with its number, in order.
    pub fn of(&self, rows: &Rows, add: fn(&mut T, usize, &Value)) -> Arc<T> {
        let put = |made: &mut Arc<T>, from: usize, to: usize| {
            if from < to {
                let made = Arc::make_mut(made);
                (from..to).for_each(|n| add(made, n, &rows[n]));
            }
        };
        let whole = rows.len() - usize::from(rows.unended);
        let mut made = Arc::default();
        let Some(log) = &rows.log else {
            put(&mut made, 0, rows.len());
            return made;
        };
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let same = kept.take_if(|k| Arc::ptr_eq(&k.0, log) && k.1 <= whole);
        // a reading older than what is kept is made by itself, and the newer stays
        let older = same.is_none() && kept.as_ref().is_some_and(|k| Arc::ptr_eq(&k.0, log));
        let from;
        (from, made) = same.map_or((0, made), |k| (k.1, k.2));
        put(&mut made, from, whole);
        if !older {
            *kept = Some((Arc::clone(log), whole, Arc::clone(&made)));
        }
        drop(kept);
        put(&mut made, whole, rows.len());
        made
    }
}

#[cfg(test)]
mod tests;
