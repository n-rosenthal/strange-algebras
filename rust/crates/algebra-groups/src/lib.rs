//! Grupos concretos.

pub mod cyclic {
    use algebra_core::Group;

    /// Grupo cíclico Z/NZ, com elementos representados em `0..N`.
    ///
    /// O parâmetro const `N` deve ser maior que zero. [`CyclicGroup::new`]
    /// garante isso em tempo de execução; para uma versão sem panic, use
    /// [`CyclicGroup::try_new`].
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct CyclicGroup<const N: u32> {
        value: u32,
    }

    impl<const N: u32> CyclicGroup<N> {
        /// Cria um elemento a partir de um inteiro, reduzindo módulo `N`.
        ///
        /// # Panics
        ///
        /// Entra em pânico se `N == 0` (não existe grupo de ordem 0).
        #[must_use]
        pub fn new(value: u32) -> Self {
            assert!(N > 0, "CyclicGroup<0> is not a valid group");
            Self { value: value % N }
        }

        /// Versão sem panic de [`CyclicGroup::new`]: retorna `None` se `N == 0`.
        #[must_use]
        pub fn try_new(value: u32) -> Option<Self> {
            if N == 0 {
                None
            } else {
                Some(Self { value: value % N })
            }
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

#[cfg(test)]
mod tests {
    use super::cyclic::CyclicGroup;
    use algebra_core::Group;

    type Z5 = CyclicGroup<5>;

    #[test]
    fn identity_left_neutral() {
        let a = Z5::new(3);
        assert_eq!(Z5::identity().op(&a), a);
    }

    #[test]
    fn identity_right_neutral() {
        let a = Z5::new(3);
        assert_eq!(a.op(&Z5::identity()), a);
    }

    #[test]
    fn inverse_left() {
        let a = Z5::new(3);
        assert_eq!(a.inverse().op(&a), Z5::identity());
    }

    #[test]
    fn inverse_right() {
        let a = Z5::new(3);
        assert_eq!(a.op(&a.inverse()), Z5::identity());
    }

    #[test]
    fn associativity() {
        let a = Z5::new(1);
        let b = Z5::new(2);
        let c = Z5::new(4);
        assert_eq!(a.op(&b).op(&c), a.op(&b.op(&c)));
    }

    #[test]
    fn new_reduces_modulo() {
        assert_eq!(Z5::new(0).value(), 0);
        assert_eq!(Z5::new(5).value(), 0);
        assert_eq!(Z5::new(7).value(), 2);
        assert_eq!(Z5::new(100).value(), 0);
    }

    #[test]
    fn inverse_of_zero_is_zero() {
        assert_eq!(Z5::identity().inverse().value(), 0);
    }

    #[test]
    fn inverse_of_two_is_three() {
        assert_eq!(Z5::new(2).inverse().value(), 3);
    }

    #[test]
    fn try_new_rejects_zero_order() {
        assert!(CyclicGroup::<0>::try_new(0).is_none());
        assert!(CyclicGroup::<0>::try_new(42).is_none());
    }

    #[test]
    fn try_new_accepts_positive_order() {
        assert_eq!(CyclicGroup::<5>::try_new(7).map(|c| c.value()), Some(2));
    }

    #[test]
    #[should_panic(expected = "CyclicGroup<0>")]
    fn new_panics_on_zero_order() {
        let _ = CyclicGroup::<0>::new(0);
    }
}
