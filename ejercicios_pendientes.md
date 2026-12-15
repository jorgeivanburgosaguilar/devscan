# Etapa 02.1: `struct` e `impl`

Etapa 02 = "tipos propios, `Vec`, `String` vs `&str` y `Command`" (caps. 3.1, 5, 5.1–5.2), dividida en mini-pasos.
Abre una terminal en `D:\Desarrollo\learn-rust` y sigue esta lista.

| Mini-paso | Qué hace la app al terminar | Conceptos |
|---|---|---|
| **02.1 (actual)** | Cada repo de primer nivel es un `Repo` | `struct`, `impl`, `new`, `&self` |
| 02.2 | Encuentra repos a cualquier profundidad (salta `node_modules`, `target`, `.venv`) | `Vec<Repo>`, recursión |
| 02.3 | Muestra `owner/repo` de GitHub (o el nombre de la carpeta) en una tabla | `Command`, `String` vs `&str` |

## 1. Qué cambió

- **`src/main.rs`:** el comportamiento es el mismo de la etapa 01 (lista repos de primer nivel). Lo nuevo es que cada repo
  ahora es un valor de un tipo propio, `Repo`.
- **Nuevo:** `struct Repo { path }`, `Repo::new` y el método `repo.print()`.
- Sin dependencias nuevas.

## 2. Qué ver (abre `src/main.rs`)

| Línea | Qué es | Qué fijarse (C# / Go) |
|---|---|---|
| `main.rs:10` | `struct Repo` | Solo datos, sin métodos (C#: class/record; Go: struct). Campos privados por defecto |
| `main.rs:16` | `impl Repo { ... }` | Las funciones van **aparte** de los datos, como en Go (`func (r Repo) ...`); en C# van dentro de la clase |
| `main.rs:19` | `fn new(path: PathBuf) -> Repo` | Función asociada, sin `self` (C#: método `static`; Go: `NewRepo()`). `new` es una convención, no un constructor especial |
| `main.rs:25` | `fn print(&self)` | Método de instancia: `&self` es el `this` de C# / el receptor de Go |
| `main.rs:65` | `Repo::new(path)` | `Tipo::funcion(...)` llama a una función asociada |
| `main.rs:66` | `repo.print()` | `valor.metodo()` llama a un método (igual que en C#) |

## 3. Qué probar (jugar)

Edita `src/main.rs`, ejecuta `cargo build` y lee el error completo de cada caso.
Al terminar, vuelve al código original con `git checkout src/main.rs`.

> La etapa 02 aún no está commiteada: si quieres conservar algo, copia antes tu versión.

- **a.** Quita `&self` de `fn print` (déjalo `fn print()`) → ¿cómo se llama ahora y por qué falla `repo.print()`?
- **b.** Después de `let repo = Repo::new(path);` agrega `println!("{}", path.display());` → error `E0382`
  (borrow of moved value). Es el adelanto de la etapa 04: `path` se entregó a `Repo::new`.
- **c.** Quita el campo `path` del `Repo { path }` dentro de `new` → error por campo faltante (`E0063`).
- **d.** Agrega un segundo método `fn name(&self) -> String` que devuelva el nombre de la carpeta (pista: `file_name()`).

## 4. Comandos a ejecutar

```powershell
cargo run -- D:\Desarrollo               # lista los repos de primer nivel (igual que la etapa 01)
cargo run                                # sin ruta: imprime el uso por stderr
cargo fmt
cargo clippy -- -D warnings
```

## 5. Errores comunes de novato

- **Creer que `impl` va dentro del `struct`.** Son dos bloques separados: `struct` (datos) e `impl` (funciones).
- **Olvidar `&self`** en un método: sin `self` es una función asociada y no se puede llamar como `repo.print()`:

  ```text
  error[E0599]: no method named `print` found for struct `Repo` in the current scope
   8 |     repo.print();
     |          ^^^^^ this is an associated function, not a method
  help: use associated function syntax instead: Repo::print();
  ```
- **Usar una variable después de entregarla** (`Repo::new(path)` y luego `path`). Se explica a fondo en la etapa 04:

  ```text
  error[E0382]: borrow of moved value: `path`
   9 |     let repo = Repo::new(path);
     |                          ---- value moved here
  11 |     println!("{}", path.display());
     |                    ^^^^ value borrowed here after move
  ```

  `Repo` se quedó con el valor. El compilador sugiere `path.clone()`, pero lo correcto casi siempre es no usar `path`
  después, o leer `repo.path`.
- **Olvidar `mut` al modificar un campo** (`repo.path = ...`). `mut` va en la variable, no en el campo:

  ```text
  error[E0594]: cannot assign to `repo.path`, as `repo` is not declared as mutable
  help: let mut repo = Repo { ... };
  ```
- **Pensar que `new` es obligatorio.** Es solo una convención; podría llamarse `create`.

## 6. Checkpoint del libro

Ninguno en este mini-paso (el de la etapa 03 es "enum con datos + `match` exhaustivo").

## 7. Mini ejercicio

Dale un segundo dato a `Repo`: un campo `number: u32` (su posición en la lista). Haz que:

1. `struct Repo` tenga el campo `number`.
2. `Repo::new` reciba también el número y lo guarde.
3. `print` imprima `"{number}. {ruta}"`, por ejemplo `3. D:\Desarrollo\learn-rust` (usa `self.number` y `self.path.display()`).
4. En `main`, llames `Repo::new(path, found + 1)` (`found` es el contador de la línea 52; empieza en 0, por eso el `+ 1`).

Solo usa lo que ya viste: campos, constructor y `&self`.

## 8. Preguntas y respuestas

*(Las dudas de este mini-paso se agregan aquí y se resumen en `retroalimentacion.md`.)*
