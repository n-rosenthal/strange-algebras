//! Expressões sobre grupos: uma termo-álgebra livre sobre `G`.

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cyclic::CyclicGroup;
    use algebra_core::{Expression, Group};

    type Z5 = CyclicGroup<5>;
    type E = GroupExpr<Z5>;

    #[test]
    fn eval_one() {
        assert_eq!(E::One.eval(), Z5::identity());
    }
    #[test]
    fn eval_atom() {
        assert_eq!(E::atom(Z5::new(3)).eval(), Z5::new(3));
    }
    #[test]
    fn eval_inv() {
        let e = E::atom(Z5::new(2)).inv();
        assert_eq!(e.eval(), Z5::new(3));
    }
    #[test]
    fn eval_mul() {
        let e = E::atom(Z5::new(2)) * E::atom(Z5::new(3));
        assert_eq!(e.eval(), Z5::identity());
    }
    #[test]
    fn eval_mul_inv_cancels() {
        for n in 0..5 {
            let a = E::atom(Z5::new(n));
            let e = a.clone() * a.inv();
            assert_eq!(e.eval(), Z5::identity());
        }
    }
    #[test]
    fn display_formats_operations() {
        let e = E::atom(Z5::new(2)) * E::atom(Z5::new(3)).inv();
        assert_eq!(format!("{e}"), "(2 * (3)⁻¹)");
    }
    #[test]
    fn grammar_has_expected_alternatives() {
        let rule = GROUP_GRAMMAR.rule_for("Expr").expect("Expr rule");
        let names: Vec<_> = rule.alternatives.iter().map(|a| a.name).collect();
        assert_eq!(names, vec!["one", "atom", "inv", "mul"]);
    }
    #[test]
    fn grammar_starts_at_expr() {
        assert_eq!(GROUP_GRAMMAR.start, "Expr");
    }
    #[test]
    fn mul_op_and_inv_op_agree_with_operators() {
        let a = E::atom(Z5::new(2));
        let b = E::atom(Z5::new(3));
        assert_eq!(MulOp.apply(a.clone(), b.clone()), a.clone() * b);
        assert_eq!(InvOp.apply(a.clone()), a.inv());
    }
}
