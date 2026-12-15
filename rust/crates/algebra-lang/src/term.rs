//! Linguagem de expressões: termo-álgebra livre sobre `A`.
//!
//! A sintaxe ([`Term`]) é agnóstica: não depende de `A` ser grupo, nem
//! de qualquer estrutura. A semântica ([`Interp`]) é fornecida de fora
//! — cada estrutura traz sua própria interpretação.

use std::fmt;
use std::ops::Mul;

use algebra_core::grammar::{Alternative, Grammar, Rule, Symbol};
use algebra_core::{BinaryOperation, Group, UnaryOperation};

/// Uma expressão sintática com átomos de tipo `A`.
///
/// A assinatura é `{1, ·, ⁻¹}`. O tipo do valor é decidido *depois*,
/// pela [`Interp`] escolhida.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term<A> {
    One,
    Atom(A),
    Inv(Box<Term<A>>),
    Mul(Box<Term<A>>, Box<Term<A>>),
}

/// A interpretação de um [`Term<A>`] em uma estrutura.
///
/// A implementação fornece o significado de cada operação da assinatura
/// (`one`, `atom`, `inv`, `mul`). O tipo do valor é escolhido pela
/// própria interpretação (`type Value`).
pub trait Interp<A> {
    type Value;
    #[must_use]
    fn one(&self) -> Self::Value;
    #[must_use]
    fn atom(&self, a: &A) -> Self::Value;
    #[must_use]
    fn inv(&self, v: &Self::Value) -> Self::Value;
    #[must_use]
    fn mul(&self, x: &Self::Value, y: &Self::Value) -> Self::Value;
}

impl<A> Term<A> {
    #[must_use]
    pub fn one() -> Self {
        Term::One
    }
    #[must_use]
    pub fn atom(a: A) -> Self {
        Term::Atom(a)
    }
    #[must_use]
    pub fn inv(self) -> Self {
        Term::Inv(Box::new(self))
    }

    /// Avalia o termo usando a interpretação fornecida.
    #[must_use]
    pub fn eval_with<I: Interp<A>>(&self, interp: &I) -> I::Value {
        match self {
            Term::One => interp.one(),
            Term::Atom(a) => interp.atom(a),
            Term::Inv(e) => interp.inv(&e.eval_with(interp)),
            Term::Mul(a, b) => interp.mul(&a.eval_with(interp), &b.eval_with(interp)),
        }
    }
}

/// `*` sobre expressões: combina duas sub-expressões em `Mul`.
impl<A> Mul for Term<A> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Term::Mul(Box::new(self), Box::new(rhs))
    }
}

/// Atalho para o caso comum: `A` já é um elemento de `G: Group`.
///
/// Equivale a `eval_with(&GroupInterp::<G>::new())`.
impl<G: Group + Clone> Term<G> {
    #[must_use]
    pub fn eval(&self) -> G {
        self.eval_with(&crate::interp::GroupInterp::<G>::new())
    }
}

/// Descritor da operação binária `*` sobre [`Term<A>`].
#[derive(Clone, Copy, Debug, Default)]
pub struct MulOp;

impl<A> BinaryOperation<Term<A>> for MulOp {
    fn apply(&self, lhs: Term<A>, rhs: Term<A>) -> Term<A> {
        lhs * rhs
    }
}

/// Descritor da operação unária `⁻¹` sobre [`Term<A>`].
#[derive(Clone, Copy, Debug, Default)]
pub struct InvOp;

impl<A> UnaryOperation<Term<A>> for InvOp {
    fn apply(&self, operand: Term<A>) -> Term<A> {
        operand.inv()
    }
}

impl<A: fmt::Display> fmt::Display for Term<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Term::One => write!(f, "e"),
            Term::Atom(a) => write!(f, "{a}"),
            Term::Inv(e) => write!(f, "({e})⁻¹"),
            Term::Mul(a, b) => write!(f, "({a} * {b})"),
        }
    }
}

/// Gramática declarativa da linguagem de expressões de grupo.
///
/// Em BNF:
/// ```text
/// Expr ::= "e" | ATOM | Expr "⁻¹" | Expr "*" Expr
/// ```
pub const GROUP_GRAMMAR: Grammar = Grammar {
    name: "GroupExpr",
    start: "Expr",
    rules: &[Rule {
        lhs: "Expr",
        alternatives: &[
            Alternative {
                name: "one",
                pattern: &[Symbol::Terminal("e")],
            },
            Alternative {
                name: "atom",
                pattern: &[Symbol::Terminal("ATOM")],
            },
            Alternative {
                name: "inv",
                pattern: &[Symbol::NonTerminal("Expr"), Symbol::Terminal("⁻¹")],
            },
            Alternative {
                name: "mul",
                pattern: &[
                    Symbol::NonTerminal("Expr"),
                    Symbol::Terminal("*"),
                    Symbol::NonTerminal("Expr"),
                ],
            },
        ],
    }],
};
