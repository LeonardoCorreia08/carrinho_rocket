use crate::db::DbConn;
use crate::models::{
    CarrinhoResumo, Cliente, ItemCarrinhoDetalhado, LoginRequest, NovoItemPedido, Produto,
};
use rocket::http::Status;
use rocket::serde::json::Json;
use rocket::{delete, get, post, put, State};
use rusqlite::{params, OptionalExtension};

// ==================== CRUD CLIENTE & LOGIN ====================

#[post("/clientes", format = "json", data = "<cliente>")]
pub fn criar_cliente(db: &State<DbConn>, cliente: Json<Cliente>) -> Result<Json<Cliente>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    conn.execute(
        "INSERT INTO clientes (nome, email) VALUES (?1, ?2)",
        params![cliente.nome, cliente.email],
    )
    .map_err(|_| Status::BadRequest)?;

    let id = conn.last_insert_rowid();
    Ok(Json(Cliente {
        id: Some(id),
        nome: cliente.nome.clone(),
        email: cliente.email.clone(),
    }))
}

#[post("/login", format = "json", data = "<dados>")]
pub fn login_cliente(
    db: &State<DbConn>,
    dados: Json<LoginRequest>,
) -> Result<Json<Cliente>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    conn.query_row(
        "SELECT id, nome, email FROM clientes WHERE email = ?1",
        params![dados.email],
        |row| {
            Ok(Cliente {
                id: Some(row.get(0)?),
                nome: row.get(1)?,
                email: row.get(2)?,
            })
        },
    )
    .map(Json)
    .map_err(|_| Status::NotFound)
}

#[get("/clientes")]
pub fn listar_clientes(db: &State<DbConn>) -> Result<Json<Vec<Cliente>>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    let mut stmt = conn
        .prepare("SELECT id, nome, email FROM clientes")
        .map_err(|_| Status::InternalServerError)?;

    let lista = stmt
        .query_map([], |row| {
            Ok(Cliente {
                id: Some(row.get(0)?),
                nome: row.get(1)?,
                email: row.get(2)?,
            })
        })
        .map_err(|_| Status::InternalServerError)?
        .filter_map(Result::ok)
        .collect();

    Ok(Json(lista))
}

#[get("/clientes/<id>")]
pub fn buscar_cliente_por_id(db: &State<DbConn>, id: i64) -> Result<Json<Cliente>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    conn.query_row(
        "SELECT id, nome, email FROM clientes WHERE id = ?1",
        params![id],
        |row| {
            Ok(Cliente {
                id: Some(row.get(0)?),
                nome: row.get(1)?,
                email: row.get(2)?,
            })
        },
    )
    .map(Json)
    .map_err(|_| Status::NotFound)
}

#[put("/clientes/<id>", format = "json", data = "<cliente>")]
pub fn atualizar_cliente(
    db: &State<DbConn>,
    id: i64,
    cliente: Json<Cliente>,
) -> Result<Json<Cliente>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    let linhas = conn
        .execute(
            "UPDATE clientes SET nome = ?1, email = ?2 WHERE id = ?3",
            params![cliente.nome, cliente.email, id],
        )
        .map_err(|_| Status::BadRequest)?;

    if linhas == 0 {
        return Err(Status::NotFound);
    }

    Ok(Json(Cliente {
        id: Some(id),
        nome: cliente.nome.clone(),
        email: cliente.email.clone(),
    }))
}

#[delete("/clientes/<id>")]
pub fn deletar_cliente(db: &State<DbConn>, id: i64) -> Result<Status, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    let linhas = conn
        .execute("DELETE FROM clientes WHERE id = ?1", params![id])
        .map_err(|_| Status::BadRequest)?;

    if linhas == 0 {
        Err(Status::NotFound)
    } else {
        Ok(Status::NoContent)
    }
}

// ==================== LISTA DE PRODUTOS ====================

#[get("/produtos")]
pub fn listar_produtos(db: &State<DbConn>) -> Result<Json<Vec<Produto>>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    let mut stmt = conn
        .prepare("SELECT id, nome, preco, estoque FROM produtos")
        .map_err(|_| Status::InternalServerError)?;

    let produtos = stmt
        .query_map([], |row| {
            Ok(Produto {
                id: Some(row.get(0)?),
                nome: row.get(1)?,
                preco: row.get(2)?,
                estoque: row.get(3)?,
            })
        })
        .map_err(|_| Status::InternalServerError)?
        .filter_map(Result::ok)
        .collect();

    Ok(Json(produtos))
}

// ==================== CARRINHO DE COMPRAS ====================

#[post("/carrinho/adicionar", format = "json", data = "<novo_item>")]
pub fn adicionar_dados_pedido(
    db: &State<DbConn>,
    novo_item: Json<NovoItemPedido>,
) -> Result<Json<CarrinhoResumo>, Status> {
    if novo_item.quantidade <= 0 {
        return Err(Status::BadRequest);
    }

    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;

    let (preco_unitario, estoque): (f64, i32) = conn
        .query_row(
            "SELECT preco, estoque FROM produtos WHERE id = ?1",
            params![novo_item.produto_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| Status::NotFound)?;

    if estoque < novo_item.quantidade {
        return Err(Status::BadRequest);
    }

    let pedido_id: i64 = match conn
        .query_row(
            "SELECT id FROM pedidos WHERE cliente_id = ?1 AND status = 'ABERTO'",
            params![novo_item.cliente_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| Status::InternalServerError)?
    {
        Some(id) => id,
        None => {
            conn.execute(
                "INSERT INTO pedidos (cliente_id, status) VALUES (?1, 'ABERTO')",
                params![novo_item.cliente_id],
            )
            .map_err(|_| Status::BadRequest)?;
            conn.last_insert_rowid()
        }
    };

    let item_existente: Option<(i64, i32)> = conn
        .query_row(
            "SELECT id, quantidade FROM itens_pedido WHERE pedido_id = ?1 AND produto_id = ?2",
            params![pedido_id, novo_item.produto_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| Status::InternalServerError)?;

    match item_existente {
        Some((item_id, qtd_atual)) => {
            conn.execute(
                "UPDATE itens_pedido SET quantidade = ?1 WHERE id = ?2",
                params![qtd_atual + novo_item.quantidade, item_id],
            )
            .map_err(|_| Status::InternalServerError)?;
        }
        None => {
            conn.execute(
                "INSERT INTO itens_pedido (pedido_id, produto_id, quantidade, preco_unitario) VALUES (?1, ?2, ?3, ?4)",
                params![pedido_id, novo_item.produto_id, novo_item.quantidade, preco_unitario],
            )
            .map_err(|_| Status::InternalServerError)?;
        }
    }

    drop(conn);
    ver_carrinho(db, novo_item.cliente_id)
}

#[get("/carrinho/<cliente_id>")]
pub fn ver_carrinho(db: &State<DbConn>, cliente_id: i64) -> Result<Json<CarrinhoResumo>, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;

    let pedido_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM pedidos WHERE cliente_id = ?1 AND status = 'ABERTO'",
            params![cliente_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| Status::InternalServerError)?;

    let Some(pedido_id) = pedido_id else {
        return Ok(Json(CarrinhoResumo {
            pedido_id: 0,
            cliente_id,
            status: "VAZIO".to_string(),
            itens: vec![],
            total: 0.0,
        }));
    };

    let mut stmt = conn
        .prepare(
            "SELECT i.id, i.produto_id, p.nome, i.preco_unitario, i.quantidade
             FROM itens_pedido i
             JOIN produtos p ON p.id = i.produto_id
             WHERE i.pedido_id = ?1",
        )
        .map_err(|_| Status::InternalServerError)?;

    let mut total = 0.0;
    let itens: Vec<ItemCarrinhoDetalhado> = stmt
        .query_map(params![pedido_id], |row| {
            let preco_unitario: f64 = row.get(3)?;
            let quantidade: i32 = row.get(4)?;
            let subtotal = preco_unitario * quantidade as f64;
            Ok(ItemCarrinhoDetalhado {
                item_id: row.get(0)?,
                produto_id: row.get(1)?,
                produto_nome: row.get(2)?,
                preco_unitario,
                quantidade,
                subtotal,
            })
        })
        .map_err(|_| Status::InternalServerError)?
        .filter_map(Result::ok)
        .inspect(|item| total += item.subtotal)
        .collect();

    Ok(Json(CarrinhoResumo {
        pedido_id,
        cliente_id,
        status: "ABERTO".to_string(),
        itens,
        total,
    }))
}

#[delete("/carrinho/item/<item_id>")]
pub fn remover_item_carrinho(db: &State<DbConn>, item_id: i64) -> Result<Status, Status> {
    let conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    let linhas = conn
        .execute("DELETE FROM itens_pedido WHERE id = ?1", params![item_id])
        .map_err(|_| Status::InternalServerError)?;

    if linhas == 0 {
        Err(Status::NotFound)
    } else {
        Ok(Status::NoContent)
    }
}

#[post("/carrinho/finalizar/<cliente_id>")]
pub fn finalizar_carrinho(
    db: &State<DbConn>,
    cliente_id: i64,
) -> Result<Json<CarrinhoResumo>, Status> {
    let resumo = ver_carrinho(db, cliente_id)?.into_inner();
    if resumo.itens.is_empty() {
        return Err(Status::BadRequest);
    }

    let mut conn = db.0.lock().map_err(|_| Status::InternalServerError)?;
    let tx = conn.transaction().map_err(|_| Status::InternalServerError)?;

    for item in &resumo.itens {
        let estoque_atual: i32 = tx
            .query_row(
                "SELECT estoque FROM produtos WHERE id = ?1",
                params![item.produto_id],
                |r| r.get(0),
            )
            .map_err(|_| Status::InternalServerError)?;

        if estoque_atual < item.quantidade {
            return Err(Status::BadRequest);
        }

        tx.execute(
            "UPDATE produtos SET estoque = estoque - ?1 WHERE id = ?2",
            params![item.quantidade, item.produto_id],
        )
        .map_err(|_| Status::InternalServerError)?;
    }

    tx.execute(
        "UPDATE pedidos SET status = 'FINALIZADO' WHERE id = ?1",
        params![resumo.pedido_id],
    )
    .map_err(|_| Status::InternalServerError)?;

    tx.commit().map_err(|_| Status::InternalServerError)?;

    Ok(Json(CarrinhoResumo {
        status: "FINALIZADO".to_string(),
        ..resumo
    }))
}