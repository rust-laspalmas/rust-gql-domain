<a href="https://graphql.org/"><img src="imgs/graphql.svg" align="left" width="250" alt="GraphQL"/></a>

# rust-gql-domain

> Crate de dominio puro y compartido — compila a **native y `wasm32`**.

<br clear="left"/>

English: [README.md](./README.md)

El crate que **cruza la frontera** entre el backend GraphQL Rust y el frontend
Leptos. Contiene los tipos de dominio y su validación, de modo que la misma regla
corre en el servidor (native) y en el navegador (wasm).

## Qué contiene

- `enum Role` (espejo del `Role` GraphQL).
- Newtypes validados con [`garde`](https://crates.io/crates/garde): `UserId` (id
  `text` no vacío, **no** UUID), `Email`, `UserName` — cada uno con `parse()` que
  valida al construir.
- El agregado `User` (id, email, name, emailVerified, image, biography, createdAt).
- La feature `graphql` añade los derives de async-graphql — **la activa sólo el
  backend**, así async-graphql nunca entra en el bundle wasm.

## Requisitos

- Rust **1.95+** (fijado en `rust-toolchain.toml`)
- Target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`)

## Uso

```bash
cargo build                                   # native
cargo build --target wasm32-unknown-unknown   # wasm
cargo build --features graphql                # con derives async-graphql
cargo test
```

Como dependencia por path:

```toml
# backend:
rust-gql-domain = { path = "../rust-gql-domain", features = ["graphql"] }
# frontend (wasm, sin async-graphql):
rust-gql-domain = { path = "../rust-gql-domain" }
```

## El ecosistema

| Repo | Qué aporta |
|------|------------|
| **rust-gql-domain** (este) | newtypes + validación compartidos (native **y** wasm) |
| [rust-gql-backend](https://github.com/rust-laspalmas/rust-gql-backend) | servidor async-graphql + axum; **emite** `schema.graphql` |
| [rust-gql-frontend](https://github.com/rust-laspalmas/rust-gql-frontend) | cliente Leptos que reusa este crate en el navegador |
| [rust-gql-docs](https://github.com/rust-laspalmas/rust-gql-docs) | mdBook bilingüe + rustdoc con el porqué |

---

<a href="https://rust-laspalmas.dev/"><img src="imgs/rust-laspalmas.svg" align="left" width="150" alt="Rust Las Palmas"/></a>

<br>

Parte de la exploración de aprendizaje **GraphQL de GofiGeeks → Rust** por
[Rust Las Palmas](https://rust-laspalmas.dev) · [jesusperez.pro](https://jesusperez.pro).
No es un fork del taller — es un complemento.

<br clear="left"/>
