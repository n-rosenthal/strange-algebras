-- Definições básicas de grupos e linguagem de expressões.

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

/-- `a * a⁻¹ = 1`. Consequência de `inv_mul_cancel` + duplo inverso. -/
theorem mul_inv_cancel {G : Type} [Group G] (a : G) :
    Group.mul a (Group.inv a) = Group.one := by
  have h1 : Group.inv (Group.inv a) = a :=
    inv_eq_of_mul_eq_one (Group.inv_mul_cancel a)
  have h2 : Group.mul (Group.inv (Group.inv a)) (Group.inv a) = Group.one :=
    Group.inv_mul_cancel (Group.inv a)
  rwa [h1] at h2

/-- O grupo trivial sobre `Unit`. -/
instance : Group Unit where
  one := ()
  mul _ _ := ()
  inv _ := ()
  one_mul _ := rfl
  mul_one _ := rfl
  mul_assoc _ _ _ := rfl
  inv_mul_cancel _ := rfl

/-- Expressões de grupo — a gramática é o próprio tipo indutivo. -/
inductive Expr (G : Type) where
  | one : Expr G
  | atom : G → Expr G
  | inv : Expr G → Expr G
  | mul : Expr G → Expr G → Expr G

namespace Expr

/-- Avaliação de uma expressão em qualquer grupo `G`. -/
def eval {G : Type} [Group G] : Expr G → G
  | .one      => Group.one
  | .atom g   => g
  | .inv e    => Group.inv (eval e)
  | .mul a b  => Group.mul (eval a) (eval b)

@[simp] theorem eval_one {G : Type} [Group G] :
    eval (.one : Expr G) = Group.one := rfl

@[simp] theorem eval_atom {G : Type} [Group G] (g : G) :
    eval (.atom g) = g := rfl

@[simp] theorem eval_inv {G : Type} [Group G] (a : Expr G) :
    eval (.inv a) = Group.inv (eval a) := rfl

@[simp] theorem eval_mul {G : Type} [Group G] (a b : Expr G) :
    eval (.mul a b) = Group.mul (eval a) (eval b) := rfl

/-- A lei do inverso em nível de expressões: `eval (a * a⁻¹) = 1`. -/
theorem eval_inverse_law {G : Type} [Group G] (a : Expr G) :
    eval (.mul a (.inv a)) = Group.one := by
  rw [eval_mul, eval_inv]
  exact mul_inv_cancel (eval a)

end Expr

end strangeAlgebras.Groups
