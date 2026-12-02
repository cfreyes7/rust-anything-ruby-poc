## `levenshtein-rs` in Rust

![levenshtein-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `lib/text/levenshtein.rb` (Ruby) |
| Comparison | exact |
| Recorded cases matched | 2024 / 2024 |
| Speedup, call included | 18x (geometric mean) |
| Fallback to the original | 0.0% (0 of 2024 recorded cases) |
| Switched on | not switched by `enable` |
| End state | bindings: the bindings stay as public API: version and document them |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `distance` | 2024 | 36.6 µs | 2.0 µs | 18x |

Measured with `rust-anything report` on Intel(R) Core(TM) i5-1035G4 CPU @ 1.10GHz, 8 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
