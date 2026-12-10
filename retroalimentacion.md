# Retroalimentación: dudas reales y cómo se resolvieron

Registro acumulativo de las dudas que fueron saliendo en cada etapa (una sección por etapa, la más nueva al final).
Sirve para repasar más adelante, o para alguien con las mismas preguntas (viene de C#, Go, Python o JS).

---

## Etapa 01: tipos, `let`/`mut`, `if`, `match`, `for`, `env::args`, `fs::read_dir`

### 1. ¿Hasta qué profundidad busca `.git`? ¿Solo el primer nivel?
Solo el **primer nivel**. `fs::read_dir(root)` lista únicamente los hijos directos de `root`, y para cada uno se pregunta
si existe `<hijo>\.git`. No baja a subcarpetas y tampoco evalúa `root` en sí. La búsqueda recursiva (que se detiene al
encontrar `.git`) llega en la etapa 02.

### 2. ¿Por qué `match` sobre `args.len()` y no un `if`?
Un `if` sería más simple y más idiomático: `if args.len() != 2 { eprintln!(...); return; }`. El `match` está ahí **solo con
fines didácticos** (hay un comentario en el código que lo aclara). En Rust idiomático, `match` brilla con muchos casos o al
**desestructurar** enums, `Option` y `Result` (etapa 03 en adelante).

### 3. `let entries = match fs::read_dir(root) { Ok(entries) => entries, ... }`: ¿puedo usar dentro del `match` la variable que asigna el `let`?
**No.** La variable del `let` solo existe cuando termina toda la sentencia (como `var x = x + 1;` en C#). Hay **dos**
`entries` distintos:
- el de `Ok(entries)`: una variable nueva del patrón, que solo vive en ese brazo;
- el de `let entries = ...`: la variable final, que recibe el valor que devuelve el `match`.

### 4. ¿Qué es `=>`? ¿Es una función anónima como en JS?
**No.** En un `match`, `=>` es solo un separador que se lee "entonces": `patrón => resultado`. Es el mismo `=>` del
*switch expression* de C# (`1 => "uno"`), y se parece al `case` de Go y Python. Las lambdas de Rust (closures) se escriben
con barras: `|x| x + 1` (etapa 07).

### 5. ¿De dónde sale `entries` en `Ok(entries) => entries`? ¿Y si escribo `Ok(entries2) => entries`?
`Ok(entries)` a la izquierda del `=>` **no es una llamada a función**: es un **patrón** que extrae. `read_dir` ya devolvió
una caja (`Ok(<lista>)` o `Err(<error>)`); el `match` mira qué forma tiene y, si es `Ok`, le pone el nombre `entries` a lo
de dentro. El flujo de datos es de la caja **hacia** la variable, no al revés.
- Es la misma idea que `case Ok(entries):` en Python 3.10+, `if (r is Ok<T> { Value: var entries })` en C# o la
  desestructuración `const { value: entries } = r` en JS.
- La izquierda solo declara el nombre; la derecha decide qué se devuelve.
- `Ok(entries2) => entries` **no compila** (E0425, `entries` no existe en ese punto). Correcto: `Ok(entries2) => entries2`.

### 6. ¿Por qué tanto `match` y no `if`? ¿Es para capturar el `Err`?
Sí. Un `if` normal solo evalúa un `bool`, no puede **sacar el valor de dentro** de un `Result`. Alternativas más cortas que
llegan después:
- `if let Ok(entries) = ... { }` (etapa 03);
- `let entries = fs::read_dir(root)?;`, que propaga el error en una línea (etapa 05);
- `.unwrap()`, que hace `panic` si hay error: el error típico de novato.

### 7. ¿`Result` significa que hay dos estados: bien o error?
Sí: `Ok(valor)` o `Err(error)`, nunca los dos a la vez. En Go, `entries, err := ...` te da ambos y tú decides si mirar
`err`; en Rust solo hay uno y el compilador te obliga a revisar cuál es antes de usar el valor.

### 8. ¿`entries` es una colección? ¿Está cargada de golpe o es perezosa?
No es una colección: es un **iterador** (`ReadDir`) cuyos elementos son `Result<DirEntry>`. Es **perezoso** (lazy): cada
vuelta del `for` pide la siguiente entrada al sistema operativo, y por eso cada una puede fallar (de ahí el segundo `match`
en el bucle). Equivale a `Directory.EnumerateDirectories` de C#, no a `GetDirectories`.

### 9. ¿Esto es para evitar `null`? ¿Por qué se diseñó así?
Matiz: `Result` es para **errores** ("pudo fallar"); para "puede no haber valor" existe `Option` (`Some`/`None`, etapa 03),
que es el que reemplaza al `null`/`nil`. Los dos comparten la idea de diseño: **el error o la ausencia van en el tipo**, así
que el compilador te obliga a manejarlos antes de usar el valor. En C#/Java/JS/Python la firma no avisa de que algo puede
lanzar o devolver `null`; en Go el error es visible pero puedes ignorarlo. Costo: escribes más (`match`), y por eso existe
`?` más adelante.

### 10. ¿Un `match` siempre necesita `_`? ¿Todo lo que no se ve pasa por `Err`?
No. `Err` no es un "todo lo demás": es una variante concreta. **Exhaustivo** significa que no queda ningún valor posible sin
brazo.
- Sobre `Result` (solo `Ok` y `Err`), con los dos brazos basta.
- Sobre `args.len()` (un número con miles de millones de valores) necesitas `_` para el resto; sin él, error E0004.
- Igual que en C#: un `switch` sobre un `enum` completo no pide `_`, sobre un `int` sí.
- Con enums propios conviene evitar `_`: si alguien añade una variante, el compilador te señala todos los `match` pendientes.

### 11. ¿Por qué `println!("{}", path)` no compila con un `PathBuf`?
`{}` exige el trait `Display` ("se puede mostrar como texto"). `PathBuf` no lo implementa porque una ruta **puede no ser
texto válido** (en Windows son secuencias de 16 bits, en Linux bytes arbitrarios). En C#/Go una ruta es solo un `string`.
Salidas:
- `path.display()`: un envoltorio que sí implementa `Display`; lo inválido se muestra como `�`. Para mostrar al usuario.
- `{:?}` (Debug): con comillas y escapes (`"D:\\Desarrollo"`). Para depurar.

### 12. ¿`.display()` es como `str()` de Python o `ToString()` de C#?
Casi. `{}` (trait `Display`) equivale a `str()`/`ToString()`; `{:?}` (trait `Debug`) equivale a `repr()`. `.display()` no es
el `ToString`: es lo que hace que `{}` funcione con rutas. La cadena de formato de `println!` equivale al f-string de Python
o al `$"..."` de C#; `println!("{found} repos")` es como `f"{found} repos"`.

### 13. ¿Qué es un trait? ¿Y `{}` / `{:?}` son traits?
Un **trait** es el equivalente a una `interface` de C#/Java/Go: un contrato de operaciones. Diferencias: se implementa en un
bloque `impl Trait for Tipo` aparte (incluso para tipos ajenos, más parecido a Go) y se comprueba en compilación. Se explican
a fondo en la etapa 06.

`{}` y `{:?}` **no son traits**: son los marcadores dentro de la cadena de formato. Cada uno le pide al valor su trait
(`Display` o `Debug`). En C# todo objeto hereda `ToString()`, así que `{x}` siempre compila; en Rust no hay método universal.

---

### Idea que atraviesa toda la etapa
Para cada decisión de diseño de Rust, pregúntate **qué problema evita**: errores olvidados (`Result`), `null` (`Option`),
casos sin cubrir (`match` exhaustivo), conversiones silenciosas a texto (`Display`). Casi siempre es lo mismo: mover un error
de ejecución a tiempo de compilación, a cambio de escribir un poco más.
