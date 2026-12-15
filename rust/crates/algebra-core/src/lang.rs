//! Traços que representam uma linguagem de expressões algébricas.
//!
//! A ideia é separar *o que* uma expressão faz (avaliar) de *como* ela
//! é construída (operadores binários/unários/literais).

/// Uma expressão que pode ser avaliada em um valor.
pub trait Expression {
    /// O tipo do valor denotado pela expressão.
    type Value;

    /// Avalia a expressão, produzindo seu valor.
    fn eval(&self) -> Self::Value;
}

/// Um descritor de operação binária sobre expressões do tipo `E`.
///
/// Implementações típicas são tipos sem estado (ZSTs) que sabem como
/// combinar duas sub-expressões em uma nova expressão.
pub trait BinaryOperation<E> {
    fn apply(&self, lhs: E, rhs: E) -> E;
}

/// Um descritor de operação unária sobre expressões do tipo `E`.
pub trait UnaryOperation<E> {
    fn apply(&self, operand: E) -> E;
}

/// Um descritor de literal: constrói uma expressão a partir de um valor.
pub trait Literal<E> {
    type Raw;
    fn literal(&self, raw: Self::Raw) -> E;
}
