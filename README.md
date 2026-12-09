# devscan

Un CLI escrito en Rust que revisa una carpeta raíz (por ejemplo `D:\Desarrollo`), encuentra todos los repositorios git que hay dentro y te dice en qué estado está cada uno.

## La idea

Con el tiempo se acumulan decenas de repos: unos a medias, otros sin pushear, otros abandonados y otros llenos de `node_modules` o `target`. `devscan` responde en un solo reporte a preguntas como:

- ¿Qué tengo sin commitear o sin pushear?
- ¿Qué ramas no tienen upstream, o qué repos no tienen remoto (solo existen en mi disco)?
- ¿Qué repos llevan meses sin tocarse?
- ¿Cuánto espacio ocupa la basura de build (`node_modules`, `target`, `bin/obj`, `vendor`, `.venv`…)?
- ¿Qué repos están atrasados respecto a su remoto?
- ¿Qué repos están archivados, son forks o tienen PRs/issues abiertos en GitHub?

## Comandos

```
devscan [ruta]          # todas las categorías en un solo reporte
devscan pending [ruta]  # sin commitear, sin pushear, rama sin upstream, sin remoto
devscan stale   [ruta]  # sin commits en N días (90 por defecto)
devscan junk    [ruta]  # basura de build + tamaño + comando sugerido para borrarla
devscan behind  [ruta]  # git fetch en paralelo → commits adelante/atrás
devscan github  [ruta]  # API de GitHub: archivado, fork, rama por defecto, último push, PRs/issues
```

## Decisiones de diseño

- **Sin detección de tipo de proyecto**: en los monorepos es ambigua.
- **Nombre del repo**: `owner/repo` si `origin` es de GitHub (https o ssh); si no, el nombre de la carpeta.
- **Nunca borra nada**: `junk` solo imprime el comando sugerido (`Remove-Item -Recurse -Force "…"`).
- **`git` como proceso externo**, con salida pensada para máquinas (`status --porcelain=v2 --branch`, `log -1 --format=%ct`, `remote get-url origin`).
- **`gh` solo para el token** (`gh auth token`); la red la hace Rust directamente (reqwest/tokio y un socket TCP).
- **Cada categoría es una `Inspection`** (trait); `devscan` sin subcomando las ejecuta todas.
- **Sin dependencias externas al inicio**: las crates entran cuando el capítulo del libro las pide.

## Cómo se construye

El proyecto se desarrolla por etapas pequeñas (una por commit, `etapa-NN: <descripción>`), siguiendo el libro
[Rust for C# Programmers](https://microsoft.github.io/RustTraining/csharp-book/ch00-introduction.html).
Cada etapa añade pocos conceptos de Rust y ~50–150 líneas de código. El plan completo está en [`CLAUDE.md`](CLAUDE.md).

```
cargo run -- D:\Desarrollo
cargo fmt
cargo clippy -- -D warnings
cargo test
```

## Aviso: proyecto de aprendizaje

Este repositorio existe **solo para aprender Rust**. No es un producto ni busca serlo: el código prioriza ser didáctico
(comentarios, comparaciones con C#/Go, errores del compilador explicados) sobre ser óptimo o estable. Puede cambiar o
romperse entre etapas, y no ofrece ninguna garantía ni soporte. Lo uso para mis propios fines.

## Licencia

Dominio público bajo [The Unlicense](LICENSE). Puedes copiar, modificar, usar y distribuir este código
para cualquier fin, sin condiciones.
