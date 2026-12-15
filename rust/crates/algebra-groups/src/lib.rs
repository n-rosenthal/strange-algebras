//! Grupos concretos, linguagem de expressões e parser.

pub mod cyclic;
pub mod expr;
pub mod parser;

pub use algebra_core::{BinaryOperation, Expression, UnaryOperation};
pub use expr::{GroupExpr, InvOp, MulOp, GROUP_GRAMMAR};
pub use parser::{parse, tokenize, ParseError, Token};
