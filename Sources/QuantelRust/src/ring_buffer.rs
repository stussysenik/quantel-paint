use std::sync::atomic::{AtomicUsize, Ordering};

/// A simple single-producer / single-consumer lock-free ring buffer.
/// Used to ferry tablet events from the Swift/Wacom thread to the Rust 68k thread.
pub struct TabletRingBuffer {
    buffer: Vec<u64>,
    head: AtomicUsize, // write index
    tail: AtomicUsize, // read index
    capacity: usize,
}

impl TabletRingBuffer {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        buffer.resize(capacity, 0u64);
        Self {
            buffer,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            capacity,
        }
    }

    pub fn push(&mut self, value: u64) -> bool {
        let head = self.head.load(Ordering::Relaxed);
        let next = (head + 1) % self.capacity;
        if next == self.tail.load(Ordering::Acquire) {
            return false; // full
        }
        self.buffer[head] = value;
        self.head.store(next, Ordering::Release);
        true
    }

    pub fn pop(&mut self) -> Option<u64> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None; // empty
        }
        let value = self.buffer[tail];
        let next = (tail + 1) % self.capacity;
        self.tail.store(next, Ordering::Release);
        Some(value)
    }

    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Acquire);
        if head >= tail {
            head - tail
        } else {
            self.capacity - (tail - head)
        }
    }
}
