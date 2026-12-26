use rusqlite::{Connection, Result};

use crate::product::Producto;
use crate::storage;

// Registrar un producto en el inventario
pub fn registrar_producto(
    conexion: &Connection,
    nombre: &str,
    precio_centimos: u64,
    stock: u32,
    stock_minimo: u32,
) -> Result<Producto> {
    let id = storage::insertar_producto(conexion, nombre, precio_centimos, stock, stock_minimo)?;

    Ok(Producto {
        id,
        nombre: nombre.to_string(),
        precio_centimos,
        stock,
        stock_minimo,
    })
}
