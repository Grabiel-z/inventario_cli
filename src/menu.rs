pub fn solicitar_datos_producto() -> std::io::Result<(String, u64, u32, u32)> {
    let nombre: String = cliclack::input("Nombre del producto: ").interact()?;

    let precio_centimos: u64 =
        cliclack::input("Precio en céntimos (ej. 1250 para S/ 12.50): ").interact()?;

    let stock: u32 = cliclack::input("Stock actual del producto: ").interact()?;

    let stock_minimo: u32 = cliclack::input("Stock mínimo del producto: ").interact()?;

    Ok((nombre, precio_centimos, stock, stock_minimo))
}
