use std::sync::Arc;
use std::thread;

use lls_in_rust::SpscRing;

#[test]
fn wrap_around_preserves_order() {
    let ring = SpscRing::new(4);
    for i in 0..100 {
        ring.try_push(i).expect("push");
        assert_eq!(ring.try_pop(), Some(i));
    }
    assert!(ring.is_empty());
}

#[test]
fn concurrent_producer_consumer() {
    let ring = Arc::new(SpscRing::new(256));
    let producer_ring = Arc::clone(&ring);
    let total = 50_000usize;
    let producer = thread::spawn(move || {
        for i in 0..total {
            let mut v = i;
            while let Err(back) = producer_ring.try_push(v) {
                v = back;
                std::thread::yield_now();
            }
        }
    });
    for expected in 0..total {
        loop {
            if let Some(v) = ring.try_pop() {
                assert_eq!(v, expected);
                break;
            }
            std::thread::yield_now();
        }
    }
    producer.join().expect("producer");
    assert!(ring.is_empty());
    assert_eq!(ring.capacity(), 256);
}
