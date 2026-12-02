# POC rust-anything — Ruby `text` gem → Rust

Fecha: 2026-12-02 · rust-anything 5.1.1 (commit `5e35451`, compilado desde fuente) · Ruby 3.3.14 · Rust 1.100.1
Máquina: Intel i5-1035G4 (8 hilos, portátil), Docker Desktop sobre Windows 11 (contenedor Debian bookworm).

## 1. Qué se probó

| | |
| --- | --- |
| Código original | Gema [`text`](https://rubygems.org/gems/text) 1.3.1 (MIT, Paul Battley et al.), Ruby puro, 912 líneas |
| Unidades portadas | `Text::Soundex.soundex` (38 líneas) y `Text::Levenshtein.distance` (92 líneas, con y sin `max_distance`) |
| Carga real | `app/workload.rb`: deduplicación difusa de 600 nombres de clientes con typos (Soundex del apellido + Levenshtein ≤ 2) |
| End state | `bindings`: los llamadores siguen usando `Text::Soundex` / `Text::Levenshtein` sin cambios |
| Por qué Ruby y no PHP | Ruby soporta `profile`/`go`/`batch`, puente nativo (magnus) y es "Verified" con 4,4x; PHP no tiene `profile`, su puente es FFI+JSON (la herramienta misma mide 0,09x, más lento que PHP) y su CI corre solo en macOS |

Flujo ejecutado: `doctor` → `analyze` → `profile` → `bridge` → `record` (+`--inputs`) → port → `build` → `diff` → `gate` → `bench` → `fuzz` → `selftest` → `report` → integración en la app real.

## 2. Resultados por punto de comparación

### 2.1 Corrección (mismo comportamiento)

| Chequeo | Soundex | Levenshtein |
| --- | --- | --- |
| `diff` contra la grabación | **236/236** exactos | **2.024/2.024** exactos |
| Errores grabados (comparados por clase) | 4 | 248 |
| `fuzz` de la herramienta | 0 casos nuevos en 437 rondas (no sabe generar para un parámetro sin tipo) | 744/744 casos nuevos coinciden |
| Fuzz diferencial propio (2 semillas × 100k, Unicode hostil) | **200.000/200.000** | 100% salvo `Rational` (ver riesgos) |
| Suite de tests de la gema con Rust cargado | 51 tests, 30.844 aserciones, 0 fallos (todas las suites) | ídem |
| Salida de la carga real | 552 duplicados = 552 | ídem |

Comportamientos raros del original que el port **conserva** (bugs incluidos, como exige la herramienta):
`ß`→`SS`, `ﬁ`→`FI`, `İstanbul`→`S351` (upcase Unicode completo); `soundex(42)` → `nil` pero `soundex([nil])` → `NoMethodError`;
`distance(a,b,-1)` → `-1`; `max_distance=0.5` → `0.5` (Float); `false` = sin máximo; `"2"` → `ArgumentError`;
`max_distance` Float con `i ≥ max+1` → `NoMethodError` (`Float#upto` no existe); `-0.0` → `-0.0`.

### 2.2 Calidad (`gate`)

Ambos: **Gate passed**, comparación `exact`, sin flags que debiliten el veredicto.
fmt ✔ · clippy `-D warnings` ✔ · cargo test ✔ · sin `unsafe` ✔ · sin `unimplemented!` ✔ · sin valores grabados pegados ✔ · no lanza procesos ✔ · sin `unwrap/panic` donde el original da error ✔ · grabación intacta ✔.

`held-out` (entradas nuevas en el gate) **se salta para Ruby**: la herramienta solo lo soporta en TS napi y Python PyO3. Lo cubrí con el fuzz diferencial propio.

### 2.3 Robustez del propio verificador (¿detecta ports malos?)

`selftest`: 15 detectados, 0 sin detectar, pero **solo corre plantillas de Python**: no trae original de referencia para Ruby. Hice mutación manual sobre los ports Ruby:

| Mutante plantado | Detectado por `diff` |
| --- | --- |
| upcase solo ASCII (pierde `ß`→`SS`) | ✔ |
| H/W ya no reinician el código Soundex | ✔ |
| Array con no-String devuelve `nil` en vez de lanzar | ✔ |
| `max` Float ya no lanza en `upto` | ✔ |
| Devuelve `x` aunque supere `max` | ✘ con la grabación inicial → **hueco real**; agregué casos con `max` fraccionario y ahora ✔ (2.023/2.024) |
| Quitar la rareza `e = big_int` por fila | ✘ — 0 diferencias en 100k entradas: mutante equivalente en la práctica |

Lección: la garantía es tan buena como la grabación. Con tipos dinámicos hay que alimentar `--inputs` a mano y mutar el port para encontrar huecos.

### 2.4 Rendimiento

`bench` (por llamada, cruce Ruby→Rust incluido; 5 corridas; la CPU de portátil varía mucho):

| Función | Ruby / llamada | Rust / llamada | Speedup (rango) | Mediana |
| --- | ---: | ---: | ---: | ---: |
| `soundex` | 12,4–17,5 µs | 0,57–1,98 µs | 8,9x – 25,3x | **20,9x** |
| `distance` | 36,6–41,7 µs | 1,9–3,0 µs | 13,5x – 20,3x | **18,7x** |

Carga real de punta a punta (`hyperfine`, 5 y 8 corridas):

| | Ruby puro | Con Rust | Speedup |
| --- | ---: | ---: | ---: |
| `workload.rb` | 4,83 s / 4,66 s | 0,506 s / 0,515 s | **9,5x / 9,0x** |

El speedup total (~9x) es menor que el de las funciones (~19x) porque el resto del loop (split, iteración, comparación) sigue en Ruby.

`profile` fue clave: **el 89% del tiempo estaba en `soundex`** (359.400 llamadas), no en Levenshtein (5%), contra la intuición.

### 2.5 Esfuerzo y tamaño

| | Soundex | Levenshtein |
| --- | ---: | ---: |
| Líneas Ruby → Rust (`port.rs`, con tests) | 38 → 104 (2,7x) | 92 → 240 (2,6x) |
| Intentos hasta `diff` 100% | 1 | 1 (+1 corrección por `-0.0` hallada por fuzz) |
| Código generado por la herramienta | `lib.rs`, `rbconv.rs`, `build.rs`, wrapper Ruby, Cargo.toml | ídem |
| Compilar rust-anything desde fuente | 5 min 55 s (una vez) | |
| `build` de un crate | ~30 s el primero, ~3 s incremental | |
| `gate` | 11–44 s | |

Por qué el port es más largo: Ruby es dinámico. El port reimplementa la semántica de números de Ruby (Integer/Float/bignum, comparaciones con NaN, `-0.0`) y las reglas de truthiness. Con anotaciones YARD (`@param [String]`) el puente sería tipado y el port más corto, pero cambiaría el comportamiento para llamadores que pasan otros tipos.

### 2.6 Integración / experiencia

- Integración: un `require_relative "rust/<crate>/ruby/<crate>.rb"` después de `require "text"`. Sin cambios en los llamadores.
- `enable`/`disable` (cambio en sitio) **no existe para Ruby** (solo TS/JS, Python, PowerShell); `go` en Ruby se detiene tras gate+bench.
- Mensajes de la herramienta: muy accionables (cada FAIL trae el `fix:` exacto; avisa cuando 100% de los casos son errores).

## 3. Bugs encontrados en rust-anything (parcheados localmente, para reportar upstream)

Parches: `patches/` (uno por PR) (2 archivos, con tests de regresión; 23 tests Ruby de la herramienta en verde, clippy limpio).

1. **`bridge` falla en `soundex.rb`: "`soundex` is defined twice … (soundex.rb:11 and soundex.rb:11)"**.
   `src/lang/ruby.rs`: `module_function :soundex_str` coincidía con `soundex` por subcadena (`call.contains(":soundex")`). Fix: comparar símbolos exactos con `symbols()`. El patrón `module_function :a` + `module_function :a_algo` es común.
2. **`gate` falla clippy en el `lib.rs` generado**: `unused imports: Object, method` en todo crate Ruby sin batch.
   `src/codegen_ruby.rs`: el `use magnus::{…}` es fijo; esos dos solo los usan las clases batch. Fix: emitirlos solo si hay batches. Sin este fix **ningún port Ruby sin `--batch` puede pasar gate** en Rust 1.100.

Fricción de entorno (no es bug de la herramienta, pero conviene documentarlo): en Docker Desktop/Windows con bind mount, el `.so` copiado queda con mtime truncado al segundo y `diff` lo cree "más viejo que las fuentes". Workaround: `touch` tras `build` (`poc/tools/build.sh`). También el DNS interno de Docker falló de forma intermitente (se resolvió con 1.1.1.1/8.8.8.8).

## 4. Riesgos y diferencias que quedan

| Riesgo | Detalle | Severidad |
| --- | --- | --- |
| Mixins no redirigidos | `include Text::Levenshtein` sigue ejecutando Ruby: el wrapper solo reemplaza `Text::Levenshtein.distance`. La app de ejemplo usa la forma de módulo, así que corre en Rust | Media: revisar cómo llama tu código |
| `Rational` como `max_distance` | El puente (`rbconv`) lanza `TypeError` antes de llegar a Rust; Ruby lo acepta | Baja (uso raro) |
| Strings binarios / UTF-8 inválido | Ruby: `UndefinedConversionError`/`ArgumentError`; Rust: `EncodingError`. ISO-8859-1 sí coincide. La grabación JSON no puede representarlos | Baja |
| Mensajes de error | Se compara la clase, no el texto (se puede exigir con `record --messages`) | Baja |
| `held-out` y `fuzz` débiles en Ruby | Cubierto con fuzz diferencial y mutación manual | Proceso |
| Ruido de benchmark | Portátil con frecuencia variable: se reportan rangos y medianas | Proceso |

## 5. Veredicto

- **Funciona de punta a punta en Ruby real de terceros.** Hubo que parchear 2 bugs de la herramienta para llegar ahí, ambos triviales y con tests.
- **Corrección muy alta y verificable**: grabación + gate + fuzz propio (≈ 400k comparaciones) + suite original. Cero diferencias en el dominio real (Strings).
- **Rendimiento**: ~19x por función y **~9x en la carga real**.
- **La herramienta no reemplaza el criterio**: con Ruby dinámico la grabación automática es pobre (12 casos, o 208 casos todos con error), y hay que escribir entradas reales y mutar el port para confiar en el resultado.
- Recomendación: viable para hot spots de Ruby puro con entradas de tipos simples. Antes de producción: revisar llamadas vía mixin, fijar el patch upstream y correr el bench en hardware de servidor.

## 6. Cómo reproducir

```sh
docker build -f docker/Dockerfile -t ra-poc . && docker run -d --name ra-poc -v "$PWD:/work/poc" ra-poc sleep infinity
docker exec ra-poc bash -c 'cd /work/poc/app/rust && rust-anything gate soundex-rs && rust-anything gate levenshtein-rs'
docker exec ra-poc bash -c 'cd /work/poc/app && hyperfine "ruby workload.rb" "ruby workload_rust.rb"'
docker exec ra-poc bash -c 'cd /work/poc && ruby tools/difffuzz.rb'     # fuzz diferencial
docker exec ra-poc bash /work/poc/tools/mutants.sh                       # mutación
```

Archivos: `poc/app` (copia de la gema + ports en `app/rust/*-rs`, informes `report/REPORT.md` y `card.svg`), `poc/tools` (generador de entradas, fuzz, mutantes), `poc/plan.md` (salida de `analyze`), `docker/Dockerfile`.
