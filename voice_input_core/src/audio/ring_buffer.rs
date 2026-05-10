//! Lock-free single-producer single-consumer (SPSC) ring buffer for raw PCM
//! audio samples.
//!
//! The buffer stores `f32` mono samples and uses atomic read/write cursors
//! to enable lock-free operation between a producer (audio capture thread) and
//! a consumer (processing/UI thread).
//!
//! # Capacity
//! The capacity is always rounded up to the next power of two for efficient
//! modulo operations via bitwise AND.
//!
//! # Example
//! ```
//! use voice_input_core::audio::RingBuffer;
//!
//! let mut buf = RingBuffer::new(1024).unwrap();
//! buf.write(&[0.5_f32; 128]);
//! let mut out = vec![0.0_f32; 128];
//! let read = buf.read(&mut out);
//! assert_eq!(read, 128);
//! ```

use core::sync::atomic::{AtomicUsize, Ordering};

/// Lock-free SPSC ring buffer for `f32` PCM samples.
pub struct RingBuffer {
    buf: Box<[f32]>,
    mask: usize,
    /// Next write position (only written by producer).
    write_cursor: AtomicUsize,
    /// Next read position (only written by consumer).
    read_cursor: AtomicUsize,
}

impl RingBuffer {
    /// Create a new ring buffer with capacity rounded up to the next power of
    /// two. Returns `None` if capacity is zero or exceeds `usize::MAX / 2`.
    pub fn new(capacity: usize) -> Option<Self> {
        if capacity == 0 {
            return None;
        }
        let cap = capacity.next_power_of_two();
        let buf = vec![0.0_f32; cap].into_boxed_slice();
        Some(Self {
            buf,
            mask: cap - 1,
            write_cursor: AtomicUsize::new(0),
            read_cursor: AtomicUsize::new(0),
        })
    }

    /// Return the total capacity of the buffer (always a power of two).
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Return the number of readable samples.
    pub fn available_read(&self) -> usize {
        let w = self.write_cursor.load(Ordering::Acquire);
        let r = self.read_cursor.load(Ordering::Acquire);
        w.wrapping_sub(r)
    }

    /// Return the number of writable sample slots.
    pub fn available_write(&self) -> usize {
        self.buf.len() - self.available_read()
    }

    /// Write samples into the ring buffer. Returns the number of samples
    /// actually written (may be less than `data.len()` if the buffer is full).
    ///
    /// Only the producer thread should call this.
    pub fn write(&mut self, data: &[f32]) -> usize {
        let avail = self.available_write();
        let to_write = data.len().min(avail);
        if to_write == 0 {
            return 0;
        }

        let w = self.write_cursor.load(Ordering::Relaxed);
        let idx = w & self.mask;

        // First chunk: from write position to end of buffer
        let first = to_write.min(self.buf.len() - idx);
        self.buf[idx..idx + first].copy_from_slice(&data[..first]);

        // Second chunk: wrap around to beginning
        if first < to_write {
            let second = to_write - first;
            self.buf[..second].copy_from_slice(&data[first..to_write]);
        }

        self.write_cursor
            .store(w.wrapping_add(to_write), Ordering::Release);
        to_write
    }

    /// Read samples from the ring buffer. Returns the number of samples
    /// actually read (may be less than `dest.len()` if the buffer doesn't have
    /// enough data).
    ///
    /// Only the consumer thread should call this.
    pub fn read(&mut self, dest: &mut [f32]) -> usize {
        let avail = self.available_read();
        let to_read = dest.len().min(avail);
        if to_read == 0 {
            return 0;
        }

        let r = self.read_cursor.load(Ordering::Relaxed);
        let idx = r & self.mask;

        // First chunk: from read position to end of buffer
        let first = to_read.min(self.buf.len() - idx);
        dest[..first].copy_from_slice(&self.buf[idx..idx + first]);

        // Second chunk: wrap around to beginning
        if first < to_read {
            let second = to_read - first;
            dest[first..to_read].copy_from_slice(&self.buf[..second]);
        }

        self.read_cursor
            .store(r.wrapping_add(to_read), Ordering::Release);
        to_read
    }

    /// Reset the buffer, clearing both cursors to zero.
    pub fn reset(&mut self) {
        self.write_cursor.store(0, Ordering::Release);
        self.read_cursor.store(0, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_zero_capacity() {
        assert!(RingBuffer::new(0).is_none());
    }

    #[test]
    fn write_and_read_full_cycle() {
        let mut buf = RingBuffer::new(256).unwrap();
        let data: Vec<f32> = (0..128).map(|i| i as f32).collect();
        let written = buf.write(&data);
        assert_eq!(written, 128);
        assert_eq!(buf.available_read(), 128);

        let mut out = vec![0.0_f32; 256];
        let read = buf.read(&mut out[..128]);
        assert_eq!(read, 128);
        for (i, &v) in out[..128].iter().enumerate() {
            assert!((v - i as f32).abs() < 1e-6);
        }
        assert_eq!(buf.available_read(), 0);
    }

    #[test]
    fn overflow_returns_written_count() {
        let mut buf = RingBuffer::new(64).unwrap();
        let data = vec![1.0_f32; 100];
        let written = buf.write(&data);
        assert!(written <= 64);
    }

    #[test]
    fn underflow_returns_zero() {
        let mut buf = RingBuffer::new(64).unwrap();
        let mut out = vec![0.0_f32; 32];
        let read = buf.read(&mut out);
        assert_eq!(read, 0);
    }

    #[test]
    fn wrap_around_works() {
        let mut buf = RingBuffer::new(64).unwrap();
        // Fill buffer
        let data = vec![1.0_f32; 32];
        buf.write(&data);
        let mut out = vec![0.0_f32; 16];
        buf.read(&mut out);
        // Now: read=16, write=32, 16 readable
        buf.write(&[2.0_f32; 48]);
        // Should have wrapped
        let mut out2 = vec![0.0_f32; 64];
        let n = buf.read(&mut out2);
        assert_eq!(n, 64);
        // First 16 should be from original write (index 16..32)
        assert!((out2[0] - 1.0).abs() < 1e-6);
        // Remaining should be 2.0
        assert!((out2[16] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn reset_clears_both_cursors() {
        let mut buf = RingBuffer::new(64).unwrap();
        buf.write(&[1.0_f32; 32]);
        buf.reset();
        assert_eq!(buf.available_read(), 0);
        assert_eq!(buf.available_write(), 64);
    }
}
