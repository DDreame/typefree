//! Console demo of the voice input core pipeline.
//!
//! Uses the mock speech recognizer and prints:
//! - Live RMS bar visualization
//! - Transcription updates (partial and final)
//!
//! This demo does not require any platform-specific APIs and can run on any
//! host that supports the `mock` feature.
//!
//! ```sh
//! cargo run --example console_demo --features mock
//! ```

use std::io::{self, Write};
use std::thread;
use std::time::Duration;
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
    println!("=== Voice Input Core — Console Demo ===\n");
    println!("Using mock speech recognizer.");
    println!("Press Ctrl+C to quit.\n");

    // Create the engine
    let engine = match VoiceEngine::new("zh-CN") {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Failed to create engine: {}", e);
            return;
        }
    };

    println!("Language: {}", engine.get_language());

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

    // Simulate recording: generate synthetic sine wave PCM data
    println!("\nStarting recording simulation...\n");

    engine.start_recording();

    let sample_rate = 16000;
    let duration_secs = 3;
    let total_samples = sample_rate * duration_secs;
    let chunk_size = 512;

    let frequency = 440.0; // A4

    let start_time = std::time::Instant::now();

    for chunk_start in (0..total_samples).step_by(chunk_size) {
        let mut samples = Vec::with_capacity(chunk_size);
        for i in 0..chunk_size {
            let sample_idx = chunk_start + i;
            let t = sample_idx as f32 / sample_rate as f32;
            let val = (2.0 * std::f32::consts::PI * frequency * t).sin() * 0.5;
            samples.push(val);
        }

        engine.feed_pcm(&samples);

        // Poll and render meter at ~15 Hz
        if chunk_start % (sample_rate / 15) as usize == 0 {
            let bars = engine.poll_meter();
            let bar_str = render_bars(&bars);
            let elapsed = start_time.elapsed();
            print!(
                "\r  [{:3.1}s] RMS: {}",
                elapsed.as_secs_f32(),
                bar_str
            );
            io::stdout().flush().unwrap();
        }

        thread::sleep(Duration::from_millis(15));
    }

    println!("\n");
    engine.stop_recording();

    // Let final transcription arrive
    thread::sleep(Duration::from_millis(200));

    // Show final state
    println!("\nFinal state: {:?}", engine.state());
    println!("\nDemo complete.");
}
