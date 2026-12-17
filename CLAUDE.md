# CLAUDE.md — Aprender Rust construyendo `devscan`

## 1. Objetivo

Aprender Rust construyendo, poco a poco y con poco código, un CLI útil llamado **`devscan`**.
El proyecto sigue el libro *Rust for C# Programmers*: https://microsoft.github.io/RustTraining/csharp-book/ch00-introduction.html
y está diseñado para cubrir sus 17 capítulos en orden (Parte I: caps. 1–12, Parte II: 13–14, Parte III: 15–16, Capstone: 17).

Checkpoints del libro (cada etapa indica cuál cumple):

| Caps. | Checkpoint |
|---|---|
| 1–4 | Un CLI mínimo que recibe argumentos |
| 5–6 | Un `enum` con datos y `match` exhaustivo |
| 7 | Explicar por qué `let s2 = s1` invalida `s1` |
| 8–9 | Proyecto multiarchivo que propaga errores con `?` |
| 10–12 | Traducir una cadena LINQ a iteradores |
| 13 | Un contador thread-safe con `Arc<Mutex<T>>` |
| 14 | Llamar una función Rust desde C# con P/Invoke |
| 15–16 | Material de referencia |
| 17 | Capstone: una herramienta propia instalada |

## 2. Perfil del alumno

Tiene más experiencia, en este orden, con **C#, Java, Python, PHP y Go**. Al explicar un concepto nuevo, compáralo primero
con C# y con Go cuando ayude (por ejemplo: errores con `Result`/`?` vs excepciones vs `if err != nil`; async/tokio vs `Task`
vs goroutines; traits vs interfaces; `Drop` vs `IDisposable`/`defer`). No asumas conocimientos previos de ownership,
lifetimes ni del compilador de Rust.

**Cómo explicar:** el alumno quiere entender el "mapa mental" del lenguaje, no memorizar sintaxis. Para cada concepto nuevo,
di primero **qué problema cubre el diseño** (por ejemplo: `Result` pone el error en el tipo para que no se pueda olvidar
revisarlo) y ancla la explicación a C#, Go, Python o JS. Si una duda no avanza, busca qué pregunta real hay detrás en vez
de repetir la misma explicación con otras palabras.

## 3. Idioma

Explicaciones, resúmenes y comentarios didácticos en **español**. Código e identificadores en **inglés**.

## 4. Qué es `devscan`

Revisa una carpeta raíz (por ejemplo `D:\Desarrollo`), encuentra repos git y reporta su estado. Decisiones:

- **Sin detección de tipo de proyecto**, porque los monorepos la vuelven ambigua.
- **Nombre del repo:** `owner/repo` si el remoto `origin` es de GitHub (https o ssh). Si no, el nombre de la carpeta.
- **`devscan` sin subcomando muestra todo.** Los subcomandos solo enfocan una categoría.
- **La basura de build solo se sugiere borrar:** se imprime el comando y nunca se borra nada.
- **`git` se usa como proceso externo** (`std::process::Command`), con salida pensada para máquinas:
  `status --porcelain=v2 --branch`, `log -1 --format=%ct`, `remote get-url origin`.
- **`gh` solo se usa para obtener el token** (`gh auth token`). La red la hace Rust directamente: HTTP a la API de GitHub
  con reqwest/tokio, más una comprobación con un socket TCP.
- **Cada categoría es una `Inspection` (trait).** `devscan` sin subcomando ejecuta todas.
- **Las primeras etapas no llevan dependencias externas.** Las crates entran cuando el capítulo las pide.
- El paquete se llamará `devscan` en `Cargo.toml` (se renombra en la etapa 00). El repo sigue llamándose `learn-rust`.

### Comandos finales

```
devscan [ruta]          # TODO: todas las categorías en un solo reporte
devscan pending [ruta]  # a medias + solo en disco: sin commitear, sin pushear, rama sin upstream, sin remoto
devscan stale   [ruta]  # sin commits en N días (por defecto 90)
devscan junk    [ruta]  # node_modules, target, bin/obj, vendor, .venv… en cualquier subcarpeta (sirve en monorepos)
                        #   + tamaño + comando sugerido: Remove-Item -Recurse -Force "…"
devscan behind  [ruta]  # git fetch en paralelo → commits adelante/atrás
devscan github  [ruta]  # API de GitHub: archivado, fork, rama por defecto, último push, PRs/issues abiertos
```

### Módulos finales (se llega a esto en la etapa 05)

`cli`, `scan`, `git`, `model`, `report`, `error`, y más adelante `inspections/` (una por categoría) y `github`.

## 5. Reglas de trabajo

- **Una etapa a la vez, y solo cuando el alumno la pida.** No te adelantes ni avances a la siguiente sin confirmación.
- Usa **solo los conceptos de la etapa actual y las anteriores** (nada de `async` en la etapa 3, por ejemplo).
- **Poco código:** la versión más simple que compile y enseñe el concepto. Cada etapa añade ~50–150 líneas.
- **Cada etapa se divide en mini-pasos** (`NN.1`, `NN.2`, …; normalmente 2–4). **Cada mini-paso entrega algo funcional de
  `devscan`**: algo nuevo que se ve al ejecutar la app (no basta con "crear un struct e imprimir"). Los conceptos se enseñan
  al servicio de esa función: 1–2 conceptos principales y ~20–60 líneas nuevas. Nada de conceptos "de relleno" (arrays con
  tamaño, guards, shadowing…) si el mini-paso no los necesita. Al empezar una etapa, muestra la **lista de sus mini-pasos**
  (con lo que hace la app al terminar cada uno) y escribe solo el primero. Todo mini-paso termina en la fase de preguntas y
  respuestas (abajo).
- **No adelantar conceptos:** en explicaciones y ejercicios no se mencionan traits, genéricos ni nada de etapas futuras. Los
  **mini ejercicios usan solo APIs ya vistas**; si se propone una nueva, se dice explícitamente cuál es y qué hace. El dato
  que piden debe tener sentido de diseño (por ejemplo, un campo del struct y no un parámetro suelto).
- Los comentarios didácticos explican el concepto de Rust usado y su equivalente en C# o Go.
- Muestra y explica los **errores del compilador que enseñan algo** (borrow checker, lifetimes, move). No los escondas.
- **Nunca borres archivos del usuario.** `junk` solo sugiere comandos.
- Usa **Context7** para la documentación de crates y APIs (thiserror, tokio, reqwest, serde, clap, tempfile, windows-sys),
  porque el conocimiento propio puede estar desactualizado.
- **Cierre de cada mini-paso:** `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` (cuando ya haya tests) y una
  ejecución real sobre `D:\Desarrollo`; después el resumen obligatorio de abajo. **Hay un commit por mini-paso**
  (`etapa-NN.M: <descripción>`, por ejemplo `etapa-02.1: struct Repo e impl`; sin tags), que guarda también su
  `ejercicios_pendientes.md` y `retroalimentacion.md`, para conservar el historial de ejercicios.
  Los commits solo se hacen cuando el alumno lo apruebe (excepción: la frase de avance, ver abajo).
- **Guardar antes de avanzar:** cuando el alumno escribe la frase de avance, **primero** guarda el mini-paso que termina
  (actualiza `retroalimentacion.md`, verifica `cargo fmt`/`clippy`, `git add`, commit `etapa-NN.M: <descripción>`; sin
  tags) y **solo después** empieza el mini-paso siguiente. Nunca se modifica el código del mini-paso nuevo con el anterior
  sin commitear. Si el mini-paso era el último de la etapa, además se marca la etapa `[x]` en la tabla de la sección 7
  (dentro del mismo commit).

### Resumen obligatorio al cerrar cada etapa

Al terminar **cada mini-paso**, entrega siempre un resumen breve (referido a ese mini-paso) con estas cinco secciones:

1. **Qué cambió:** archivos y comandos nuevos.
2. **Qué observar:** las líneas o archivos concretos (`archivo.rs:línea`) donde está cada concepto nuevo y qué fijarse en cada
   uno, con su equivalente en C# o Go.
3. **Errores comunes de novato:** los fallos típicos con los conceptos de esa etapa (por ejemplo: usar un valor después de
   moverlo, `unwrap()` en todos lados, `clone()` para callar al borrow checker, olvidar `mut`, confundir `String` con `&str`),
   con un ejemplo corto del error del compilador y cómo se corrige.
4. **Checkpoint del libro** que se cumple, si lo hay.
5. **Mini ejercicio opcional** para que el alumno lo escriba.

Además del chat, **sobrescribe `ejercicios_pendientes.md`** (raíz del repo, **Markdown** en español: encabezados `##` por
sección, tablas, listas y bloques de código con lenguaje) con ese mismo resumen,
para que el alumno lo abra sin Claude y practique por su cuenta. Se **reemplaza entero** en cada mini-paso (solo contiene
el mini-paso actual; el historial queda en los commits) y al inicio lleva la **lista de mini-pasos de la etapa**, con el
actual marcado. Secciones: 1 Qué cambió, 2 Qué ver (`archivo:línea`), 3 Qué probar (cosas con
las que jugar, y al final `git checkout` para volver al código de la etapa), 4 Comandos a ejecutar, 5 Errores comunes,
6 Checkpoint del libro, 7 Mini ejercicio, 8 Preguntas y respuestas.

### Fase de preguntas y respuestas

Tras el resumen, el chat queda en **preguntas y respuestas** hasta que el alumno escriba exactamente
**"avanza a la siguiente leccion"**. La frase avanza **un mini-paso**: commitea el que termina y empieza el siguiente (si era
el último de la etapa, empieza el primer mini-paso de la etapa que sigue).

- Solo se responden dudas del mini-paso actual y de los anteriores. No se escribe código del mini-paso siguiente.
- Si una respuesta deja algo para practicar, se agrega a la sección 8 de `ejercicios_pendientes.md`.
- La frase de avance cuenta como aprobación del commit del mini-paso que termina (ver "Guardar antes de avanzar").
  En cualquier otro momento, el commit necesita aprobación aparte.
- **Retroalimentación:** al recibir la frase de avance, **antes** de commitear y continuar, resume
  las dudas reales del alumno en ese mini-paso en `retroalimentacion.md` (raíz del repo). Es **acumulativo** (una sección
  por etapa, con las dudas de cada mini-paso en orden; la etapa más nueva al final; no se sobrescribe) y va en formato pregunta/respuesta, en español, con la idea clave y la corrección de cada malentendido
  (comparando con C#/Go/Python/JS). Se commitea junto con el mini-paso. Es distinto de `ejercicios_pendientes.md`, que sí se
  reemplaza en cada etapa.

## 6. Dinámica

Claude escribe cada etapa con comentarios que explican los conceptos. El alumno revisa el diff y pregunta. Si prefiere
escribir él y que Claude guíe, se cambia esta sección (queda como alternativa: Claude da el objetivo, el alumno implementa,
Claude revisa y explica los errores del compilador).

## 7. Etapas

Cada **mini-paso** = 1 commit `etapa-NN.M: <descripción>` (sin tags). Marca la etapa `[x]` al cerrar su último mini-paso.
(Las etapas 00 y 01 se commitearon completas, como `etapa-NN: <descripción>`, antes de adoptar los mini-pasos.)

| Estado | # | Entregable | Conceptos de Rust | Caps. | Checkpoint |
|---|---|---|---|---|---|
| [x] | 00 | Renombrar a `devscan`; rustfmt, clippy, `cargo run -- …` | cargo, `main`, `println!`, keywords | 1–2 | — |
| [x] | 01 | `devscan <ruta>` lista subcarpetas directas con `.git` | tipos, `let`/`mut`, `if`, `match` sobre args, `for`, `env::args`, `fs::read_dir` | 3–4 | CLI mínimo con args |
| [ ] | 02 | `struct Repo`, `Repo::new`, búsqueda recursiva (se detiene en `.git`); nombre `owner/repo` parseando `git remote get-url` (https y ssh) | struct, `impl`, constructores, `Vec`, `String` vs `&str`, inmutabilidad, `Command` | 3.1, 5, 5.1–5.2 | — |
| [ ] | 03 | `enum Remote { GitHub{owner,repo}, Other(String), None }` y `enum Finding { Uncommitted{..}, Unpushed{ahead}, NoUpstream{branch}, NoRemote, Stale{days}, Junk{..}, Behind{n} }` | enums con datos, `match` exhaustivo, `Option`, `if let` | 6, 6.1 | Enum con datos + `match` exhaustivo |
| [ ] | 04 | `devscan pending`: parsear porcelain v2 a `StatusLine<'a>` que toma prestado de la salida de git; cronómetro con `Drop`; newtype `RepoPath` con `Deref` | ownership, `&`/`&mut`, move vs clone, lifetimes, `Box`, `Drop`, `Deref` | 7, 7.1–7.3 | Explicar por qué `let s2 = s1` invalida `s1` |
| [ ] | 05 | Partir en módulos (`cli`, `scan`, `git`, `model`, `report`, `error`); `AppError` + `type Result<T>`; `devscan stale` | módulos, `pub`, `Result`, `?`, alias de Result, primera crate (`thiserror`), Cargo vs NuGet | 8, 8.1, 9, 9.1 | Multiarchivo con `?` |
| [ ] | 06 | `trait Inspection`; `devscan` sin subcomando ejecuta todas; `print_table<T: Row>` genérico | traits, métodos por defecto, genéricos, `where`, composición vs herencia, `From`/`Into` | 10, 10.1–10.2, 11 | — |
| [ ] | 07 | Reporte agrupado por repo con totales; `macro_rules!` para filas | closures, iteradores (`filter`/`map`/`fold`/`sort_by_key`), equivalente a LINQ, macros | 12, 12.1 | LINQ → iteradores |
| [ ] | 08 | `devscan junk`: tamaños en paralelo (`thread::scope`), progreso con `Arc<Mutex<u64>>`, resultados por `mpsc`, comandos de borrado sugeridos | hilos, `Send`/`Sync`, `Arc`, `Mutex`, canales | 13 | `Arc<Mutex<T>>` thread-safe |
| [ ] | 09 | `devscan behind`: `git fetch` concurrente con `tokio::process` + `Semaphore`, luego ahead/behind | async/await, tokio, límite de concurrencia | 13.1 | — |
| [ ] | 10 | `devscan github`: socket TCP (`TcpStream::connect_timeout` a github.com:443); token con `gh auth token`; peticiones concurrentes con `reqwest`; JSON con `serde`; timeouts y rate limit | red, HTTP, serde, errores de red | 13.1, 15.1 | Cliente HTTP + JSON (como el capstone) |
| [ ] | 11 | Tests unitarios (parser porcelain, parser de URL remota) y de integración (repo git temporal con `tempfile`); `unsafe` + FFI: espacio libre en disco con `GetDiskFreeSpaceExW` en el reporte de `junk`. Bonus: `cdylib` llamado desde C# por P/Invoke | `#[test]`, `tests/`, `unsafe`, `extern "C"`, FFI | 14, 14.1 | Rust desde C# con P/Invoke |
| [ ] | 12 | `clap` (derive); config `~/.devscan.toml` (raíces, días de stale, nombres de junk); clippy pedantic, `cargo doc`, benchmark secuencial vs paralelo | ecosistema, herramientas, buenas prácticas | 15, 15.2, 16, 16.1–16.3 | — |
| [ ] | 13 | **Capstone:** pulir la salida (colores, orden), `cargo install --path .`, usarlo a diario | todo junto | 17 | Herramienta instalada |

## 8. Comandos útiles

```
cargo run -- D:\Desarrollo
cargo run -- pending D:\Desarrollo
cargo fmt
cargo clippy -- -D warnings
cargo test
```

## 9. Estado actual

Etapas 00, 01 y los mini-pasos 02.1 y 02.2 commiteados. Etapa 02 en curso: mini-paso **02.3** escrito y en fase de
preguntas (sin commitear; se commitea como `etapa-02.3: ...` al escribir la frase de avance).
Las dudas de cada mini-paso se acumulan en `retroalimentacion.md`.

Mini-pasos de la etapa 02 (cada uno deja algo funcional):

- **02.1** ✔ `struct Repo` e `impl`: cada repo de primer nivel es un `Repo`.
- **02.2** ✔ Búsqueda recursiva: `find_repos` devuelve un `Vec<Repo>` a cualquier profundidad, se detiene en `.git` y salta
  `node_modules`, `target` y `.venv`. (`Vec`, recursión)
- **02.3** Nombre real: `git remote get-url origin` con `Command` → `owner/repo` (https y ssh) o el nombre de la carpeta,
  en una tabla `nombre  ruta`. (`Command`, `String` vs `&str`)

(Copia del código completo de la 02 antes de dividirla: `C:\Users\jorgeburgos\AppData\Local\Temp\claude\s\798804177473\scratchpad\main_etapa02_completa.rs`; puede borrarse con la limpieza del sistema.)
