pub struct Producto {
    pub id: i64,
    pub nombre: String,
    pub precio_centimos: u64,
    pub stock: u32,
    pub stock_minimo: u32,
}

// Estados posibles de los productos
pub enum EstadoProducto {
    Disponible,
    PocasUnidades,
    Agotado,
}

pub fn determinar_estado_producto(stock: u32, stock_minimo: u32) -> EstadoProducto {
    if stock > stock_minimo {
        EstadoProducto::Disponible
    } else if stock > 0 {
        EstadoProducto::PocasUnidades
    } else {
        EstadoProducto::Agotado
    }
}
