//! # voice_input_core_ffi
//!
//! C-compatible FFI wrappers for the `voice_input_core` library.
//!
//! All functions use opaque pointer types (`*mut VoiceEngine`) and C-compatible
//! types. Memory management follows Rust ownership rules — the caller is
//! responsible for freeing returned strings and destroying engine handles.
//!
//! ## Generated Headers
//! Run `cbindgen` to generate a C header:
//! ```sh
//! cargo build --features cbindgen
//! ```
//! Output: `target/voice_input_core_ffi.h`

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use voice_input_core::{VoiceEngine, VoiceInputState};

/// Opaque handle to a `VoiceEngine` instance.
pub struct EngineHandle(*mut VoiceEngine);

/// Create a new voice engine with the given language tag.
///
/// Returns a heap-allocated engine handle, or null on error.
/// The caller must call `voice_engine_destroy` to free.
#[no_mangle]
pub extern "C" fn voice_engine_new(language: *const c_char) -> *mut EngineHandle {
    let lang = unsafe {
        if language.is_null() {
            return std::ptr::null_mut();
        }
        match CStr::from_ptr(language).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return std::ptr::null_mut(),
        }
    };

    match VoiceEngine::new(&lang) {
        Ok(engine) => {
            let handle = Box::new(EngineHandle(Box::into_raw(Box::new(engine))));
            Box::into_raw(handle)
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// Destroy a voice engine and free its memory.
#[no_mangle]
pub extern "C" fn voice_engine_destroy(handle: *mut EngineHandle) {
    if handle.is_null() {
        return;
    }
    unsafe {
        let handle = Box::from_raw(handle);
        let _engine = Box::from_raw(handle.0);
    }
}

/// Start recording.
#[no_mangle]
pub extern "C" fn voice_engine_start_recording(handle: *const EngineHandle) {
    if handle.is_null() {
        return;
    }
    let engine = unsafe { &*(*handle).0 };
    engine.start_recording();
}

/// Feed PCM samples to the engine.
///
/// `samples` is a pointer to an array of `f32` values, `len` is the count.
#[no_mangle]
pub extern "C" fn voice_engine_feed_pcm(
    handle: *const EngineHandle,
    samples: *const f32,
    len: usize,
) {
    if handle.is_null() || samples.is_null() || len == 0 {
        return;
    }
    let engine = unsafe { &*(*handle).0 };
    let data = unsafe { std::slice::from_raw_parts(samples, len) };
    engine.feed_pcm(data);
}

/// Stop recording and finalize recognition.
#[no_mangle]
pub extern "C" fn voice_engine_stop_recording(handle: *const EngineHandle) {
    if handle.is_null() {
        return;
    }
    let engine = unsafe { &*(*handle).0 };
    engine.stop_recording();
}

/// Poll the current meter bar amplitudes.
///
/// `bars_out` must point to a buffer of 5 `f32` values.
#[no_mangle]
pub extern "C" fn voice_engine_poll_meter(handle: *const EngineHandle, bars_out: *mut f32) {
    if handle.is_null() || bars_out.is_null() {
        return;
    }
    let engine = unsafe { &*(*handle).0 };
    let bars = engine.poll_meter();
    unsafe {
        std::ptr::copy_nonoverlapping(bars.as_ptr(), bars_out, 5);
    }
}

/// Get the current language tag.
///
/// Returns a null-terminated C string. The caller must free it with
/// `voice_string_free`.
#[no_mangle]
pub extern "C" fn voice_engine_get_language(handle: *const EngineHandle) -> *mut c_char {
    if handle.is_null() {
        return std::ptr::null_mut();
    }
    let engine = unsafe { &*(*handle).0 };
    let lang = engine.get_language();
    CString::new(lang).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// Set the current language tag.
///
/// Returns 0 on success, non-zero on error (invalid BCP-47 tag).
#[no_mangle]
pub extern "C" fn voice_engine_set_language(
    handle: *const EngineHandle,
    tag: *const c_char,
) -> i32 {
    if handle.is_null() || tag.is_null() {
        return -1;
    }
    let engine = unsafe { &*(*handle).0 };
    let tag_str = match unsafe { CStr::from_ptr(tag).to_str() } {
        Ok(s) => s,
        Err(_) => return -1,
    };
    match engine.set_language(tag_str) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Free a string returned by any `voice_engine_*` function.
#[no_mangle]
pub extern "C" fn voice_string_free(s: *mut c_char) {
    if s.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(s);
    }
}

/// Get the current engine state as an integer:
/// 0=Idle, 1=Recording, 2=Transcribing, 3=Refining, 4=Done, 5=Error
#[no_mangle]
pub extern "C" fn voice_engine_get_state(handle: *const EngineHandle) -> i32 {
    if handle.is_null() {
        return -1;
    }
    let engine = unsafe { &*(*handle).0 };
    match engine.state() {
        VoiceInputState::Idle => 0,
        VoiceInputState::Recording => 1,
        VoiceInputState::Transcribing(_) => 2,
        VoiceInputState::Refining => 3,
        VoiceInputState::Done => 4,
        VoiceInputState::Error(_) => 5,
    }
}

/// Reset the engine to idle state.
#[no_mangle]
pub extern "C" fn voice_engine_reset(handle: *const EngineHandle) {
    if handle.is_null() {
        return;
    }
    let engine = unsafe { &*(*handle).0 };
    engine.reset();
}
