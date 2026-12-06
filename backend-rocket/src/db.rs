use rusqlite::{Connection, Result};
use std::sync::Mutex;

pub struct DbConn(pub Mutex<Connection>);

pub fn init_db(db_path: &str) -> Result<Connection> {
    let conn = Connection::open(db_path)?;

    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS clientes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nome TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE
        );

        CREATE TABLE IF NOT EXISTS produtos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nome TEXT NOT NULL,
            preco REAL NOT NULL,
            estoque INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS pedidos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            cliente_id INTEGER NOT NULL,
            status TEXT NOT NULL DEFAULT 'ABERTO',
            FOREIGN KEY (cliente_id) REFERENCES clientes(id)
        );

        CREATE TABLE IF NOT EXISTS itens_pedido (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            pedido_id INTEGER NOT NULL,
            produto_id INTEGER NOT NULL,
            quantidade INTEGER NOT NULL,
            preco_unitario REAL NOT NULL,
            FOREIGN KEY (pedido_id) REFERENCES pedidos(id) ON DELETE CASCADE,
            FOREIGN KEY (produto_id) REFERENCES produtos(id)
        );
        ",
    )?;

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM produtos", [], |r| r.get(0))?;
    if count == 0 {
        conn.execute(
            "INSERT INTO produtos (nome, preco, estoque) VALUES (?1, ?2, ?3)",
            ("Teclado Mecânico", 350.00, 15),
        )?;
        conn.execute(
            "INSERT INTO produtos (nome, preco, estoque) VALUES (?1, ?2, ?3)",
            ("Mouse Gamer", 180.00, 25),
        )?;
        conn.execute(
            "INSERT INTO produtos (nome, preco, estoque) VALUES (?1, ?2, ?3)",
            ("Monitor 27 pol", 1250.00, 8),
        )?;
    }

    Ok(conn)
}