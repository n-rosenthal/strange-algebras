-- Definições básicas de grupos.

namespace strangeAlgebras.Groups

/-- Um grupo: tipo com operação binária associativa, identidade e inverso. -/
class Group (G : Type) where
  one : G
  mul : G → G → G
  inv : G → G
  one_mul : ∀ a : G, mul one a = a
  mul_one : ∀ a : G, mul a one = a
  mul_assoc : ∀ a b c : G, mul (mul a b) c = mul a (mul b c)
  inv_mul_cancel : ∀ a : G, mul (inv a) a = one

/-- Se `a * b = 1`, então `a⁻¹ = b`. -/
theorem inv_eq_of_mul_eq_one {G : Type} [Group G] {a b : G}
    (h : Group.mul a b = Group.one) : Group.inv a = b := by
  calc Group.inv a
      = Group.mul (Group.inv a) Group.one := by rw [Group.mul_one]
    _ = Group.mul (Group.inv a) (Group.mul a b) := by rw [← h]
    _ = Group.mul (Group.mul (Group.inv a) a) b := by rw [← Group.mul_assoc]
    _ = Group.mul Group.one b := by rw [Group.inv_mul_cancel]
    _ = b := by rw [Group.one_mul]

/-- O grupo trivial sobre `Unit`. -/
instance : Group Unit where
  one := ()
  mul _ _ := ()
  inv _ := ()
  one_mul _ := rfl
  mul_one _ := rfl
  mul_assoc _ _ _ := rfl
  inv_mul_cancel _ := rfl

end strangeAlgebras.Groups
