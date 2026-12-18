Feature: Low-latency SPSC ring buffer

  Scenario: FIFO ordering with wrap-around
    Given an SPSC ring buffer with capacity 4
    When a producer pushes 100 sequential messages while a consumer pops them
    Then the consumer receives every message in order

  Scenario: Full buffer applies backpressure
    Given an SPSC ring buffer with capacity 2
    When the producer pushes two items
    Then a third push returns the item back to the producer
