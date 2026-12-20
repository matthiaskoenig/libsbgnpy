//! Single-call, instance-local buffers. The host never supplies a pointer to Rust.
use std::cell::RefCell;

const MAX_INPUT: usize = 64 * 1024 * 1024;

#[derive(Default)]
enum Buffer {
    #[default]
    Empty,
    Input(Vec<u8>),
    Output(Vec<u8>),
}

thread_local! {
    static BUFFER: RefCell<Buffer> = const { RefCell::new(Buffer::Empty) };
}

#[unsafe(no_mangle)]
pub extern "C" fn sbgn_abi_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn sbgn_request_limit() -> usize {
    MAX_INPUT
}

/// Discard any previous input or output. Zero indicates allocation failure.
#[unsafe(no_mangle)]
pub extern "C" fn sbgn_alloc(len: usize) -> *mut u8 {
    sbgn_release();
    let mut input = Vec::new();
    if len == 0 || len > MAX_INPUT || input.try_reserve_exact(len).is_err() {
        return std::ptr::null_mut();
    }
    input.resize(len, 0);
    let ptr = input.as_mut_ptr();
    BUFFER.set(Buffer::Input(input));
    ptr
}

/// Consume the request once. Returns the response length, or zero on ABI failure.
#[unsafe(no_mangle)]
pub extern "C" fn sbgn_run() -> usize {
    let Buffer::Input(input) = BUFFER.take() else {
        return 0;
    };
    let Ok(json) = String::from_utf8(input) else {
        return 0;
    };
    let output = libsbgn_core::request(&json).into_bytes();
    let len = output.len();
    BUFFER.set(Buffer::Output(output));
    len
}

/// Valid only until the next allocation, run, or release.
#[unsafe(no_mangle)]
pub extern "C" fn sbgn_output() -> *const u8 {
    BUFFER.with_borrow(|buffer| match buffer {
        Buffer::Output(output) => output.as_ptr(),
        _ => std::ptr::null(),
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sbgn_release() {
    BUFFER.set(Buffer::Empty);
}
