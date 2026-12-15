//! Gramáticas declarativas em notação BNF.
//!
//! A gramática é *dado* (`const`), não código: pode ser inspecionada em
//! tempo de execução para gerar documentação, dirigir pretty-printers
//! ou validar parsers.

/// Um símbolo da gramática: terminal (token concreto) ou não-terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    Terminal(&'static str),
    NonTerminal(&'static str),
}

/// Uma alternativa (um lado direito) de uma produção.
#[derive(Clone, Copy, Debug)]
pub struct Alternative {
    pub name: &'static str,
    pub pattern: &'static [Symbol],
}

/// Uma produção: `lhs ::= alt₁ | alt₂ | …`.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub lhs: &'static str,
    pub alternatives: &'static [Alternative],
}

/// Uma gramática declarativa (conjunto de produções + símbolo inicial).
#[derive(Clone, Copy, Debug)]
pub struct Grammar {
    pub name: &'static str,
    pub start: &'static str,
    pub rules: &'static [Rule],
}

impl Grammar {
    /// Devolve a produção para `lhs`, se existir.
    #[must_use]
    pub fn rule_for(&self, lhs: &str) -> Option<&Rule> {
        self.rules.iter().find(|r| r.lhs == lhs)
    }

    /// Itera sobre todas as produções para `lhs`.
    ///
    /// Note o bound `+ 'a + 'b`: o iterador retornado captura tanto o
    /// lifetime de `self` (`'a`) quanto o de `lhs` (`'b`). Sem isso, o
    /// compilador não consegue provar que a closure `move |r| r.lhs == lhs`
    /// (que captura `lhs` por valor) não "escapa" do escopo.
    pub fn rules_for<'a, 'b: 'a>(&'a self, lhs: &'b str) -> impl Iterator<Item = &'a Rule> + 'a {
        self.rules.iter().filter(move |r| r.lhs == lhs)
    }

    /// Número total de produções.
    #[must_use]
    pub fn arity(&self) -> usize {
        self.rules.len()
    }
}
