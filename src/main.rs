// Etapa 00: cargo, `main`, `println!` y keywords.
//
// `fn` declara una función (C#: `static void Main()`, Go: `func main()`).
// `main` es el punto de entrada; aquí no lee args (eso es la etapa 01).
fn main() {
    // `println!` termina en `!` porque es una MACRO, no una función.
    // Se expande en compilación y verifica el formato `{}` (C#: `Console.WriteLine($"...")`,
    // Go: `fmt.Println`). `env!` lee la versión de Cargo.toml en tiempo de compilación.
    println!("devscan v{}", env!("CARGO_PKG_VERSION"));

    // `let` crea una variable INMUTABLE por defecto (C#: como `readonly`; Go: no tiene equivalente).
    let name = "devscan";
    println!("Hola desde {name}");

    // Para poder cambiarla hay que pedirlo explícito con `mut`.
    let mut counter = 0;
    counter += 1;
    println!("counter = {counter}");

    // Prueba: quita `mut` de arriba y ejecuta `cargo build`.
    // El compilador dirá: "cannot assign twice to immutable variable".
}
