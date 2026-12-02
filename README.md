# rust-anything × Ruby: an end-to-end POC

Porting two functions of a real third-party Ruby gem to Rust with
[rust-anything](https://github.com/erkamyaman/rust-anything), and checking that the port behaves
exactly like the original, bugs included.

![POC results](docs/card.png)

**Target:** the [`text`](https://rubygems.org/gems/text) gem 1.3.1 (pure Ruby, MIT):
`Text::Soundex.soundex` and `Text::Levenshtein.distance`.
**Workload:** fuzzy deduplication of 600 customer names with typos (`app/workload.rb`).

## Results

| Check | Soundex | Levenshtein |
| --- | --- | --- |
| `diff` against the recording | 236/236, exact | 2,024/2,024, exact |
| `gate` (fmt, clippy, tests, no `unsafe`, anti-cheat checks) | passed | passed |
| Own differential fuzz, 2 seeds × 100k inputs, hostile Unicode | 200,000/200,000 | all match except `Rational` (see Limits) |
| The gem's own test suite with Rust loaded | 51 tests, 30,844 assertions, 0 failures | same |
| `bench`, per call, Ruby→Rust crossing included (median of 5) | **20.9x** (range 8.9–25.3x) | **18.7x** (range 13.5–20.3x) |

End to end, `ruby workload.rb` went from **4.83 s to 0.51 s (9.0–9.5x)** with identical output.
Measured on an Intel i5-1035G4 laptop (8 threads), Ruby 3.3.14, Rust 1.100.1, in Docker on
Windows. The laptop's clock varies a lot between runs, hence the ranges.

`profile` changed the plan: **89% of the time was in `soundex`**, not in Levenshtein (5%).

## What it took

- **Real inputs.** With untyped Ruby parameters, the generated inputs were weak: 12 cases for
  Soundex, and 208 for Levenshtein that all raised. `tools/gen_inputs.rb` writes realistic ones
  (the gem's test data, names with typos, `ß`/`ﬁ`/`İ`, odd `max_distance` values).
- **Keeping the original's quirks.** `distance(a, b, -1)` returns `-1`, `max_distance = 0.5`
  returns `0.5`, `false` means no maximum, and a Float maximum can raise `NoMethodError`
  (`Float#upto`). The port reproduces Ruby's Integer/Float/bignum comparisons, including NaN and
  `-0.0`.
- **Checking the checker.** `selftest` has no Ruby original, so `tools/mutants.sh` plants six
  wrong ports. One survived (returning `x` above a fractional maximum) and showed a gap in the
  recording, now covered. Another proved to be an equivalent mutant: 0 differences in 100k inputs.
  `tools/difffuzz.rb` found the `-0.0` bug that the recording had missed.
- **Two fixes to rust-anything** (`patches/`, upstream PRs [#1245](https://github.com/erkamyaman/rust-anything/pull/1245) and [#1246](https://github.com/erkamyaman/rust-anything/pull/1246)): a Ruby `module_function :a` /
  `:a_longer` pair made `bridge` stop with "defined twice", and the generated `lib.rs` of every
  Ruby crate without `--batch` failed `gate`'s clippy check on unused imports.

## Limits found

- `include Text::Levenshtein` (mixin calls) still runs Ruby: the generated wrapper replaces
  `Text::Levenshtein.distance` only.
- A `Rational` `max_distance` is refused by the bridge (`TypeError`) before it reaches Rust; Ruby
  accepts it.
- Binary or invalid UTF-8 strings raise a different error class (`EncodingError` instead of
  `Encoding::UndefinedConversionError`/`ArgumentError`). ISO-8859-1 matches. JSON recordings
  cannot hold these strings.
- For Ruby, `gate`'s held-out inputs and `fuzz` do not run, which is why the custom fuzz and
  mutation scripts exist.

## Reproduce

The repository is mounted at `/work/poc`, the path the scripts and reports use.

```sh
docker build -f docker/Dockerfile -t ra-poc .
docker run -d --name ra-poc -v "$PWD:/work/poc" ra-poc sleep infinity

# build both ports (tools/build.sh also works around second-precision mtimes on Windows bind mounts)
docker exec ra-poc bash -c 'cd app/rust && for c in soundex-rs levenshtein-rs; do bash /work/poc/tools/build.sh $c; done'
docker exec ra-poc bash -c 'cd app/rust && rust-anything gate soundex-rs && rust-anything gate levenshtein-rs'
docker exec ra-poc bash -c 'cd app/rust && rust-anything bench soundex-rs && rust-anything bench levenshtein-rs'
docker exec ra-poc bash -c 'cd app && hyperfine -w 1 "ruby workload.rb" "ruby workload_rust.rb"'
docker exec ra-poc ruby tools/difffuzz.rb          # differential fuzz (SEED=n to change it)
docker exec ra-poc bash tools/mutants.sh           # planted wrong ports
docker exec ra-poc ruby tools/probe.rb             # mixin routing and string encodings
```

To re-record from scratch: `ruby tools/gen_inputs.rb app`, then
`rust-anything record app/rust/<crate> --inputs app/rust/<crate>/inputs.jsonl`.

## Layout

| Path | What |
| --- | --- |
| `app/` | Copy of the gem, the workload (`workload.rb`, `workload_rust.rb`) |
| `app/rust/<crate>/src/port.rs` | The hand-written ports (the rest of the crate is generated) |
| `app/rust/<crate>/cases.jsonl` | The recording: what the original returned or raised |
| `app/rust/<crate>/report/` | `rust-anything report` output |
| `app/rust/audit.jsonl` | Every gate run, including the failing ones before the fixes |
| `tools/` | Input generator, differential fuzz, mutation scripts |
| `patches/` | The two rust-anything fixes |
| `docs/INFORME-ES.md` | Full report, in Spanish |
| `docs/analyze-plan.md` | `rust-anything analyze` output |

## License

MIT for this repository's own files (`LICENSE`). The `text` gem keeps its own MIT license
(`app/COPYING.txt`).

Thanks to Erkam Yaman for rust-anything.
