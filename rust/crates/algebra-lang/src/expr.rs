//! Linguagem de expressões: termo-álgebra livre sobre `G`.
//!
//! TODO(próximo passo): renomear `GroupExpr` → `Term` e separar
//! `eval` num `Interp<A>` — a dependência de `Group` no nível do termo
//! ainda é o que resta da fronteira antiga.

use std::fmt;
use std::ops::Mul;

use algebra_core::grammar::{Alternative, Grammar, Rule, Symbol};
use algebra_core::{BinaryOperation, Expression, Group, UnaryOperation};

/// Uma expressão em um grupo `G`.
///
/// É a álgebra livre sobre `G` com as operações `1`, `⁻¹` e `*`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupExpr<G> {
    One,
    Atom(G),
    Inv(Box<GroupExpr<G>>),
    Mul(Box<GroupExpr<G>>, Box<GroupExpr<G>>),
}

impl<G: Group + Clone> GroupExpr<G> {
    #[must_use]
    pub fn one() -> Self {
        GroupExpr::One
    }
    #[must_use]
    pub fn atom(g: G) -> Self {
        GroupExpr::Atom(g)
    }
    #[must_use]
    pub fn inv(self) -> Self {
        GroupExpr::Inv(Box::new(self))
    }
}

/// `*` sobre expressões: combina duas sub-expressões em `Mul`.
impl<G: Group + Clone> Mul for GroupExpr<G> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        GroupExpr::Mul(Box::new(self), Box::new(rhs))
    }
}

impl<G: Group + Clone> Expression for GroupExpr<G> {
    type Value = G;

    fn eval(&self) -> G {
        match self {
            GroupExpr::One => G::identity(),
            GroupExpr::Atom(g) => g.clone(),
            GroupExpr::Inv(e) => e.eval().inverse(),
            GroupExpr::Mul(a, b) => a.eval().op(&b.eval()),
        }
    }
}

/// Descritor da operação binária `*` sobre [`GroupExpr<G>`].
#[derive(Clone, Copy, Debug, Default)]
pub struct MulOp;

impl<G: Group + Clone> BinaryOperation<GroupExpr<G>> for MulOp {
    fn apply(&self, lhs: GroupExpr<G>, rhs: GroupExpr<G>) -> GroupExpr<G> {
        lhs * rhs
    }
}

/// Descritor da operação unária `⁻¹` sobre [`GroupExpr<G>`].
#[derive(Clone, Copy, Debug, Default)]
pub struct InvOp;

impl<G: Group + Clone> UnaryOperation<GroupExpr<G>> for InvOp {
    fn apply(&self, operand: GroupExpr<G>) -> GroupExpr<G> {
        operand.inv()
    }
}

impl<G: fmt::Display> fmt::Display for GroupExpr<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GroupExpr::One => write!(f, "e"),
            GroupExpr::Atom(g) => write!(f, "{g}"),
            GroupExpr::Inv(e) => write!(f, "({e})⁻¹"),
            GroupExpr::Mul(a, b) => write!(f, "({a} * {b})"),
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
