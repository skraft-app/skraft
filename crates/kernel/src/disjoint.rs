//! Disjoint sets (a union-find): elements `0..n` joined into sets, each read by its
//! representative — faces joined by their edges into shells, facets into faces.

// Without the engine, only the stretch joins: the grouping is for the importers and exporters.
#![cfg_attr(not(feature = "engine"), allow(dead_code))]

/// Elements `0..n` in disjoint sets, each alone at first.
pub(crate) struct DisjointSets {
    parent: Vec<usize>,
}

impl DisjointSets {
    pub(crate) fn new(n: usize) -> DisjointSets {
        DisjointSets { parent: (0..n).collect() }
    }

    /// The representative of `i`'s set, the same for all its elements until the next union
    /// (the path halved on the way).
    pub(crate) fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    /// Joins the sets of `a` and `b`.
    pub(crate) fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.parent[a] = b;
    }

    /// The sets, each by its elements ascending, in the order of their smallest elements.
    pub(crate) fn groups(&mut self) -> Vec<Vec<usize>> {
        let mut index: Vec<Option<usize>> = vec![None; self.parent.len()];
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for i in 0..self.parent.len() {
            let root = self.find(i);
            let k = *index[root].get_or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[k].push(i);
        }
        groups
    }
}

#[cfg(test)]
mod tests {
    use super::DisjointSets;

    #[test]
    fn joined_elements_share_a_set() {
        let mut sets = DisjointSets::new(7);
        sets.union(5, 1);
        sets.union(3, 6);
        sets.union(1, 3);
        sets.union(6, 5);
        assert_eq!(sets.find(1), sets.find(6));
        assert_ne!(sets.find(0), sets.find(1));
        assert_eq!(sets.groups(), vec![vec![0], vec![1, 3, 5, 6], vec![2], vec![4]]);
    }

    #[test]
    fn no_element_no_set() {
        assert!(DisjointSets::new(0).groups().is_empty());
    }
}
