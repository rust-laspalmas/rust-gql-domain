//! Shared domain for GofiGeeks GQL.
//!
//! Pure types compiled to native (backend resolvers) and `wasm32` (Leptos
//! frontend validation). The `graphql` feature adds async-graphql derives and
//! is enabled only by the backend, so the frontend never pulls that dependency
//! into its wasm bundle.
#![forbid(unsafe_code)]

mod role;
mod user;

pub use role::Role;
pub use user::{Email, User, UserId, UserName};
