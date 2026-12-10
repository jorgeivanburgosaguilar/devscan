// Etapa 01: tipos, `let`/`mut`, `if`, `match` sobre args, `for`, `env::args` y `fs::read_dir`.
//
// Uso: devscan <ruta>   -> lista las subcarpetas directas que contienen `.git`.
use std::env;
use std::fs;

fn main() {
    // `env::args()` devuelve un iterador; `collect()` lo convierte en un `Vec<String>`.
    // La anotación de tipo `Vec<String>` es obligatoria: collect() no sabe qué colección quieres.
    // args[0] es el nombre del ejecutable (C#: Main(string[] args) NO lo incluye; Go: os.Args sí).
    let args: Vec<String> = env::args().collect();

    // NOTA: usar `match` aquí es solo con fines didácticos. Con dos casos, un `if args.len() != 2 { ...; return; }`
    // seguido de `let root = &args[1];` sería más simple y más idiomático. `match` brilla con muchos casos
    // o al desestructurar enums/`Option`/`Result` (etapa 03 en adelante).
    //
    // `match` evalúa una expresión y DEBE cubrir todos los casos (C#: `switch` expression).
    // `_` es el "cualquier otro caso" (C#: `_`, Go: `default`).
    // `match` es una expresión: devuelve un valor, aquí una referencia a la ruta.
    let root = match args.len() {
        2 => &args[1], // `&` presta el String sin copiarlo (etapa 04 lo explica a fondo)
        _ => {
            // eprintln! escribe a stderr (Go: fmt.Fprintln(os.Stderr, ...)).
            eprintln!("Uso: devscan <ruta>");
            return; // sale de main; en C# sería `return;` o Environment.Exit
        }
    };

    // `read_dir` puede fallar (la carpeta no existe, sin permisos). Devuelve un `Result`:
    // `Ok(valor)` o `Err(error)`. No hay excepciones: el fallo es un valor y `match` te obliga
    // a mirarlo (Go: `entries, err := os.ReadDir(...)`; C#: Directory.GetDirectories lanza).
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("No se pudo leer '{root}': {e}");
            return;
        }
    };

    // `let mut` porque el contador cambia dentro del bucle.
    // Rust infiere `i32`; explícito sería `let mut found: u32 = 0;`.
    let mut found = 0;

    // `for x in iterador` (C#: foreach; Go: `for _, x := range`).
    for entry in entries {
        // Cada elemento también es un `Result` (leer una entrada puede fallar).
        // `continue` salta a la siguiente vuelta, igual que en C# y Go.
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();

        // `if` NO lleva paréntesis y la condición debe ser `bool` (nada de truthy como en Python).
        // `join` arma `<carpeta>\.git`; `exists()` pregunta al sistema de archivos.
        if path.join(".git").exists() {
            // `display()` permite imprimir una ruta con `{}` (PathBuf no implementa Display directo,
            // porque una ruta puede no ser UTF-8 válido).
            println!("{}", path.display());
            found += 1;
        }
    }

    println!("{found} repos encontrados");
}
