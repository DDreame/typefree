#include <cstdarg>
#include <cstdint>
#include <cstdlib>
#include <ostream>
#include <new>

/// Opaque handle to a `VoiceEngine` instance.
struct EngineHandle;

extern "C" {

/// Create a new voice engine with the given language tag.
///
/// Returns a heap-allocated engine handle, or null on error.
/// The caller must call `voice_engine_destroy` to free.
EngineHandle *voice_engine_new(const char *language);

/// Destroy a voice engine and free its memory.
void voice_engine_destroy(EngineHandle *handle);

/// Start recording.
void voice_engine_start_recording(const EngineHandle *handle);

/// Feed PCM samples to the engine.
///
/// `samples` is a pointer to an array of `f32` values, `len` is the count.
void voice_engine_feed_pcm(const EngineHandle *handle, const float *samples, uintptr_t len);

/// Stop recording and finalize recognition.
void voice_engine_stop_recording(const EngineHandle *handle);

/// Poll the current meter bar amplitudes.
///
/// `bars_out` must point to a buffer of 5 `f32` values.
void voice_engine_poll_meter(const EngineHandle *handle, float *bars_out);

/// Get the current language tag.
///
/// Returns a null-terminated C string. The caller must free it with
/// `voice_string_free`.
char *voice_engine_get_language(const EngineHandle *handle);

/// Set the current language tag.
///
/// Returns 0 on success, non-zero on error (invalid BCP-47 tag).
int32_t voice_engine_set_language(const EngineHandle *handle, const char *tag);

/// Free a string returned by any `voice_engine_*` function.
void voice_string_free(char *s);

/// Get the current engine state as an integer:
/// 0=Idle, 1=Recording, 2=Transcribing, 3=Refining, 4=Done, 5=Error
int32_t voice_engine_get_state(const EngineHandle *handle);

/// Reset the engine to idle state.
void voice_engine_reset(const EngineHandle *handle);

}  // extern "C"
