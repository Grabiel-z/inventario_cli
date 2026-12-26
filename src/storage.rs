use rusqlite::{Connection, Result, params};

// Abrir o crear la base de datos
pub fn conectar() -> Result<Connection> {
    Connection::open("data/inventario.db")
}

// Crear la tabla de productos
pub fn crear_tabla_productos(conexion: &Connection) -> Result<()> {
    conexion.execute(
        "
        CREATE TABLE IF NOT EXISTS productos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre TEXT NOT NULL,
            precio_centimos INTEGER NOT NULL CHECK (precio_centimos >= 0),
            stock INTEGER NOT NULL CHECK (stock >= 0),
            stock_minimo INTEGER NOT NULL CHECK (stock_minimo >= 0)
        )
        ",
        [],
    )?;

    Ok(())
}

// Insertar un producto
pub fn insertar_producto(
    conexion: &Connection,
    nombre: &str,
    precio_centimos: u64,
    stock: u32,
    stock_minimo: u32,
) -> Result<i64> {
    let precio_centimos = i64::try_from(precio_centimos)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;

    conexion.execute(
        "
        INSERT INTO productos (nombre, precio_centimos, stock, stock_minimo)
        VALUES (?1, ?2, ?3, ?4)
        ",
        params![
            nombre,
            precio_centimos,
            i64::from(stock),
            i64::from(stock_minimo)
        ],
    )?;

    Ok(conexion.last_insert_rowid())
}
