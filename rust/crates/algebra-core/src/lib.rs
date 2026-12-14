//! Núcleo algébrico: traits fundamentais.
pub trait Group {
    fn identity() -> Self;
    fn op(&self, other: &Self) -> Self;
    fn inverse(&self) -> Self;
}
