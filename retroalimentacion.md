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

---

## Etapa 02: struct, impl, Vec, String vs &str, Command

### 02.1: `struct Repo` e `impl`

#### 1. ¿`Repo::new` es un constructor? ¿`impl` es solo para `struct`?
`Repo::new` **hace el papel** de constructor, pero el lenguaje no lo trata como tal: es una función normal (sin `self`) que
arma y devuelve un `Repo`. `new` es solo una convención; podría llamarse `create`, y también puedes escribir
`Repo { path }` directamente. Es el equivalente a un método `static` de C# o a `NewRepo()` de Go. `impl` sirve para los tipos
que defines tú: hoy solo `struct`; con `enum` se usa igual (etapa 03).

#### 2. ¿Qué significa `&`? ¿Tengo que prestar valores explícitamente, o muere la variable al terminar mi función?
Cada valor tiene **un solo dueño** y se libera cuando termina el bloque del dueño.
- **Sin `&`** (`Repo::new(path)`): entregas el valor; la otra función (o el struct que lo guarda) es la nueva dueña. Tú ya
  no puedes usarlo (*move*).
- **Con `&`** (`print(&self)`): solo lo prestas; sigues siendo el dueño.
En C#/Go pasar un objeto comparte la referencia y el GC decide cuándo liberarlo; en Rust el compilador lo decide en
compilación.

#### 3. ¿`path` se mueve a `Repo::new` porque ya no se usa, o por otra razón?
Corrección del alumno, y es la buena: el move ocurre porque **el struct guarda el valor en su campo**, así que necesita ser
su dueño. "Ya no se usa después" es la consecuencia, no la razón.

#### 4. ¿Esto es "manejar la memoria"? En C# también usaba `using` para liberar rápido.
Matiz: `using` en C# no libera **memoria** (eso lo hace el GC cuando quiere), sino **recursos** (archivos, sockets) vía
`Dispose()`, justo al salir del bloque. Rust funciona como si **todo** tuviera un `using` implícito: el valor se libera al
salir del bloque de su dueño. La queja de que "hay que manejar la memoria" no es `malloc`/`free`, sino pensar quién es el
dueño de cada valor, y el compilador lo revisa. `Drop` (etapa 04) es el equivalente de `IDisposable`.

#### 5. `using` va por bloques, pero tú hablas de dueños: ¿el `for` es dueño de un pedazo?
Los dos conviven: el **dueño** dice de quién es el valor y el **bloque** dice cuándo se libera. En
`for entry in entries`, `entry`, `path` y `repo` nacen en cada vuelta y se liberan al terminar esa vuelta. Con un move, el
valor se libera cuando muere su nuevo dueño (aquí `repo`, al final de la misma vuelta).

#### 6. ¿`Repo.path` es estático? ¿Quién lee `path`?
`path` es un campo **de instancia** (`self.path` o `repo.path`). Lo "estático" es `Repo::new` (se llama con `::` sobre el
tipo; los métodos con `.` sobre una instancia). Fuera del `impl` nadie lee `repo.path`: solo `print` (línea 26). El campo es
privado al módulo y el exterior usa métodos.

#### 7. ¿Puedo llamar `display` a mi método en vez de `print`?
Sí, el nombre es libre. No choca con `PathBuf::display` porque cada tipo tiene su propio espacio de métodos (como dos clases
con `ToString` en C#).

#### 8. Errores del compilador de este mini-paso
- `E0382: borrow of moved value: path`: usar `path` después de `Repo::new(path)`. El compilador sugiere `.clone()`, pero lo
  correcto casi siempre es no usarlo o usar `repo.path`.
- `E0599: no method named print`... `this is an associated function, not a method`: olvidaste `&self`.
- `E0594: cannot assign to repo.path, as repo is not declared as mutable`: `mut` va en la variable, no en el campo.

#### 9. Cambio de rumbo (feedback sobre el diseño de la etapa)
Un mini-paso que solo crea un `struct` e imprime "no sirve". Desde 02.2, **cada mini-paso entrega algo funcional de
`devscan`** y los conceptos se enseñan al servicio de esa función. Los mini ejercicios solo usan APIs ya vistas; si
proponen una nueva, se dice cuál es. (El ejercicio de 02.1 también se rehízo: un campo `number` dentro del `Repo`, no un
parámetro suelto.)

### 02.2: `Vec` y búsqueda recursiva

#### 1. ¿Por qué se importa `Path`? ¿Es como tomar partes de una librería en Python?
Sí, se parece a `from pathlib import Path, PurePath`: traes nombres concretos para usarlos sin la ruta completa. En C#,
`using System.IO;` trae todo el namespace; en Go importas el paquete entero. El import no carga nada extra en el programa:
solo le dice al compilador qué nombre corto usar. `Path` es la ruta prestada y `PathBuf` la ruta con dueño.

#### 2. ¿Qué hace `return vec![Repo::new(dir.to_path_buf())];`?
Se lee de adentro hacia afuera: `to_path_buf()` copia la ruta prestada a una propia (el `Repo` necesita ser dueño),
`Repo::new` construye el repo, `vec![...]` lo mete en una lista de un elemento y `return` sale sin revisar subcarpetas.
Equivale a `return new List<Repo> { new Repo(dir) }` en C#.

#### 3. ¿`vec!` es un macro? ¿Por qué no hay `&` ahí? ¿Rust presta "cuando le conviene"?
- Sí, el `!` marca un macro: código que se expande antes de compilar. Hace falta porque una función normal no acepta un
  número variable de argumentos. Los macros propios se ven en la etapa 07.
- No hay `&` porque en cada paso se **entrega** un valor nuevo (copia → `Repo` → lista → quien llamó).
- Rust solo presta solo en los **métodos con punto** (`repo.print()` es `Repo::print(&repo)`). En los argumentos de una
  función nunca: tú pones `&` o no según la firma.

#### 4. ¿Por qué `extend` no lleva `&`? ¿No se está prestando la misma lista hacia arriba?
No es la misma lista: cada nivel de la recursión crea **la suya** y al terminar se la **entrega** al de arriba (`return`
mueve, no presta). `extend` recibe esa lista, saca los repos uno por uno y los pone en la suya; la lista del hijo se
descarta. Prestar sería imposible: las variables locales mueren al terminar la función, y una referencia a ellas apuntaría
a la nada. En Go es lo mismo con `append(repos, hijos...)`.

#### 5. ¿Entonces `return` mueve la información y por eso no hay referencia?
Sí. `return repos` cede la lista a quien llamó; la variable muere pero la lista sigue viva con otro dueño. Devolver
`&repos` (una referencia a una local) no compila: es el clásico "puntero a variable local" de C, que en Rust no puede pasar.

#### 6. ¿De dónde sale `target` en la lista de carpetas saltadas?
Es la carpeta de build de Rust (y también de Maven): como `node_modules` en Node o `bin`/`obj` en C#. Nunca contiene repos
útiles y pesa gigas. `devscan junk` (etapa 08) las va a listar para sugerir su borrado.

#### 7. Lo que se perdió al refactorizar
Antes `main` avisaba si la ruta raíz no existía. Ahora `find_repos` omite los errores en silencio y solo imprime
"0 repos encontrados". Queda pendiente decidir dónde poner ese aviso (con `Result`, etapa 05).
