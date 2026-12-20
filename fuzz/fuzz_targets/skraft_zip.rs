//! A `.skraft` file's bytes as they are: the ZIP layer first (docs/tests.md#fuzzing).
#![no_main]

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| skraft_fuzz::open(bytes));
