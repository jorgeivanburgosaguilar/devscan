# Etapa 02.2: búsqueda recursiva con `Vec`

Etapa 02 = "tipos propios, `Vec`, `String` vs `&str` y `Command`" (caps. 3.1, 5, 5.1–5.2), dividida en mini-pasos.
Abre una terminal en `D:\Desarrollo\learn-rust` y sigue esta lista. **Cada mini-paso deja algo funcional.**

| Mini-paso | Qué hace la app al terminar | Conceptos |
|---|---|---|
| 02.1 ✔ | Cada repo de primer nivel es un `Repo` | `struct`, `impl`, `new`, `&self` |
| **02.2 (actual)** | Encuentra repos a cualquier profundidad (salta `node_modules`, `target`, `.venv`) | `Vec<Repo>`, recursión |
| 02.3 | Muestra `owner/repo` de GitHub (o el nombre de la carpeta) en una tabla | `Command`, `String` vs `&str` |

## 1. Qué cambió

Solo `src/main.rs`:

- Nueva función `find_repos(dir: &Path) -> Vec<Repo>`: busca repos en **todas** las subcarpetas.
- Si una carpeta tiene `.git`, es un repo y **no se baja más**. Si no, la función se llama a sí misma con cada subcarpeta
  (recursión).
- Se saltan `node_modules`, `target` y `.venv`.
- `main` ahora llama a `find_repos` y recorre el `Vec` resultante, en vez de hacer el `read_dir` directamente.

El comando es el mismo: `cargo run -- D:\Desarrollo`.

## 2. Qué ver (abre `src/main.rs`)

| Dónde | Qué mirar | Equivalente |
|---|---|---|
| `find_repos` (firma) | `&Path` entra "prestado" y sale un `Vec<Repo>` nuevo | C#: `List<Repo> FindRepos(string dir)`; Go: `func findRepos(dir string) []Repo` |
| `vec![Repo::new(...)]` | `vec![...]` crea un `Vec` con esos elementos | C#: `new List<Repo> { ... }`; Go: `[]Repo{...}` |
| `let mut repos = Vec::new()` | `mut` es obligatorio para poder agregar elementos | C#: `new List<Repo>()` (una `List` siempre se puede modificar) |
| `repos.extend(find_repos(&path))` | la recursión: la función se llama a sí misma y `extend` agrega todos los resultados | C#: `AddRange`; Go: `append(a, b...)` |
| `repos` al final, sin `;` ni `return` | la última expresión del bloque es el valor que devuelve la función | C#: `=> expr`; Go necesita `return` |
| `for repo in &repos` en `main` | `&repos` presta el `Vec` para recorrerlo; `repos.len()` sigue disponible después | C#: `foreach` no consume la lista |

## 3. Qué probar (jugar)

1. Corre `cargo run -- D:\Desarrollo`. En mi máquina salen los mismos 24 repos que antes: no hay repos anidados.
2. Crea un árbol de prueba y mira qué encuentra:
   ```powershell
   mkdir -p $env:TEMP\arbol\org\app\.git, $env:TEMP\arbol\org\app\sub\.git, $env:TEMP\arbol\org\deep\uno\dos\.git, $env:TEMP\arbol\node_modules\x\.git
   cargo run -- $env:TEMP\arbol
   ```
   Debe listar `org\app` y `org\deep\uno\dos`. **No** debe listar `app\sub` (la búsqueda se detiene en `.git`) ni
   `node_modules\x` (esa carpeta se salta).
3. Quita `&& name != "node_modules"` de la condición y repite: ahora sí aparece `node_modules\x`.
4. Quita el `mut` de `let mut repos` y lee el error (E0596).
5. Cambia `for repo in &repos` por `for repo in repos` y lee el error (E0382).
6. Para volver al código del mini-paso: `git checkout src/main.rs`.

## 4. Comandos a ejecutar

```powershell
cargo run -- D:\Desarrollo
cargo fmt
cargo clippy -- -D warnings
```

## 5. Errores comunes de novato

- **Olvidar `mut` en un `Vec` al que le agregas elementos:**

  ```text
  error[E0596]: cannot borrow `repos` as mutable, as it is not declared as mutable
   3 |     repos.extend(vec![1, 2]);
     |     ^^^^^ cannot borrow as mutable
  help: let mut repos = Vec::new();
  ```

  En C# una `List` siempre se puede modificar; en Rust la variable tiene que declararse `mut`.
- **Recorrer un `Vec` sin `&` y usarlo después.** `for r in repos` se queda con el `Vec` (move):

  ```text
  error[E0382]: borrow of moved value: `repos`
   3 |     for r in repos {
     |              ----- `repos` moved due to this implicit call to `.into_iter()`
   6 |     println!("{}", repos.len());
     |                    ^^^^^ value borrowed here after move
  help: consider iterating over a slice of the `Vec<String>`'s content
   3 |     for r in &repos {
  ```

  Se arregla con `&repos`, que solo lo presta. En C# `foreach` nunca consume la lista.
- **Poner `;` en la última línea de una función que devuelve un valor:**

  ```text
  error[E0308]: mismatched types
   1 | fn cuenta(n: u32) -> u32 {
     |                      ^^^ expected `u32`, found `()`
   5 |     cuenta(n - 1) + 1;
     |                      - help: remove this semicolon to return this value
  ```

  Con `;` la expresión deja de ser el valor de retorno y la función devuelve "nada" (`()`).
- **Recursión sin caso base.** Aquí el caso base es "esta carpeta tiene `.git`" (o ya no tiene subcarpetas). Sin él, el
  programa se queda sin pila (*stack overflow*), igual que en C# o Go.
- **`clone()` del `Vec` para "arreglar" un move.** Compila, pero copia todo. Casi siempre lo correcto es prestar con `&`.

## 6. Checkpoint del libro

Ninguno en este mini-paso (el de la etapa 03 es "enum con datos + `match` exhaustivo").

## 7. Mini ejercicio

**APIs que usa: ninguna nueva.** Solo repites cosas que ya están en `find_repos`.

1. Salta también las carpetas `bin` y `obj` (las de build de C#): agrega dos condiciones más a la línea del `if`, con el
   mismo `&& name != "..."` que ya usan `node_modules`, `target` y `.venv`. Compruébalo con el árbol de prueba creando
   `bin\z\.git`: antes aparecía, ahora no.
2. Extra: en `main`, justo antes del `for`, imprime cuántos repos hay con
   `println!("Encontré {} repos:", repos.len());` (`len()` ya la usa la última línea de `main`).

## 8. Preguntas y respuestas

*(Las dudas de este mini-paso se agregan aquí y se resumen en `retroalimentacion.md`.)*
