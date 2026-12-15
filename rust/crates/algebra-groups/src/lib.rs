//! Grupos concretos.

pub mod cyclic {
    use algebra_core::Group;

    /// Grupo cíclico Z/NZ, com elementos representados em `0..N`.
    ///
    /// O parâmetro const `N` deve ser maior que zero; caso contrário,
    /// as operações módulo `N` entram em pânico em tempo de execução.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct CyclicGroup<const N: u32> {
        value: u32,
    }

    impl<const N: u32> CyclicGroup<N> {
        /// Cria um elemento a partir de um inteiro, reduzindo módulo `N`.
        #[must_use]
        pub fn new(value: u32) -> Self {
            Self { value: value % N }
        }

        /// Devolve o representante em `0..N`.
        #[must_use]
        pub const fn value(&self) -> u32 {
            self.value
        }
    }

    impl<const N: u32> Group for CyclicGroup<N> {
        fn identity() -> Self {
            Self { value: 0 }
        }

        fn op(&self, other: &Self) -> Self {
            Self {
                value: (self.value + other.value) % N,
            }
        }

        fn inverse(&self) -> Self {
            Self {
                value: (N - self.value) % N,
            }
        }
    }
}
