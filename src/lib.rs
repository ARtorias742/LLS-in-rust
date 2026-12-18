//! Low-latency systems primitives in Rust.
//!
//! Provides a lock-free single-producer/single-consumer (SPSC) ring buffer
//! suitable for passing messages between two threads with bounded latency.

pub mod ring_buffer;

pub use ring_buffer::SpscRing;
