//! Linguagem de expressões algébricas.
//!
//! Contém:
//! - a sintaxe (`GroupExpr<G>`) — termo-álgebra livre;
//! - descritores de operação (`MulOp`, `InvOp`);
//! - a gramática declarativa (`GROUP_GRAMMAR`);
//! - o parser recursive-descent (`parse`, `tokenize`).
//!
//! Não depende de nenhuma implementação concreta de grupo — apenas
//! de `algebra-core`.

pub mod expr;
pub mod parser;

pub use expr::{GroupExpr, InvOp, MulOp, GROUP_GRAMMAR};
pub use parser::{parse, tokenize, ParseError, Token};
