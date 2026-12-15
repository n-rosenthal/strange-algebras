//! Grupos concretos.

use algebra_core::Group;

pub mod cyclic {
    use super::Group;

    /// Grupo cíclico Z/NZ (provisório: implementação estrutural).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct CyclicGroup<const N: u32>;

    impl<const N: u32> Group for CyclicGroup<N> {
        fn identity() -> Self {
            CyclicGroup
        }
        fn op(&self, _other: &Self) -> Self {
            CyclicGroup
        }
        fn inverse(&self) -> Self {
            CyclicGroup
        }
    }
}
