//! Testes de integração: `algebra-lang` exercitada contra `CyclicGroup`.
//!
//! Cada teste valida uma propriedade do sistema (a linguagem) usando
//! uma implementação concreta (Z/5Z). É a "costura" entre sistema e
//! implementação — se algum dos dois quebrar, o teste falha.

use algebra_core::{BinaryOperation, Group, UnaryOperation};
use algebra_groups::cyclic::CyclicGroup;
use algebra_lang::{parse, InvOp, MulOp, ParseError, Term, GROUP_GRAMMAR};

type Z5 = CyclicGroup<5>;
type E = Term<Z5>;

// === Expr ===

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

// === Parser ===

#[test]
fn parse_one() {
    let e: E = parse("e", Z5::new).unwrap();
    assert_eq!(e, Term::One);
}

#[test]
fn parse_atom() {
    let e: E = parse("2", Z5::new).unwrap();
    assert_eq!(e, Term::Atom(Z5::new(2)));
}

#[test]
fn parse_inv() {
    let e: E = parse("2⁻¹", Z5::new).unwrap();
    assert_eq!(e, Term::Atom(Z5::new(2)).inv());
}

#[test]
fn parse_ascii_inv() {
    let e: E = parse("2^-1", Z5::new).unwrap();
    assert_eq!(e, Term::Atom(Z5::new(2)).inv());
}

#[test]
fn parse_mul() {
    let e: E = parse("2 * 3", Z5::new).unwrap();
    assert_eq!(e, Term::Atom(Z5::new(2)) * Term::Atom(Z5::new(3)));
}

#[test]
fn parse_mul_inv_precedence() {
    let e: E = parse("2 * 3⁻¹", Z5::new).unwrap();
    assert_eq!(e, Term::Atom(Z5::new(2)) * Term::Atom(Z5::new(3)).inv());
    assert_eq!(e.eval(), Z5::new(4));
}

#[test]
fn parse_parens_override_precedence() {
    let e: E = parse("(2 * 3)⁻¹", Z5::new).unwrap();
    // Em Z/5Z (notação aditiva): 2 + 3 = 0, e 0⁻¹ = 0.
    assert_eq!(e.eval(), Z5::new(0));
}

#[test]
fn parse_mul_left_associative() {
    let e: E = parse("2 * 3 * 4", Z5::new).unwrap();
    let expected = (Term::Atom(Z5::new(2)) * Term::Atom(Z5::new(3))) * Term::Atom(Z5::new(4));
    assert_eq!(e, expected);
}

#[test]
fn roundtrip_display() {
    for s in ["e", "2", "2⁻¹", "2 * 3", "2 * 3⁻¹", "(2 * 3)⁻¹"] {
        let e1: E = parse(s, Z5::new).unwrap();
        let rendered = format!("{e1}");
        let e2: E = parse(&rendered, Z5::new).unwrap();
        assert_eq!(
            e1, e2,
            "round-trip falhou para {s:?} (render: {rendered:?})"
        );
    }
}

#[test]
fn error_empty() {
    let r: Result<E, _> = parse("", Z5::new);
    assert_eq!(r.unwrap_err(), ParseError::Empty);
}

#[test]
fn error_unexpected_char() {
    let r: Result<E, _> = parse("2 @ 3", Z5::new);
    assert_eq!(r.unwrap_err(), ParseError::UnexpectedChar('@'));
}

#[test]
fn error_unmatched_paren() {
    let r: Result<E, _> = parse("(2 * 3", Z5::new);
    assert_eq!(r.unwrap_err(), ParseError::UnexpectedEof);
}

#[test]
fn parser_handles_every_grammar_alternative() {
    let rule = GROUP_GRAMMAR.rule_for("Expr").unwrap();
    let alt_names: Vec<_> = rule.alternatives.iter().map(|a| a.name).collect();
    let samples = [
        ("one", "e"),
        ("atom", "2"),
        ("inv", "2⁻¹"),
        ("mul", "2 * 3"),
    ];
    for (name, sample) in samples {
        assert!(
            alt_names.contains(&name),
            "grammar missing alternative {name}"
        );
        parse::<Z5, _>(sample, Z5::new)
            .unwrap_or_else(|e| panic!("failed to parse {sample:?} for {name}: {e}"));
    }
}

// === API explícita (eval_with) ===

#[test]
fn eval_via_explicit_group_interp() {
    use algebra_lang::GroupInterp;
    let interp = GroupInterp::<Z5>::new();
    assert_eq!(E::One.eval_with(&interp), Z5::identity());
    assert_eq!(E::atom(Z5::new(3)).eval_with(&interp), Z5::new(3));
    let e = E::atom(Z5::new(2)) * E::atom(Z5::new(3)).inv();
    assert_eq!(e.eval_with(&interp), Z5::new(4));
}
