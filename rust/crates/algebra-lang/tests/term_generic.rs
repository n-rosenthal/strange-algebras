//! Prova de que `Term<A>` não depende de `Group`.
//!
//! Aqui `A = String` (que NÃO é grupo) e `StringInterp` é uma
//! interpretação ad hoc. Se este arquivo compila, a separação está
//! feita: a sintaxe não sabe de grupo, a semântica vem de fora.

use algebra_lang::{Interp, Term};

struct StringInterp;

impl Interp<String> for StringInterp {
    type Value = usize;
    fn one(&self) -> usize {
        0
    }
    fn atom(&self, s: &String) -> usize {
        s.len()
    }
    fn inv(&self, v: &usize) -> usize {
        *v
    }
    fn mul(&self, x: &usize, y: &usize) -> usize {
        x + y
    }
}

#[test]
fn term_one_works_without_group() {
    let t: Term<String> = Term::One;
    assert_eq!(t.eval_with(&StringInterp), 0);
}

#[test]
fn term_atom_works_without_group() {
    let t: Term<String> = Term::atom("hello".to_string());
    assert_eq!(t.eval_with(&StringInterp), 5);
}

#[test]
fn term_inv_works_without_group() {
    let t: Term<String> = Term::atom("abcd".to_string()).inv();
    assert_eq!(t.eval_with(&StringInterp), 4);
}

#[test]
fn term_mul_works_without_group() {
    let a: Term<String> = Term::atom("ab".to_string());
    let b: Term<String> = Term::atom("cde".to_string());
    let t = a * b;
    assert_eq!(t.eval_with(&StringInterp), 5);
}
