# Architecture — LLS-in-rust

```mermaid
flowchart LR
    PROD[Producer thread] -->|try_push| RING[SpscRing: Atomic head/tail + MaybeUninit slots]
    RING -->|try_pop| CONS[Consumer thread]
    CLI[CLI bench] --> RING
```

## Design

- Monotonic `head`/`tail` indices (usize) with slot index `idx & (capacity - 1)`.
- Capacity is a non-zero power of two, enabling bitmask indexing.
- `tail.store(Release)` publishes written slots; consumer `tail.load(Acquire)`
  observes them. `head.store(Release)` frees slots; producer `head.load(Acquire)`
  observes them.
- `MaybeUninit` slots avoid initializing unused capacity; `Drop` drains any
  remaining values so non-`Copy` types are never leaked.
- Safety invariants: exactly one producer writes `tail`/unused slots, exactly
  one consumer writes `head`/reads initialized slots.
