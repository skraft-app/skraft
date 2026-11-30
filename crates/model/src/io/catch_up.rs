//! The format's revisions while it stays at version 1 (docs/io/file-format.md#revisions):
//! each step brings a document's JSON from one revision to the next, before it is read as a
//! `Document`. Test builds only: the module goes, steps and counter, at 0.1.0
//! (docs/decisions/0065-format-revisions-during-test-builds.md).

use serde_json::Value;

/// One step: the document's JSON at revision `n`, brought to `n + 1`.
pub(crate) type Step = fn(&mut Value);

/// The steps, in order: `STEPS[n]` brings revision `n` to `n + 1`. A step is added, never
/// changed nor removed, each with a file of its revision in the tests.
const STEPS: &[Step] = &[];

/// The revision this build writes, and the newest it reads.
pub const REVISION: u32 = STEPS.len() as u32;

/// Whether a document at `revision` needs steps.
pub(crate) fn behind(revision: u32) -> bool {
    STEPS.get(revision as usize).is_some()
}

/// `document`, written at `revision`, brought to [`REVISION`].
pub(crate) fn catch_up(revision: u32, document: &mut Value) {
    catch_up_with(STEPS, revision, document);
}

fn catch_up_with(steps: &[Step], revision: u32, document: &mut Value) {
    for step in steps.iter().skip(revision as usize) {
        step(document);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn push(document: &mut Value, n: u32) {
        document["steps"].as_array_mut().unwrap().push(n.into());
    }

    #[test]
    fn steps_from_the_files_revision_on() {
        let steps: &[Step] = &[|d| push(d, 0), |d| push(d, 1), |d| push(d, 2)];
        for (from, ran) in [(0, json!([0, 1, 2])), (1, json!([1, 2])), (3, json!([]))] {
            let mut document = json!({ "steps": [] });
            catch_up_with(steps, from, &mut document);
            assert_eq!(document["steps"], ran, "from {from}");
        }
    }
}
