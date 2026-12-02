# Rust migration plan: app (Ruby)

1 package, 9 source files (711 lines), 8 test files, 0 UI files, grouped into 3 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 2 | 1 | 0 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `lib/text/` | 681 | 26 | 3 | 6 | magnus | String offsets and slicing (169); Regex features the `regex` crate lacks (13); Null references (60) |

### `lib/text/`

681 lines in 7 files, wave 0, priority 26, readiness 3, bridge **magnus**.

- Leaf: imports no other unit.
- 6 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- String offsets and slicing x169: `lib/text/double_metaphone.rb:19`, `lib/text/double_metaphone.rb:22`, `lib/text/double_metaphone.rb:34`
- Regex features the `regex` crate lacks x13: `lib/text/metaphone.rb:33`, `lib/text/metaphone.rb:42`, `lib/text/metaphone.rb:45`
- Null references x60: `lib/text/double_metaphone.rb:35`, `lib/text/double_metaphone.rb:55`, `lib/text/double_metaphone.rb:146`
- Dynamic typing x17: `lib/text/double_metaphone.rb:16`, `lib/text/double_metaphone.rb:41`, `lib/text/double_metaphone.rb:45`
- Callback-shaped APIs x11: `lib/text/levenshtein.rb:62`, `lib/text/levenshtein.rb:72`, `lib/text/levenshtein.rb:97`
- Integer width and overflow x6: `lib/text/double_metaphone.rb:23`, `lib/text/double_metaphone.rb:24`, `lib/text/double_metaphone.rb:30`
- Insertion-ordered maps and object keys x5: `lib/text/metaphone.rb:79`, `lib/text/metaphone.rb:85`, `lib/text/porter_stemming.rb:14`
- Division and modulo x1: `lib/text/white_similarity.rb:50`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. app (`.`, portable, 8 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `lib/text/` | caution | 681 | 3 | magnus | String offsets and slicing (169); Regex features the `regex` crate lacks (13) |
| 1 | `lib/text.rb` | ready | 7 | 100 | magnus | - |
| 2 | `workload.rb` | ready | 23 | 85 | magnus | String offsets and slicing (5); Callback-shaped APIs (4) |

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Python `//` and `%` floor toward negative infinity (the remainder takes the sign of the divisor); Rust `/` and `%` truncate. `div_euclid` and `rem_euclid` equal the floor forms only for a positive divisor (`7.div_euclid(-2)` is -3, Python's `7 // -2` is -4): write `q = a / b; if a % b != 0 && (a < 0) != (b < 0) { q - 1 }` and `r = a % b; if r != 0 && (r < 0) != (b < 0) { r + b }`, and record negative divisors. C division by zero is undefined.
- **Null references** (Medium): Any reference may be null in the source: decide per parameter whether it is `Option` and what null means, instead of mapping every value to `Option`.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
