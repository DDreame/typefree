# Architecture

## Overview

`voice_input_core` is a platform-agnostic Rust library that serves as the shared
foundation for a voice-typing application targeting macOS, Windows, iOS, and Android.

## Crate Dependency Graph

```
┌─────────────────────────────────────────────────┐
│                   Platform UI                    │
│         (SwiftUI / WinUI / Jetpack Compose)       │
└──────────────┬──────────────────────────────────┘
               │ FFI / JNI
┌──────────────▼──────────────────────────────────┐
│              voice_input_core_ffi                │
│         C-compatible wrappers (cbindgen)          │
└──────────────┬──────────────────────────────────┘
               │
┌──────────────▼──────────────────────────────────┐
│              voice_input_core                    │
│  ┌─────────┐ ┌────────┐ ┌──────────┐            │
│  │ audio   │ │ speech │ │ language │            │
│  │ meter   │ │ traits │ │ store    │            │
│  └─────────┘ └────────┘ └──────────┘            │
│  ┌─────────┐ ┌────────┐ ┌──────────┐            │
│  │ input   │ │ llm    │ │ events   │            │
│  │ paste   │ │ client │ │ bus      │            │
│  └─────────┘ └────────┘ └──────────┘            │
└──────┬──────────┬──────────┬────────────────────┘
       │          │          │
┌──────▼──┐ ┌─────▼───┐ ┌───▼──────────┐
│  Apple  │ │ Windows │ │   Android    │
│  crate  │ │  crate  │ │    crate     │
└─────────┘ └─────────┘ └──────────────┘
```

## Data Flow

### Audio Recording → Visual Metering

```
Microphone → OS Audio API → PCM f32 samples
                                │
                                ▼
                         ┌──────────────┐
                         │  RingBuffer   │  Lock-free SPSC
                         │  (8192 samp)  │
                         └──────┬───────┘
                                │
                                ▼
                         ┌──────────────┐
                         │   RmsMeter   │  Rolling RMS (256 window)
                         │  dBFS output │
                         └──────┬───────┘
                                │
                                ▼
                         ┌──────────────┐
                         │  Envelope    │  Attack/Release + Jitter
                         │  Follower    │
                         └──────┬───────┘
                                │
                                ▼
                         ┌──────────────┐
                         │ [f32; 5]     │  5 weighted bar amplitudes
                         │ bars → UI    │  polled at ~30 Hz
                         └──────────────┘
```

### Speech Recognition → Transcription

```
PCM samples → SpeechRecognizer::feed_audio()
                   │
                   ├── mock: MockRecognizer (testing/demos)
                   │         Returns dummy transcripts
                   │
                   └── sys (platform crates):
                         ├── Apple: SFSpeechRecognizer
                         ├── Windows: System.Speech / Azure
                         └── Android: SpeechRecognizer intent
                   │
                   ▼
           on_result callback
           (text: String, is_final: bool)
                   │
                   ▼
            ┌──────────────┐
            │  EventBus    │  StateChanged / TranscriptionUpdate
            └──────┬───────┘
                   │
                   ▼
            ┌──────────────┐
            │  LLM Client  │  Optional: conservative proofreading
            │  Refinement  │  (homophones, mixed EN/ZH)
            └──────────────┘
```

### Safe Paste (CJK Context)

```
paste_text(text)
  │
  ├── 1. Clipboard::read()  →  save current content
  │
  ├── 2. InputMethodManager::is_cjk_active()
  │       └── true → switch_to_ascii()
  │
  ├── 3. Clipboard::write(text)
  │
  ├── 4. PasteSimulator::simulate_paste()  (Ctrl+V / Cmd+V)
  │
  ├── 5. Wait (100ms delay / completion signal)
  │
  ├── 6. If switched → restore_previous()
  │
  └── 7. Clipboard::write(saved)  →  restore original
```

## Ownership & Thread Safety

```
VoiceEngine (Arc<> accessible)
  ├── Arc<EventBus>               RwLock<Vec<Subscriber>>
  ├── Arc<dyn LanguageStore>      Send + Sync
  ├── Arc<RwLock<AudioMeter>>     Mutates on feed_pcm / poll_meter
  ├── Arc<RwLock<Box<dyn SpeechRecognizer>>>
  └── Arc<RwLock<VoiceInputState>>
```

All mutable state is behind `Arc<RwLock<>>`, making the engine `Send + Sync`
for use across FFI boundaries.

## Porting to a New Platform

1. Create a new crate: `voice_input_core_yourplatform`
2. Add it to the workspace `Cargo.toml`
3. Implement these traits:
   - `speech::SpeechRecognizer` — system speech-to-text
   - `language::LanguageStore` — persistence layer
   - `input::InputMethodManager` — IME detection/switching
   - `input::Clipboard` — clipboard read/write
   - `input::PasteSimulator` — paste keystroke injection
4. Wire them into a `VoiceEngine` instance
5. Expose via FFI if needed

## Feature Flags

| Flag | Description |
|------|-------------|
| `std` | Enable std library (default) |
| `alloc` | Enable heap allocations |
| `mock` | Mock speech recognizer for testing |
| `sys-standalone` | Placeholder system recognizer |
| `async` | LLM refinement client |
