# 📦 Inventario CLI

Aplicación de línea de comandos desarrollada en **Rust** para registrar productos y gestionar información básica de inventario mediante una base de datos SQLite.

El proyecto busca aplicar fundamentos de Rust, separación de responsabilidades, persistencia de datos y manejo de errores en una aplicación práctica.

## ✨ Características

- 📝 Registro de productos.
- 💾 Persistencia de datos mediante SQLite.
- 🔢 Identificación automática de productos.
- 💰 Almacenamiento de precios en céntimos para evitar errores de precisión decimal.
- 📊 Control de stock actual y stock mínimo.
- 🚦 Clasificación automática del estado del inventario:
  - **Disponible:** stock superior al mínimo.
  - **Pocas unidades:** stock positivo igual o inferior al mínimo.
  - **Agotado:** stock igual a cero.
- 🛡️ Validaciones a nivel de base de datos mediante restricciones SQL.

## 🛠️ Tecnologías

| Tecnología | Uso |
|---|---|
| [Rust](https://www.rust-lang.org/) | Lenguaje de programación |
| [SQLite](https://www.sqlite.org/) | Base de datos |
| [rusqlite](https://crates.io/crates/rusqlite) | Conexión e interacción con SQLite |
| [cliclack](https://crates.io/crates/cliclack) | Interfaz interactiva de terminal |
| Cargo | Gestión de dependencias y compilación |

## 📂 Estructura del proyecto

```text
inventario_cli/
├── data/
│   └── inventario.db       # Base de datos local (no versionada)
├── src/
│   ├── main.rs             # Punto de entrada
│   ├── menu.rs             # Entrada de datos por terminal
│   ├── product.rs          # Modelo y estados del producto
│   ├── inventory.rs        # Lógica del inventario
│   └── storage.rs          # Persistencia con SQLite
├── .gitignore
├── Cargo.lock
└── Cargo.toml
```

## ⚙️ Requisitos

- [Rust](https://www.rust-lang.org/tools/install) y Cargo.
- Sistema operativo compatible con Rust.

## 🚀 Instalación y ejecución

**1. Clonar el repositorio**

```bash
git clone git@github.com:Grabiel-z/inventario_cli.git
cd inventario_cli
```

**2. Ejecutar el proyecto**

```bash
cargo run
```

La aplicación preparará automáticamente la base de datos y la tabla de productos antes de iniciar el registro.

**3. Compilar en modo release**

```bash
cargo build --release
```

El ejecutable se encontrará en:

```text
target/release/inventario_cli
```

## 🗄️ Base de datos

El proyecto utiliza SQLite para almacenar los productos.

La tabla `productos` contiene los siguientes campos:

| Campo | Tipo | Descripción |
|---|---|---|
| id | INTEGER | Identificador único |
| nombre | TEXT | Nombre del producto |
| precio_centimos | INTEGER | Precio expresado en céntimos |
| stock | INTEGER | Cantidad disponible |
| stock_minimo | INTEGER | Umbral mínimo de existencias |

La base de datos se genera localmente y está excluida del control de versiones.

## 🎯 Objetivos de aprendizaje

Este proyecto forma parte de mi proceso de aprendizaje de Rust y permite practicar:

- Organización del código mediante módulos.
- Estructuras y enumeraciones (`struct` y `enum`).
- Manejo de errores con `Result`.
- Uso del operador `?`.
- Interacción con bases de datos relacionales.
- Consultas SQL parametrizadas.
- Separación entre lógica de negocio y persistencia.

## 📌 Estado del proyecto

**En desarrollo.**

El proyecto puede ampliarse con nuevas funcionalidades de gestión de inventario.

## 👨‍💻 Autor

**Grabiel-z**

- GitHub: [@Grabiel-z](https://github.com/Grabiel-z)

---

Desarrollado con 🦀 Rust.
