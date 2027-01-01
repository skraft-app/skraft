//! A crash's backtrace as its report says it (docs/io/autosave.md#the-frames-names): the
//! executables shipped carry no symbols, so a frame of theirs says its offset in the executable,
//! `skraft+0x1a2b3c`, which `scripts/symbolicate.sh` turns into a name with the symbols the
//! release published.

use std::backtrace::Backtrace;
use std::collections::HashMap;

/// What a frame without its symbol is called: nothing found, or, in a stripped Mach-O, the one
/// symbol left, its header's, taken for every address.
const NAMELESS: [&str; 2] = ["<unknown>", "__mh_execute_header"];

/// `backtrace`, its frames without a name told by their offset in the executable.
pub fn text(backtrace: &Backtrace) -> String {
    let here = image_base(text as *const () as usize);
    let offset = |address: usize| {
        // The call, not where it returns to, which may be the next function.
        let call = address.checked_sub(1)?;
        let base = image_base(call)?;
        (Some(base) == here).then(|| call - base)
    };
    with_offsets(&backtrace.to_string(), &format!("{backtrace:#}"), offset)
}

/// `short`, a backtrace as written by default, with its nameless frames' offsets: their addresses
/// are read in `full`, the same backtrace in its alternate form, the only one that says them.
fn with_offsets(short: &str, full: &str, offset: impl Fn(usize) -> Option<usize>) -> String {
    let addresses: HashMap<&str, usize> = full
        .lines()
        .filter_map(|line| {
            let (number, rest) = line.trim_start().split_once(": ")?;
            let address = rest.trim_start().strip_prefix("0x")?.split_once(" - ")?.0;
            Some((number, usize::from_str_radix(address, 16).ok()?))
        })
        .collect();
    let frame = |line: &str| {
        let (head, name) = line.split_once(": ")?;
        if !NAMELESS.contains(&name.trim()) {
            return None;
        }
        Some(format!("{head}: skraft+{:#x}", offset(*addresses.get(head.trim_start())?)?))
    };
    short.lines().map(|line| frame(line).unwrap_or_else(|| line.to_owned())).collect::<Vec<_>>().join("\n")
}

/// Where the executable or the library holding `address` was loaded.
#[cfg(unix)]
fn image_base(address: usize) -> Option<usize> {
    let mut info = std::mem::MaybeUninit::<libc::Dl_info>::zeroed();
    // SAFETY: `dladdr` only looks the address up, and fills `info` when it returns non-zero;
    // zeroed, it is valid anyway.
    let found = unsafe { libc::dladdr(address as *const libc::c_void, info.as_mut_ptr()) };
    (found != 0).then(|| unsafe { info.assume_init() }.dli_fbase as usize)
}

/// Where the executable or the library holding `address` was loaded.
#[cfg(windows)]
fn image_base(address: usize) -> Option<usize> {
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleHandleExW,
    };
    let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    let mut module = std::ptr::null_mut();
    // SAFETY: with FROM_ADDRESS the name is an address, only looked up; `module` outlives the call.
    let found = unsafe { GetModuleHandleExW(flags, address as *const u16, &mut module) };
    (found != 0).then_some(module as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nameless_frame_says_its_offset() {
        let short = "   0: __mh_execute_header\n   1: <unknown>\n   2: <unknown>\n   3: skraft::main\n             at ./apps/skraft/src/main.rs:3:1\n  10: <unknown>";
        let full = "   0:        0x100000f54 - __mh_execute_header\n   1:        0x100000a98 - <unknown>\n   2:        0x7ff000010 - <unknown>\n   3:        0x100000b00 - skraft[1a2b]::main\n                               at ./apps/skraft/src/main.rs:3:1\n  10:        0x100000c00 - <unknown>";
        let offset = |address: usize| (address < 0x2_0000_0000).then(|| address - 0x1_0000_0000);
        assert_eq!(
            with_offsets(short, full, offset),
            "   0: skraft+0xf54\n   1: skraft+0xa98\n   2: <unknown>\n   3: skraft::main\n             at ./apps/skraft/src/main.rs:3:1\n  10: skraft+0xc00"
        );
    }

    #[test]
    fn an_image_holds_its_own_code() {
        let here = image_base(text as *const () as usize);
        assert!(here.is_some_and(|base| base < text as *const () as usize));
        assert_eq!(here, image_base(an_image_holds_its_own_code as *const () as usize));
        assert_eq!(image_base(1), None);
    }

    /// The names the std finds are kept: a build with its symbols reads as before.
    #[test]
    fn a_build_with_its_symbols_keeps_its_names() {
        let backtrace = Backtrace::force_capture();
        assert!(text(&backtrace).contains("frames::tests::a_build_with_its_symbols_keeps_its_names"));
    }
}
