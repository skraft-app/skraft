//! A `.skraft` file's entries, put into a ZIP as they come: what is mutated is their JSON, which
//! the ZIP's checksums and compression would otherwise keep the fuzzer from reaching
//! (docs/tests.md#fuzzing). Three mutations in four keep the JSON valid
//! ([`skraft_fuzz::mutate_json`]), the fourth is libFuzzer's, on the bytes.
#![no_main]

libfuzzer_sys::fuzz_target!(|input: &[u8]| skraft_fuzz::open(&skraft_fuzz::zip_of(input)));

libfuzzer_sys::fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {
    if seed % 4 != 0
        && let Some(out) = skraft_fuzz::mutate_json(&data[..size], max_size, seed)
    {
        data[..out.len()].copy_from_slice(&out);
        return out.len();
    }
    libfuzzer_sys::fuzzer_mutate(data, size, max_size)
});
