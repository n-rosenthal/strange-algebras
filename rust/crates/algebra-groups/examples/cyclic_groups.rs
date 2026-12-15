//! Exemplo: linguagem de expressões sobre o grupo cíclico Z/5Z.
use algebra_core::{BinaryOperation, Group, UnaryOperation};
use algebra_groups::cyclic::CyclicGroup;
use algebra_lang::{parse, GroupInterp, InvOp, MulOp, Term, GROUP_GRAMMAR};

fn main() {
    type Z5 = CyclicGroup<5>;
    type E = Term<Z5>;

    // Imprime a gramática declarativa.
    println!(
        "Gramática: {} (início: {})",
        GROUP_GRAMMAR.name, GROUP_GRAMMAR.start
    );
    for rule in GROUP_GRAMMAR.rules {
        println!("  {} ::=", rule.lhs);
        for alt in rule.alternatives {
            println!("    | {}  ({} símbolos)", alt.name, alt.pattern.len());
        }
    }
    println!();

    // Constrói via o operador `*` e o método `inv`.
    let a = E::atom(Z5::new(2));
    let b = E::atom(Z5::new(3));
    let e = a.clone() * b.clone().inv();
    println!("expressão : {e}");
    let interp = GroupInterp::<Z5>::new();
    println!("avaliação (eval_with) : {}", e.eval_with(&interp));
    println!("avaliação (eval)      : {}", e.eval());

    // Constrói via descritores de operação (traços).
    let e2 = MulOp.apply(a.clone(), InvOp.apply(b.clone()));
    assert_eq!(e2, e);

    // Faz o parse de uma string: a AST deve ser a mesma que construímos.
    let parsed: E = parse("2 * 3⁻¹", Z5::new).unwrap();
    assert_eq!(parsed, e);
    println!("parsed    : {parsed}  →  {}", parsed.eval());

    // Lei do inverso em ação: a * a⁻¹ = 1 para todo a.
    for n in 0..5 {
        let x = E::atom(Z5::new(n));
        let lhs = x.clone() * x.inv();
        assert_eq!(lhs.eval(), Z5::identity());
    }
    println!("lei do inverso verificada em Z/5Z");
}
