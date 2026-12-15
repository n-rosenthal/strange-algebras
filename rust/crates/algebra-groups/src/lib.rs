//! Grupos concretos e a linguagem de expressões sobre eles.

pub mod cyclic;
pub mod expr;

pub use algebra_core::{BinaryOperation, Expression, UnaryOperation};
pub use expr::{GroupExpr, InvOp, MulOp, GROUP_GRAMMAR};
