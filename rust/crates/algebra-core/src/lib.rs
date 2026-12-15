//! Núcleo algébrico: traits fundamentais e linguagem de expressões.

pub mod grammar;
pub mod lang;

pub use lang::{BinaryOperation, Expression, Literal, UnaryOperation};

/// Um grupo: tipo com operação binária associativa, identidade e inverso.
///
/// # Exemplos
///
/// ```
/// use algebra_core::Group;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// struct Trivial;
///
/// impl Group for Trivial {
///     fn identity() -> Self { Trivial }
///     fn op(&self, _: &Self) -> Self { Trivial }
///     fn inverse(&self) -> Self { Trivial }
/// }
///
/// assert_eq!(Trivial::identity().op(&Trivial), Trivial);
/// ```
pub trait Group {
    fn identity() -> Self;
    #[must_use]
    fn op(&self, other: &Self) -> Self;
    #[must_use]
    fn inverse(&self) -> Self;
}
