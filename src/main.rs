// Etapa 02.1: `struct` e `impl` (un tipo propio con datos y funciones).
//
// Uso: devscan <ruta>   -> igual que la etapa 01 (solo primer nivel), pero cada repo ahora es un `Repo`.
use std::env;
use std::fs;
use std::path::PathBuf;

// `struct` agrupa datos con nombre (C#: class/record sin métodos; Go: struct).
// `PathBuf` es la ruta con dueño (C#: un `string` de ruta; Go: un `string`).
struct Repo {
    path: PathBuf,
}

// `impl` es el bloque donde van las funciones del tipo. Aparte de los datos, como en Go
// (`func (r Repo) ...`); en C# irían dentro de la clase.
impl Repo {
    // Función asociada (sin `self`): equivale a un método `static` de C# o a `NewRepo()` de Go.
    // Rust no tiene constructores especiales: `new` es solo una convención. Se llama `Repo::new(...)`.
    fn new(path: PathBuf) -> Repo {
        Repo { path } // sintaxis corta: el campo `path` recibe la variable `path`
    }

    // Método (con `&self`): `&self` es el `this` de C# / el receptor de Go. Se llama `repo.print()`.
    // El `&` significa "solo lo miro, no me lo quedo" (el detalle llega en la etapa 04).
    fn print(&self) {
        println!("{}", self.path.display());
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // NOTA: usar `match` aquí es solo con fines didácticos. Con dos casos, un `if args.len() != 2 { ...; return; }`
    // seguido de `let root = &args[1];` sería más simple y más idiomático. `match` brilla con muchos casos
    // o al desestructurar enums/`Option`/`Result` (etapa 03 en adelante).
    let root = match args.len() {
        2 => &args[1],
        _ => {
            eprintln!("Uso: devscan <ruta>");
            return;
        }
    };

    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("No se pudo leer '{root}': {e}");
            return;
        }
    };

    let mut found = 0;

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();

        if path.join(".git").exists() {
            // `path` se entrega a `Repo::new` y ya no se usa después (por eso no hace falta `&`;
            // el porqué completo está en la etapa 04).
            let repo = Repo::new(path);
            repo.print();
            found += 1;
        }
    }

    println!("{found} repos encontrados");
}
