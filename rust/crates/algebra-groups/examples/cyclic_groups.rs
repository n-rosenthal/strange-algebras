//! Exemplo: grupo cíclico Z/5Z.
use algebra_core::Group;
use algebra_groups::cyclic::CyclicGroup;

fn main() {
    type Z5 = CyclicGroup<5>;

    let two = Z5::new(2);
    let three = Z5::new(3);

    println!("Z/5Z");
    println!("  2       = {}", two.value());
    println!("  3       = {}", three.value());
    println!("  2 + 3   = {}", two.op(&three).value());
    println!("  -3      = {}", three.inverse().value());
    println!("  e       = {}", Z5::identity().value());

    assert_eq!(two.op(&three).value(), 0);
    assert_eq!(three.inverse().value(), 2);
    assert_eq!(Z5::identity().value(), 0);
}
