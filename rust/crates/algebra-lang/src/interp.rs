//! Interpretações padrão de [`Term`](crate::Term) sobre estruturas concretas.

use std::marker::PhantomData;

use algebra_core::Group;

use crate::term::Interp;

/// Interpretação de `Term<G>` sobre um grupo `G`.
///
/// Como o átomo de `Term<G>` já é um elemento de `G`, a interpretação é
/// a mais direta possível: `one` é a identidade do grupo, `atom` é a
/// identidade (o átomo já é o elemento), `inv` e `mul` são as operações
/// do grupo.
pub struct GroupInterp<G>(PhantomData<G>);

impl<G> GroupInterp<G> {
    /// Constrói a interpretação (ZST).
    #[must_use]
    pub const fn new() -> Self {
        GroupInterp(PhantomData)
    }
}

impl<G> Default for GroupInterp<G> {
    fn default() -> Self {
        Self::new()
    }
}

impl<G: Group + Clone> Interp<G> for GroupInterp<G> {
    type Value = G;

    fn one(&self) -> G {
        G::identity()
    }

    fn atom(&self, a: &G) -> G {
        a.clone()
    }

    fn inv(&self, v: &G) -> G {
        v.inverse()
    }

    fn mul(&self, x: &G, y: &G) -> G {
        x.op(y)
    }
}
