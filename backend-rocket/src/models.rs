use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Cliente {
    pub id: Option<i64>,
    pub nome: String,
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Produto {
    pub id: Option<i64>,
    pub nome: String,
    pub preco: f64,
    pub estoque: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NovoItemPedido {
    pub cliente_id: i64,
    pub produto_id: i64,
    pub quantidade: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemCarrinhoDetalhado {
    pub item_id: i64,
    pub produto_id: i64,
    pub produto_nome: String,
    pub preco_unitario: f64,
    pub quantidade: i32,
    pub subtotal: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CarrinhoResumo {
    pub pedido_id: i64,
    pub cliente_id: i64,
    pub status: String,
    pub itens: Vec<ItemCarrinhoDetalhado>,
    pub total: f64,
}