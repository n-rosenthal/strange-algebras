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

/-- Duplo inverso: `(a⁻¹)⁻¹ = a`. -/
theorem inv_inv {G : Type} [Group G] (a : G) : Group.inv (Group.inv a) = a :=
  inv_eq_of_mul_eq_one (Group.inv_mul_cancel a)

/-- O grupo trivial sobre `Unit`. -/
instance : Group Unit where
  one := ()
  mul _ _ := ()
  inv _ := ()
  one_mul _ := rfl
  mul_one _ := rfl
  mul_assoc _ _ _ := rfl
  inv_mul_cancel _ := rfl

/-- Expressões de grupo. -/
inductive Expr (G : Type) where
  | one : Expr G
  | atom : G → Expr G
  | inv : Expr G → Expr G
  | mul : Expr G → Expr G → Expr G

namespace Expr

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

/-- `eval` respeita o duplo inverso. -/
@[simp] theorem eval_inv_inv {G : Type} [Group G] (a : Expr G) :
    eval (.inv (.inv a)) = eval a := by
  simp [inv_inv]

/-- `eval` respeita associatividade (a versão em `Expr` de `mul_assoc`). -/
theorem eval_mul_assoc {G : Type} [Group G] (a b c : Expr G) :
    eval (.mul (.mul a b) c) = eval (.mul a (.mul b c)) := by
  simp only [eval_mul]
  exact Group.mul_assoc _ _ _

/-- A lei do inverso em nível de expressões: `eval (a * a⁻¹) = 1`. -/
theorem eval_inverse_law {G : Type} [Group G] (a : Expr G) :
    eval (.mul a (.inv a)) = Group.one := by
  rw [eval_mul, eval_inv]
  exact mul_inv_cancel (eval a)

end Expr

-- Notação para Expr (local: só vale neste arquivo)
local infixl: 70 " * " => Expr.mul
local postfix: 80 "⁻¹" => Expr.inv

/-- Exemplo: `a * a⁻¹` avalia para a identidade em qualquer grupo. -/
example (a : Expr Unit) : Expr.eval (a * a⁻¹) = Group.one :=
  Expr.eval_inverse_law a

/-- Exemplo concreto: `atom () * (atom ())⁻¹ = 1` em `Expr Unit`. -/
example :
    Expr.eval ((Expr.atom () : Expr Unit) * (Expr.atom ())⁻¹) = Group.one :=
  Expr.eval_inverse_law (Expr.atom ())


/-- O grupo cíclico Z/NZ, realizado como `Fin N` com adição módulo `N`. -/
instance cyclicGroup (n : Nat) : Group (Fin (n + 1)) where
  one := ⟨0, Nat.succ_pos n⟩
  mul a b := ⟨(a.val + b.val) % (n + 1), Nat.mod_lt _ (Nat.succ_pos n)⟩
  inv a := ⟨(n + 1 - a.val) % (n + 1), Nat.mod_lt _ (Nat.succ_pos n)⟩
  one_mul a := by
    apply Fin.ext
    show (0 + a.val) % (n + 1) = a.val
    rw [Nat.zero_add, Nat.mod_eq_of_lt a.isLt]
  mul_one a := by
    apply Fin.ext
    show (a.val + 0) % (n + 1) = a.val
    rw [Nat.add_zero, Nat.mod_eq_of_lt a.isLt]
  mul_assoc a b c := by
    apply Fin.ext
    show ((a.val + b.val) % (n + 1) + c.val) % (n + 1) =
         (a.val + (b.val + c.val) % (n + 1)) % (n + 1)
    simp only [Nat.mod_add_mod, Nat.add_mod_mod, Nat.add_assoc]
  inv_mul_cancel a := by
    apply Fin.ext
    show ((n + 1 - a.val) % (n + 1) + a.val) % (n + 1) = 0
    rw [Nat.mod_add_mod, Nat.sub_add_cancel (Nat.le_of_lt a.isLt), Nat.mod_self]

/-- Em Z/5Z, 3 + 2 = 0. -/
example : Group.mul (⟨3, by decide⟩ : Fin 5) ⟨2, by decide⟩ = Group.one := rfl

/-- Em Z/5Z, o inverso de 3 é 2. -/
example : Group.inv (⟨3, by decide⟩ : Fin 5) = ⟨2, by decide⟩ := rfl

/-- A lei do inverso em Z/5Z, provada pelo kernel. -/
example : Group.mul (⟨3, by decide⟩ : Fin 5) (Group.inv ⟨3, by decide⟩) = Group.one :=
  mul_inv_cancel _

end strangeAlgebras.Groups
