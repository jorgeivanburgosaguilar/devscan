// Etapa 02.2: `Vec` y recursión (encontrar repos a cualquier profundidad).
//
// Uso: devscan <ruta>   -> busca repos git en TODAS las subcarpetas, no solo en el primer nivel.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

// `struct` agrupa datos con nombre (C#: class/record sin métodos; Go: struct).
// `PathBuf` es la ruta con dueño (C#: un `string` de ruta; Go: un `string`).
struct Repo {
    path: PathBuf,
}

// `impl` es el bloque donde van las funciones del tipo (Go: `func (r Repo) ...`; C#: dentro de la clase).
impl Repo {
    // Función asociada (sin `self`): equivale a un método `static` de C# o a `NewRepo()` de Go.
    // `new` es solo una convención, no un constructor especial. Se llama `Repo::new(...)`.
    fn new(path: PathBuf) -> Repo {
        Repo { path } // sintaxis corta: el campo `path` recibe la variable `path`
    }

    // Método (con `&self`): `&self` es el `this` de C# / el receptor de Go. Se llama `repo.print()`.
    fn print(&self) {
        println!("{}", self.path.display());
    }
}

// Búsqueda recursiva: si la carpeta tiene `.git` es un repo y NO se baja más (así no se entra a `.git` ni a
// los submódulos); si no, se revisa cada subcarpeta llamando a esta misma función.
//
// `&Path` es la ruta *prestada* ("solo la miro, no me la quedo"; el detalle llega en la etapa 04).
// `Vec<Repo>` es una lista que crece (C#: `List<Repo>`; Go: un slice `[]Repo`).
fn find_repos(dir: &Path) -> Vec<Repo> {
    if dir.join(".git").exists() {
        // `vec![...]` crea un `Vec` con esos elementos (aquí, uno solo).
        return vec![Repo::new(dir.to_path_buf())];
    }

    // `mut` porque vamos a agregarle elementos: sin `mut`, `extend` no compila (error E0596).
    let mut repos = Vec::new();

    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        // Sin permisos o la carpeta desapareció: se omite en silencio y se devuelve lo que haya (nada).
        Err(_) => return repos,
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();
        let name = entry.file_name();

        // Carpetas enormes que nunca contienen repos útiles: no vale la pena recorrerlas.
        if path.is_dir() && name != "node_modules" && name != "target" && name != ".venv" {
            // Recursión: la función se llama a sí misma (igual que en C# o Go).
            // `extend` mueve todos los repos del `Vec` hijo dentro de `repos` (C#: `AddRange`; Go: `append(a, b...)`).
            repos.extend(find_repos(&path));
        }
    }

    repos // sin `;` ni `return`: la última expresión del bloque es el valor que devuelve la función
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

    let repos = find_repos(Path::new(root));

    // `&repos` presta el `Vec` para recorrerlo sin consumirlo; por eso `repos.len()` sigue disponible después.
    // Sin el `&`, el `for` se quedaría con el `Vec` y la última línea no compilaría (E0382).
    for repo in &repos {
        repo.print();
    }

    println!("{} repos encontrados", repos.len());
}
