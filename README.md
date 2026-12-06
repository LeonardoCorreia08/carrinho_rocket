#  Carrinho de Compras Full-Stack (Rust + Rocket + Angular)

Projeto prático desenvolvido para o **Desafio da DIO**, implementando uma aplicação completa de e-commerce com **API REST em Rust (Rocket + SQLite)** e interface web reativa em **Angular** com proteção de rotas (*Route Guards*).

---

##  Arquitetura do Projeto

```text
carrinho_rocket/
├── backend-rocket/         # API REST em Rust com Rocket 0.5 e SQLite
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs         # Configuração do servidor, rotas e Fairing de CORS
│       ├── db.rs           # Conexão SQLite, criação de tabelas e seed inicial
│       ├── models.rs       # Estruturas de dados (Cliente, Produto, Pedido, Carrinho)
│       └── routes.rs       # Endpoints REST (CRUD Clientes, Produtos e Carrinho)
│
├── frontend-angular/       # Aplicação SPA em Angular (Standalone Components)
│   └── src/app/
│       ├── components/     # Telas de Login/Cadastro e Carrinho de Compras
│       ├── guards/         # authGuard (proteção de rotas autenticadas)
│       ├── models/         # Interfaces TypeScript
│       └── services/       # Integração HTTP com a API Rocket
│
├── iniciar_projeto.bat     # Script Windows para iniciar Backend e Frontend juntos
├── .gitignore              # Arquivos ignorados (target/, node_modules/, *.db)
└── README.md
```

---

##  Funcionalidades Implementadas

### Backend (`backend-rocket`)
- **Persistência com SQLite (`rusqlite`)**: Criação automática do banco `carrinho.db` e população inicial do catálogo de produtos.
- **Liberação de CORS**: *Fairing* customizado no Rocket habilitando requisições `GET`, `POST`, `PUT`, `DELETE` e `OPTIONS`.
- **CRUD de Clientes & Autenticação**: Cadastro, login por e-mail, listagem, busca por ID, atualização e remoção.
- **Gestão de Pedidos e Estoque**: Adição/incremento de itens no carrinho, remoção de itens, cálculo automático de subtotais e finalização transacional com baixa de estoque.

### Frontend (`frontend-angular`)
- **Proteção de Rotas (`authGuard`)**: Redireciona automaticamente usuários não autenticados para `/login`.
- **Fluxo de Sessão**: Cadastro de novos clientes, login de clientes existentes e botão de logout (`Sair`).
- **Catálogo e Carrinho Interativo**: Listagem dinâmica de produtos, controle de disponibilidade em estoque, resumo do pedido em tempo real e confirmação de compra.

---

##  Pré-requisitos

- **Rust & Cargo** (1.75+) — [Instalar Rust](https://www.rust-lang.org/tools/install)
- **Node.js & npm** (18+ LTS) — [Instalar Node.js](https://nodejs.org/)

---

##  Como Executar

### Opção 1: Execução Automática (Windows)
Dê um duplo clique no arquivo **`iniciar_projeto.bat`** na raiz do projeto. Ele abrirá automaticamente dois terminais (Backend e Frontend) e carregará `http://localhost:4200` no navegador.

### Opção 2: Execução Manual

1. **Iniciar o Backend (Terminal 1):**
   ```bash
   cd backend-rocket
   cargo run
   ```
   A API estará disponível em `http://127.0.0.1:8000/api`.

2. **Iniciar o Frontend (Terminal 2):**
   ```bash
   cd frontend-angular
   npm install
   npm start
   ```
   Acesse `http://localhost:4200` no navegador.

---

##  Endpoints da API

| Método | Rota | Descrição |
| :--- | :--- | :--- |
| `POST` | `/api/clientes` | Cadastra um novo cliente |
| `POST` | `/api/login` | Autentica um cliente pelo e-mail |
| `GET` | `/api/clientes` | Lista todos os clientes |
| `GET` | `/api/clientes/<id>` | Busca um cliente por ID |
| `PUT` | `/api/clientes/<id>` | Atualiza os dados de um cliente |
| `DELETE` | `/api/clientes/<id>` | Remove um cliente |
| `GET` | `/api/produtos` | Lista os produtos disponíveis e estoque |
| `POST` | `/api/carrinho/adicionar` | Adiciona um item ao pedido aberto do cliente |
| `GET` | `/api/carrinho/<cliente_id>` | Retorna os itens e o valor total do carrinho |
| `DELETE` | `/api/carrinho/item/<item_id>` | Remove um item específico do carrinho |
| `POST` | `/api/carrinho/finalizar/<cliente_id>` | Finaliza o pedido e dá baixa no estoque |

---

Desenvolvido paraa o — *Desafio da DIO*.