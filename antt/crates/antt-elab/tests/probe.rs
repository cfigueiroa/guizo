use antt_elab::session::{CheckOptions, Checked, MemoryModules, check_with};

const X: &str = "pub data ℕ : Type 0 where\n  zero : ℕ\n  suc : ℕ → ℕ\n";

/// The type has a constructor `◌⊕◌`.
const T: &str =
    "from lib.X use ℕ\n\npub data Q : Type 0 where\n  infixl 6 ◌⊕◌\n  ◌⊕◌ : ℕ → ℕ → Q\n";

/// The module has a function of that name, which takes its arguments the other way round, and an operator that the type does not have.
const Q: &str = "\
from lib.X use ℕ
from lib.T use Q

infixl 6 ◌⊕◌
abbrev pub ◌⊕◌ : ℕ → ℕ → Q
a ⊕ b = Q.◌⊕◌ b a

infixl 6 ◌⊗◌
abbrev pub ◌⊗◌ : ℕ → ℕ → Q
a ⊗ b = Q.◌⊕◌ b a
";

const LIST: &str = "pub data List (A : Type 0) : Type 0 where\n  infixr 5 ◌∷◌\n  [] : List A\n  ◌∷◌ : A → List A → List A\n";

const S: &str =
    "from lib.X use ℕ\n\npub record R : Type 0 where\n  infixl 6 ◌⊕◌\n  pub ◌⊕◌ : ℕ → ℕ\n";
const R: &str =
    "from lib.X use ℕ\nfrom lib.S use R\n\ninfixl 6 ◌⊕◌\npub ◌⊕◌ : R → ℕ → ℕ\nr ⊕ n = n\n";
const BOTH: &str = "pub use lib.Q\npub from lib.T use Q\n";
const FILES: [(&str, &str); 8] = [
    (
        "lib",
        "pub mod X\npub mod T\npub mod Q\npub mod List\npub mod Both\npub mod S\npub mod R\npub mod Use\n",
    ),
    ("lib.X", X),
    ("lib.T", T),
    ("lib.Q", Q),
    ("lib.List", LIST),
    ("lib.Both", BOTH),
    ("lib.S", S),
    ("lib.R", R),
];

fn run(text: &str, name: &'static str) -> Checked {
    let map = FILES
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    let mut modules = MemoryModules(map);
    let text = text.to_string();
    antt_terms::with_large_stack(move |stack| {
        check_with(&text, name, &mut modules, CheckOptions::on(stack))
    })
}

fn cut(it: &str) -> String {
    it.chars().take(420).collect()
}

#[test]
fn probe() {
    for (what, text) in SHAPES {
        let c = match *text {
            "@Both" => run(BOTH, "lib.Both"),
            _ => run(text, "lib.Use"),
        };
        println!("PROBE {what}");
        if let Some(e) = &c.stopped {
            println!("PROBE    stopped: {}", cut(&e.message.to_string()));
        }
        for d in &c.decls {
            let said = d
                .errors
                .first()
                .map(|e| cut(&e.message.to_string()))
                .unwrap_or_default();
            println!("PROBE    {}: {:?} {}", d.name, d.status, said);
        }
        for m in &c.modules {
            if let Some(e) = &m.stopped {
                println!(
                    "PROBE    module {} stopped: {}",
                    m.name,
                    cut(&e.message.to_string())
                );
            }
            for d in m.decls.iter().filter(|d| !d.errors.is_empty()) {
                println!(
                    "PROBE    module {} {}: {:?} {}",
                    m.name,
                    d.name,
                    d.status,
                    cut(&d.errors[0].message.to_string())
                );
            }
        }
        println!("PROBE    not accepted: {}", c.not_accepted.len());
    }
}

const SHAPES: &[(&str, &str)] = &[
    (
        "A direct",
        "use lib.Q\nfrom lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nbad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\nbad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "B other order",
        "from lib.T use Q\nuse lib.Q\nfrom lib.X use ℕ, zero, suc\n\nbad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\nbad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "C type in the block",
        "use lib.Q\nfrom lib.X use ℕ, zero, suc\n\nmod Block where\n  from lib.T use Q\n\n  bad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\n  bad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "D module in the block",
        "from lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nmod Block where\n  use lib.Q\n\n  bad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\n  bad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "E both in the block",
        "from lib.X use ℕ, zero, suc\n\nmod Block where\n  use lib.Q\n  from lib.T use Q\n\n  bad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\n  bad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "F passed on, Both.Q",
        "use lib.Both\nfrom lib.X use ℕ, zero, suc\n\nbad : Path Both.Q (zero Both.Q.⊕ suc zero) (Both.Q.◌⊕◌ (suc zero) zero)\nbad = λ i. Both.Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "F2 lib.Both.Q",
        "use lib.Both\nfrom lib.X use ℕ, zero, suc\n\nbad : Path lib.Both.Q (zero lib.Both.Q.⊕ suc zero) (lib.Both.Q.◌⊕◌ (suc zero) zero)\nbad = λ i. lib.Both.Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "F3 package.lib.Both.Q",
        "use lib.Both\nfrom lib.X use ℕ, zero, suc\n\nbad : Path package.lib.Both.Q (zero package.lib.Both.Q.⊕ suc zero) (package.lib.Both.Q.◌⊕◌ (suc zero) zero)\nbad = λ i. package.lib.Both.Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "G from Both use Q",
        "from lib.Both use Q\nfrom lib.X use ℕ, zero, suc\n\nbad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\nbad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "H glob",
        "from lib.Both use *\nfrom lib.X use ℕ, zero, suc\n\nbad : Path Q (zero Q.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\nbad = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "I renamed",
        "use lib.Q as N\nfrom lib.T use Q as N\nfrom lib.X use ℕ, zero, suc\n\nbad : Path N (zero N.⊕ suc zero) (N.◌⊕◌ (suc zero) zero)\nbad = λ i. N.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "J pattern",
        "use lib.Q\nfrom lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nfirst : Q → ℕ\nfirst (a Q.⊕ b) = a\n",
    ),
    (
        "K other operator",
        "use lib.Q\nfrom lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nok : Path Q (zero Q.⊗ suc zero) (Q.◌⊕◌ (suc zero) zero)\nok = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "L the type's own module",
        "use lib.List\nfrom lib.List use List\nfrom lib.X use ℕ, zero, suc\n\none : List ℕ\none = zero List.∷ List.[]\n\nhead : List ℕ → ℕ\nhead List.[] = zero\nhead (x List.∷ xs) = x\n",
    ),
    (
        "M module of another name",
        "use lib.Q as M\nfrom lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nok : Path Q (zero M.⊕ suc zero) (Q.◌⊕◌ (suc zero) zero)\nok = λ i. Q.◌⊕◌ (suc zero) zero\n",
    ),
    (
        "N only the type",
        "from lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nok : Q\nok = zero Q.⊕ suc zero\n",
    ),
    (
        "O only the type, prefix",
        "from lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nok : Q\nok = Q.◌⊕◌ zero (suc zero)\n",
    ),
    ("P Both at home", "@Both"),
    (
        "Q used bare",
        "use lib.Q\nfrom lib.T use Q\nfrom lib.T.Q use ◌⊕◌\nfrom lib.X use ℕ, zero, suc\n\nok : Q\nok = zero ⊕ suc zero\n",
    ),
    (
        "R record",
        "use lib.R\nfrom lib.S use R\nfrom lib.X use ℕ, zero, suc\n\nbad : (r : R) → Path ℕ (r R.⊕ zero) (R.◌⊕◌ r zero)\nbad r = λ i. R.◌⊕◌ r zero\n",
    ),
    (
        "S one from the other",
        "use lib.Q\nfrom lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nleft : Q → ℕ\nleft (Q.◌⊕◌ a b) = a\n\nclash : Path Q (Q.◌⊕◌ zero (suc zero)) (Q.◌⊕◌ (suc zero) zero)\nclash = λ i. zero Q.⊕ suc zero\n\nbad : Path ℕ zero (suc zero)\nbad = λ i. left (clash i)\n",
    ),
    (
        "T section",
        "use lib.Q\nfrom lib.T use Q\nfrom lib.X use ℕ, zero, suc\n\nbad : ℕ → Q\nbad = (zero Q.⊕)\n",
    ),
];
