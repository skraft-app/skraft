//! The fuzzing of the `.skraft` file (docs/tests.md#fuzzing): what the app does with a file that
//! came from anyone — read it, its view and its picture, then mesh its solids — shared by the
//! targets, which differ only in how they make the file's bytes.

use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::sync::Arc;

use skraft_model::{ComponentKind, Document};
use zip::write::SimpleFileOptions;

/// Opens `bytes` as the app opens a file. Refusing it is fine; panicking, aborting, running out
/// of memory or time is what the fuzzer reports. A kernel panic counts too, although the
/// desktop app catches it: on the web, it aborts the app.
///
/// With `SKRAFT_FUZZ_REPORT` set, says on stderr how far each input went: refused (and why), or
/// read with so many solids meshed out of so many — to see what a corpus reaches.
pub fn open(bytes: &[u8]) {
    let report = std::env::var_os("SKRAFT_FUZZ_REPORT").is_some();
    let _ = Document::file_view(bytes);
    let _ = Document::file_thumbnail(Cursor::new(bytes));
    let doc = match Document::read_file(bytes) {
        Ok((doc, _)) => doc,
        Err(e) => {
            if report {
                eprintln!("skraft-fuzz: refused: {e}");
            }
            return;
        }
    };
    let (mut meshed, mut failed) = (HashSet::new(), 0);
    for c in doc.components() {
        let ComponentKind::Part(p) = &c.kind else { continue };
        for solid in std::iter::once(p.shape()).chain(p.bodies.iter().map(|b| &b.solid)) {
            if meshed.insert(Arc::as_ptr(solid)) && solid.display().is_err() {
                failed += 1;
            }
        }
    }
    if report {
        eprintln!("skraft-fuzz: read: {} solids meshed, {failed} failed", meshed.len() - failed);
    }
}

/// What starts an entry in `skraft_entries`'s input: `\0@@ <name>\n` then its bytes, up to the
/// next one. `scripts/fuzz.sh` writes the seeds' entries so.
pub const MARK: &[u8] = b"\0@@ ";

/// The entries `input` holds, by name, in order; what comes before the first [`MARK`], and an
/// entry without a name, left out.
pub fn entries(input: &[u8]) -> Vec<(&str, &[u8])> {
    let mut starts: Vec<usize> = input.windows(MARK.len()).enumerate().filter(|(_, w)| *w == MARK).map(|(i, _)| i).collect();
    starts.push(input.len());
    let mut out = Vec::new();
    for pair in starts.windows(2) {
        let entry = &input[pair[0] + MARK.len()..pair[1].max(pair[0] + MARK.len())];
        let Some(end) = entry.iter().position(|&b| b == b'\n') else { continue };
        let Ok(name) = std::str::from_utf8(&entry[..end]) else { continue };
        out.push((name, &entry[end + 1..]));
    }
    out
}

/// The ZIP of the entries `input` holds, stored as they are; an entry whose name repeats one
/// left out.
pub fn zip_of(input: &[u8]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in entries(input) {
        if zip.start_file(name, stored).is_ok() {
            let _ = zip.write_all(bytes);
        }
    }
    zip.finish().map(Cursor::into_inner).unwrap_or_default()
}

/// `skraft_entries`'s mutation, aware of the JSON: one of the input's JSON entries read, one of
/// its values changed so that it stays JSON — a number pushed to an extreme or taken from
/// elsewhere in the entry (an id of another thing), a string swapped, an array item dropped,
/// doubled or moved, a key dropped, a subtree copied over another — and the input written
/// again. Byte mutations break the JSON at once, and the reading stops at its syntax: these
/// reach the document's checks and the kernel. `None` when the input has no JSON entry that
/// reads, or the result would pass `max`: libFuzzer's own mutation then.
pub fn mutate_json(input: &[u8], max: usize, seed: u32) -> Option<Vec<u8>> {
    let mut rng = Rng(u64::from(seed) | 1 << 32);
    let entries = entries(input);
    let json: Vec<usize> = (0..entries.len()).filter(|&i| entries[i].0.ends_with(".json")).collect();
    let at = *json.get(rng.below(json.len().max(1)))?;
    let mut value: serde_json::Value = serde_json::from_slice(entries[at].1).ok()?;
    let mut pool = Pool::default();
    pool.gather(&value);
    let nodes = count(&value);
    for _ in 0..1 + rng.below(3) {
        let mut k = rng.below(nodes);
        if let Some(node) = nth(&mut value, &mut k) {
            change(node, &pool, &mut rng);
        }
    }
    let mut out = Vec::with_capacity(input.len());
    for (i, (name, bytes)) in entries.iter().enumerate() {
        out.extend_from_slice(MARK);
        out.extend_from_slice(name.as_bytes());
        out.push(b'\n');
        if i == at {
            out.extend_from_slice(&serde_json::to_vec(&value).ok()?);
        } else {
            out.extend_from_slice(bytes);
        }
    }
    (out.len() <= max).then_some(out)
}

/// A xorshift: the mutation is libFuzzer's seed's alone, so that a run replays.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// In `0..n` (`n` > 0).
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// The entry's own numbers, strings and subtrees, to put elsewhere in it.
#[derive(Default)]
struct Pool {
    numbers: Vec<serde_json::Number>,
    strings: Vec<String>,
    subtrees: Vec<serde_json::Value>,
}

impl Pool {
    /// At most this many of each, the first met: enough to cross ids, little to copy.
    const MOST: usize = 512;

    fn gather(&mut self, v: &serde_json::Value) {
        use serde_json::Value::*;
        match v {
            Number(n) if self.numbers.len() < Self::MOST => self.numbers.push(n.clone()),
            String(s) if self.strings.len() < Self::MOST => self.strings.push(s.clone()),
            Array(items) => items.iter().for_each(|i| self.gather(i)),
            Object(map) => map.values().for_each(|i| self.gather(i)),
            _ => {}
        }
        if matches!(v, Array(_) | Object(_)) && self.subtrees.len() < Self::MOST / 8 {
            self.subtrees.push(v.clone());
        }
    }
}

/// How many values `v` holds, itself included.
fn count(v: &serde_json::Value) -> usize {
    use serde_json::Value::*;
    1 + match v {
        Array(items) => items.iter().map(count).sum(),
        Object(map) => map.values().map(count).sum(),
        _ => 0,
    }
}

/// The `k`th value of `v`, depth first, itself the 0th.
fn nth<'a>(v: &'a mut serde_json::Value, k: &mut usize) -> Option<&'a mut serde_json::Value> {
    use serde_json::Value::*;
    if *k == 0 {
        return Some(v);
    }
    *k -= 1;
    match v {
        Array(items) => items.iter_mut().find_map(|i| nth(i, k)),
        Object(map) => map.values_mut().find_map(|i| nth(i, k)),
        _ => None,
    }
}

/// The values a number is pushed to: the edges of what a file can hold and of what a kernel
/// computes on.
const EXTREMES: [f64; 10] = [0.0, -0.0, 1.0, -1.0, 1e-300, 5e-324, 1e15, -1e15, 1e308, -1e308];

/// `v` changed once, `pool` giving what is taken from elsewhere.
fn change(v: &mut serde_json::Value, pool: &Pool, rng: &mut Rng) {
    use serde_json::{Number, Value::*};
    let pick = |rng: &mut Rng, n: usize| rng.below(n);
    // A subtree copied over this value, whatever it is.
    if rng.below(8) == 0 && !pool.subtrees.is_empty() {
        *v = pool.subtrees[pick(rng, pool.subtrees.len())].clone();
        return;
    }
    match v {
        Number(n) => {
            *v = match rng.below(5) {
                0 if !pool.numbers.is_empty() => Number(pool.numbers[pick(rng, pool.numbers.len())].clone()),
                1 => Number(Number::from([u64::MAX, i64::MAX as u64, u32::MAX as u64, 1 << 53][pick(rng, 4)])),
                2 => Number(Number::from([-1i64, i64::MIN, i32::MIN as i64][pick(rng, 3)])),
                3 => n.as_f64().map(|f| f + [1.0, -1.0, 1e-9, f * 1e-6][pick(rng, 4)]).and_then(Number::from_f64).map_or(Null, Number),
                _ => Number::from_f64(EXTREMES[pick(rng, EXTREMES.len())]).map_or(Null, Number),
            }
        }
        String(s) => match rng.below(3) {
            0 if !pool.strings.is_empty() => *s = pool.strings[pick(rng, pool.strings.len())].clone(),
            1 => s.clear(),
            _ => *s = s.repeat(1 + rng.below(64)),
        },
        Array(items) if !items.is_empty() => {
            let i = pick(rng, items.len());
            match rng.below(5) {
                0 => drop(items.remove(i)),
                1 => items.insert(i, items[i].clone()),
                2 => {
                    let j = pick(rng, items.len());
                    items.swap(i, j);
                }
                3 => items.truncate(i),
                _ => items.reverse(),
            }
        }
        Object(map) if !map.is_empty() => {
            let key = map.keys().nth(pick(rng, map.len())).cloned().expect("in the map");
            match rng.below(3) {
                0 => drop(map.remove(&key)),
                1 => drop(map.insert(key, Null)),
                _ => {
                    let other = map.values().nth(pick(rng, map.len())).cloned().expect("in the map");
                    map.insert(key, other);
                }
            }
        }
        Bool(b) => *b = !*b,
        _ => *v = [Null, Bool(true), Array(Vec::new()), Object(Default::default())][pick(rng, 4)].clone(),
    }
}
