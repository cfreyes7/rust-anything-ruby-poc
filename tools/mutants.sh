#!/bin/bash
# Mutacion manual: cada mutante debe hacer FALLAR diff. Restaura port.rs siempre.
cd /work/poc/app/rust
run() { # crate, descripcion, sed-expr
  local c=$1 d=$2 e=$3 f=$1/src/port.rs
  cp $f /tmp/port.bak
  sed -i "$e" $f
  if cmp -s $f /tmp/port.bak; then echo "NO APLICO  $c | $d"; cp /tmp/port.bak $f; return; fi
  bash /work/poc/tools/build.sh $c >/dev/null 2>&1
  local out; out=$(rust-anything diff $c 2>&1 | tail -1)
  cp /tmp/port.bak $f
  if [[ "$out" =~ ^([0-9]+)/([0-9]+)\ cases\ match && ${BASH_REMATCH[1]} == ${BASH_REMATCH[2]} ]]; then echo "NO DETECTADO $c | $d | $out"; else echo "detectado  $c | $d | $out"; fi
}
run soundex-rs "upcase solo ASCII (sin ß->SS)" 's/ch.to_uppercase()/ch.to_lowercase()/'
run soundex-rs "H/W ya no reinician el codigo" 's/last = None;/{}/'
run soundex-rs "Array con no-String devuelve nil" 's/_ => Err("NoMethodError: undefined method `upcase'"'"'".to_string()),/_ => Ok(Value::Null),/'
run levenshtein-rs "sin la rareza e=big_int por fila" 's/e = Some(if e.is_none() { i + 1 } else { big_int });/e = Some(i + 1);/'
run levenshtein-rs "max Float no lanza en upto" 's/Num::F(_) => return Err(.*$/Num::F(v) => v.floor() as i128,/'
run levenshtein-rs "devuelve x aunque supere max" 's/Some(v) if gt(v, max) => Ok(max_value.clone()),//'
bash /work/poc/tools/build.sh soundex-rs >/dev/null; bash /work/poc/tools/build.sh levenshtein-rs >/dev/null
rust-anything diff soundex-rs | tail -1; rust-anything diff levenshtein-rs | tail -1
