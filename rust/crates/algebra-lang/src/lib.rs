//! Linguagem de expressões algébricas.
//!
//! Contém:
//! - a **sintaxe** ([`Term`]) — termo-álgebra livre, agnóstica ao átomo;
//! - a **semântica** ([`Interp`]) — interpretação genérica;
//! - a interpretação canônica sobre grupos ([`GroupInterp`]);
//! - descritores de operação ([`MulOp`], [`InvOp`]);
//! - a gramática declarativa ([`GROUP_GRAMMAR`]);
//! - o parser recursive-descent ([`parse`], [`tokenize`]).

pub mod interp;
pub mod parser;
pub mod term;

pub use interp::GroupInterp;
pub use parser::{parse, tokenize, ParseError, Token};
pub use term::{Interp, InvOp, MulOp, Term, GROUP_GRAMMAR};
