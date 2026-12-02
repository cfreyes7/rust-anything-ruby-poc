#!/bin/bash
cd /work/poc/app/rust; f=levenshtein-rs/src/port.rs
for e in 's/e = Some(if e.is_none() { i + 1 } else { big_int });/e = Some(i + 1);/' 's/Some(v) if gt(v, max) => Ok(max_value.clone()),//'; do
  cp $f /tmp/p.bak; sed -i "$e" $f; bash /work/poc/tools/build.sh levenshtein-rs >/dev/null 2>&1
  echo "== mutante: $e"; (cd /work/poc && SEED=1 ruby tools/difffuzz.rb | grep -v Rational)
  cp /tmp/p.bak $f
done
bash /work/poc/tools/build.sh levenshtein-rs >/dev/null; rust-anything diff levenshtein-rs | tail -1
