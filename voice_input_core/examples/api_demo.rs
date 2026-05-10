//! Console demo using the real OpenAI-compatible Whisper API with live microphone input.
//!
//! Records from your default microphone, then sends the audio to
//! `http://localhost:8000/v1/audio/transcriptions` for transcription.
//!
//! Make sure your Docker Whisper server is running:
//!
//! ```sh
//! docker run -d -p 8000:8000 --name whisper-server fedirz/faster-whisper-server:latest-cpu
//! ```
//!
//! Then run this demo:
//!
//! ```sh
//! cargo run --example api_demo --features api
//! ```

use crossbeam_channel::{bounded, Receiver};
use std::io::{self, Write};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use voice_input_core::audio::AudioRecorder;
use voice_input_core::events::VoiceEvent;
use voice_input_core::VoiceEngine;

/// Render 5 vertical bars as ASCII art.
fn render_bars(bars: &[f32; 5]) -> String {
    let bar_chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max_level = bar_chars.len() as f32 - 1.0;

    let mut out = String::new();
    for &amplitude in bars {
        let level = (amplitude * max_level).round() as usize;
        let level = level.min(bar_chars.len() - 1);
        out.push(bar_chars[level]);
        out.push(' ');
    }
    out
}

fn main() {
    println!("=== Voice Input Core — Live Microphone + API Demo ===\n");
    println!("Using OpenAI-compatible transcription API at http://localhost:8000");
    println!("Make sure the Docker Whisper server is running!\n");

    // Initialize audio recorder first to check if a mic is available.
    let recorder = match AudioRecorder::new() {
        Ok(r) => {
            println!(
                "🎤 Audio device found: {} ({} Hz, {} ch)",
                r.device_name(),
                r.sample_rate(),
                r.channels()
            );
            r
        }
        Err(e) => {
            eprintln!("❌ No microphone found: {}", e);
            eprintln!(
                "   Mac mini has no built-in mic. Connect AirPods, headphones, or a USB mic."
            );
            return;
        }
    };

    // Create the engine
    let engine = match VoiceEngine::new("zh-CN") {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create engine: {}", e);
            return;
        }
    };

    println!("Language: {}\n", engine.get_language());

    // Subscribe to events
    engine.subscribe(|event| {
        match event {
            VoiceEvent::StateChanged(state) => {
                println!("  [STATE] {:?}", state);
            }
            VoiceEvent::TranscriptionUpdate { text, is_final } => {
                if *is_final {
                    println!("\n  [FINAL] {}", text);
                } else {
                    println!("  [PARTIAL] {}", text);
                }
            }
            VoiceEvent::Warning(msg) => {
                eprintln!("  [WARN] {}", msg);
            }
            VoiceEvent::Error(msg) => {
                eprintln!("  [ERROR] {}", msg);
            }
            _ => {}
        }
    });

    println!("\n🎙️  Press Enter to start recording...");
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    engine.start_recording();

    // Channel for audio samples from recorder callback → main loop
    let (tx, rx): (crossbeam_channel::Sender<Vec<f32>>, Receiver<Vec<f32>>) = bounded(256);

    // Start microphone capture in its own thread
    let handle = recorder
        .start(move |samples| {
            let _ = tx.try_send(samples.to_vec());
        })
        .expect("Failed to start recording");

    println!("\n🔴  Recording... Press Enter to stop.");

    // Meter + audio processing loop (all on the main thread)
    let start = std::time::Instant::now();
    let stdin_available = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let stdin_available_clone = stdin_available.clone();

    // Spawn a thread to watch for Enter key
    thread::spawn(move || {
        let mut buf = String::new();
        let _ = io::stdin().read_line(&mut buf);
        stdin_available_clone.store(false, std::sync::atomic::Ordering::Relaxed);
    });

    while stdin_available.load(std::sync::atomic::Ordering::Relaxed) {
        // Drain any pending audio chunks and feed to engine
        while let Ok(chunk) = rx.try_recv() {
            engine.feed_pcm(&chunk);
        }

        let bars = engine.poll_meter();
        let bar_str = render_bars(&bars);
        let elapsed = start.elapsed();
        print!("\r  [{:3.1}s] RMS: {}", elapsed.as_secs_f32(), bar_str);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(50));
    }

    // Drain remaining samples
    while let Ok(chunk) = rx.try_recv() {
        engine.feed_pcm(&chunk);
    }

    println!("\n");

    // Stop recording
    println!("Stopping recording and sending to API...");
    handle.stop();
    engine.stop_recording();

    // Wait for API response and final transcription to arrive
    println!("Waiting for API response...");
    thread::sleep(Duration::from_secs(5));

    // Show final state
    println!("\nFinal state: {:?}", engine.state());
    println!("\nDemo complete.");
}
