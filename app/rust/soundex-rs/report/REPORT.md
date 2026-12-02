## `soundex-rs` in Rust

![soundex-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `lib/text/soundex.rb` (Ruby) |
| Comparison | exact |
| Recorded cases matched | 236 / 236 |
| Speedup, call included | 21x (geometric mean) |
| Fallback to the original | 0.0% (0 of 236 recorded cases) |
| Switched on | not switched by `enable` |
| End state | bindings: the bindings stay as public API: version and document them |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `soundex` | 236 | 13.1 µs | 609 ns | 21x |

Measured with `rust-anything report` on Intel(R) Core(TM) i5-1035G4 CPU @ 1.10GHz, 8 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
