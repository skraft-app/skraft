//! Where the changes of shared components go (docs/model/twins.md): the rule Stretch and the
//! generators share, after OpenCutList's (its stretch's md5 of section deltas, its slice's twin
//! groups). Occurrences of one component taking one change are **twins**: they keep sharing a
//! component. The change most of them take is made in place — under « all occurrences », or when
//! nothing else places the component —, the others each go to one copy their twins share.

use std::hash::Hash;

use crate::ops::Scope;
use crate::{FastMap, FastSet, Id};

/// A number keyed to a millionth (of a millimetre for a length): what tells two changes or
/// two results apart, the float noise of a computation left out.
pub(crate) fn micro(x: f64) -> i64 {
    (x * 1e6).round() as i64
}

/// The changes a gesture makes to components, by a key naming each change of each component
/// (the component in it: two components never share one), and where each went (`V`).
pub(crate) struct Twins<K, V> {
    scope: Scope,
    /// Per change, how many times the gesture reaches it; per component, its changes in the
    /// order met.
    counts: FastMap<K, usize>,
    changes: FastMap<Id, Vec<K>>,
    /// Per component, how many times the whole document places it (every path).
    placed: FastMap<Id, usize>,
    /// The components the gesture reaches somewhere unchanged: none of their changes may be made
    /// in place.
    kept: FastSet<Id>,
    /// What each change went to.
    made: FastMap<K, V>,
}

impl<K: Clone + Eq + Hash, V> Twins<K, V> {
    /// For a gesture of scope `scope`, in a document placing each component `placed` times.
    pub(crate) fn new(scope: Scope, placed: FastMap<Id, usize>) -> Self {
        Twins { scope, counts: FastMap::default(), changes: FastMap::default(), placed, kept: FastSet::default(), made: FastMap::default() }
    }

    /// The change `key` of the component `c`, reached once more.
    pub(crate) fn count(&mut self, c: Id, key: K) {
        *self.counts.entry(key.clone()).or_default() += 1;
        let changes = self.changes.entry(c).or_default();
        if !changes.contains(&key) {
            changes.push(key);
        }
    }

    /// `c` reached unchanged; false when it already was.
    pub(crate) fn keep(&mut self, c: Id) -> bool {
        self.kept.insert(c)
    }

    /// Where the change `key` went, once made.
    pub(crate) fn made(&self, key: &K) -> Option<&V> {
        self.made.get(key)
    }

    pub(crate) fn set_made(&mut self, key: K, v: V) {
        self.made.insert(key, v);
    }

    /// Is the change `key` of `c` made in place, `c` itself changed? The change most of its
    /// reaches take (the first met on a tie), when `c` is not reached unchanged too, and under
    /// « all occurrences » or when nothing else places `c`; else it goes to a copy.
    pub(crate) fn in_place(&self, c: Id, key: &K) -> bool {
        let Some(changes) = self.changes.get(&c) else { return false };
        let main = changes.iter().max_by_key(|k| (self.counts[*k], std::cmp::Reverse(changes.iter().position(|x| x == *k))));
        let reached: usize = changes.iter().map(|k| self.counts[k]).sum();
        let elsewhere = self.placed.get(&c).copied().unwrap_or(0) > reached;
        main == Some(key) && !self.kept.contains(&c) && (self.scope == Scope::All || !elsewhere)
    }
}
