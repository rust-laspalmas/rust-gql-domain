<a href="https://graphql.org/"><img src="imgs/graphql.svg" align="left" width="250" alt="GraphQL"/></a>

# rust-gql-domain

> Shared, pure domain crate — compiles to **native and `wasm32`**.

<br clear="left"/>

Español: [README_ES.md](./README_ES.md)

The crate that **crosses the boundary** between the Rust GraphQL backend and the
Leptos frontend. It holds the domain types and their validation, so the exact same
rule runs on the server (native) and in the browser (wasm).

## What's inside

- `enum Role` (mirror of the GraphQL `Role`).
- Newtypes validated with [`garde`](https://crates.io/crates/garde): `UserId`
  (non-empty text id, **not** a UUID), `Email`, `UserName` — each with a `parse()`
  that validates on construction.
- The `User` aggregate (id, email, name, emailVerified, image, biography, createdAt).
- Feature `graphql` adds async-graphql derives — **enabled by the backend only**, so
  async-graphql never enters the wasm bundle.

## Requirements

- Rust **1.95+** (`rust-toolchain.toml` pins it)
- Target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`)

## Use

```bash
cargo build                                   # native
cargo build --target wasm32-unknown-unknown   # wasm
cargo build --features graphql                # with async-graphql derives
cargo test
```

As a path dependency:

```toml
# backend:
rust-gql-domain = { path = "../rust-gql-domain", features = ["graphql"] }
# frontend (wasm, no async-graphql):
rust-gql-domain = { path = "../rust-gql-domain" }
```

## The ecosystem

| Repo | What it contributes |
|------|---------------------|
| **rust-gql-domain** (this) | shared newtypes + validation (native **and** wasm) |
| [rust-gql-backend](https://github.com/rust-laspalmas/rust-gql-backend) | async-graphql + axum server; **emits** `schema.graphql` |
| [rust-gql-frontend](https://github.com/rust-laspalmas/rust-gql-frontend) | Leptos client that reuses this crate in the browser |
| [rust-gql-docs](https://github.com/rust-laspalmas/rust-gql-docs) | bilingual mdBook + rustdoc explaining the why |

---

<a href="https://rust-laspalmas.dev/"><img src="imgs/rust-laspalmas.svg" align="left" width="150" alt="Rust Las Palmas"/></a>

<br>

Part of the **GofiGeeks GraphQL → Rust** learning exploration by
[Rust Las Palmas](https://rust-laspalmas.dev) · [jesusperez.pro](https://jesusperez.pro).
Not a fork of the workshop — a companion.

<br clear="left"/>
