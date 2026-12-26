mod inventory;
mod menu;
mod product;
mod storage;

fn main() {
    // Conectar con SQLite
    let conexion = match storage::conectar() {
        Ok(conexion) => conexion,
        Err(error) => {
            eprintln!("Error al conectar con SQLite: {error}");
            return;
        }
    };

    // Preparar la tabla
    if let Err(error) = storage::crear_tabla_productos(&conexion) {
        eprintln!("Error al crear la tabla: {error}");
        return;
    }

    println!("Base de datos preparada correctamente.\n");

    // Solicitar datos del producto
    match menu::solicitar_datos_producto() {
        Ok((nombre, precio_centimos, stock, stock_minimo)) => {
            // Registrar producto
            match inventory::registrar_producto(
                &conexion,
                &nombre,
                precio_centimos,
                stock,
                stock_minimo,
            ) {
                Ok(producto) => {
                    let estado =
                        product::determinar_estado_producto(producto.stock, producto.stock_minimo);

                    let estado_texto = match estado {
                        product::EstadoProducto::Disponible => "Disponible",
                        product::EstadoProducto::PocasUnidades => "Pocas unidades",
                        product::EstadoProducto::Agotado => "Agotado",
                    };

                    println!("\n¡Producto registrado correctamente!");
                    println!("-----------------------------------");
                    println!("ID: {}", producto.id);
                    println!("Nombre: {}", producto.nombre);
                    println!(
                        "Precio: S/ {}.{:02}",
                        producto.precio_centimos / 100,
                        producto.precio_centimos % 100
                    );
                    println!("Stock: {}", producto.stock);
                    println!("Stock mínimo: {}", producto.stock_minimo);
                    println!("Estado: {}", estado_texto);
                }

                Err(error) => {
                    eprintln!("Error al registrar el producto: {error}");
                }
            }
        }

        Err(error) => {
            eprintln!("Error al solicitar los datos: {error}");
        }
    }
}
