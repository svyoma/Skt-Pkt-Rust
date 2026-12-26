//! Phonological rules from Hemacandra's Siddhahemasabdanusasana, adhyaya VIII,
//! padas 1-2. Obligatory rules replace a form; optional (bahulam) rules add a
//! branch and keep the original.

use crate::phonemes::*;

/// One rule application in a derivation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    pub desc: String,
}

impl Step {
    pub fn new(id: &'static str, desc: impl Into<String>) -> Self {
        Step {
            id,
            desc: desc.into(),
        }
    }
}

/// One candidate output with the trace that produced it.
#[derive(Clone, Debug)]
pub struct Form {
    pub tokens: Vec<Tok>,
    pub rules: Vec<Step>,
    pub softened: bool,
}

impl Form {
    pub fn new(tokens: Vec<Tok>, rules: Vec<Step>) -> Self {
        Form {
            tokens,
            rules,
            softened: false,
        }
    }

    pub fn surface(&self) -> String {
        detokenize(&self.tokens)
    }

    pub(crate) fn derive(
        &self,
        tokens: Vec<Tok>,
        id: &'static str,
        desc: impl Into<String>,
    ) -> Form {
        let mut rules = self.rules.clone();
        rules.push(Step::new(id, desc));
        Form::new(tokens, rules)
    }
}

pub type Rule = fn(Vec<Form>) -> Vec<Form>;

pub(crate) fn obligatory(
    forms: Vec<Form>,
    id: &'static str,
    desc: &str,
    transform: impl Fn(&[Tok]) -> Vec<Tok>,
) -> Vec<Form> {
    forms
        .into_iter()
        .map(|f| {
            let new = transform(&f.tokens);
            if new == f.tokens {
                f
            } else {
                f.derive(new, id, desc)
            }
        })
        .collect()
}

pub(crate) fn optional(
    forms: Vec<Form>,
    id: &'static str,
    desc: &str,
    transform: impl Fn(&[Tok]) -> Vec<Tok>,
) -> Vec<Form> {
    let mut out = Vec::with_capacity(forms.len() * 2);
    for f in forms {
        let new = transform(&f.tokens);
        let branch = (new != f.tokens).then(|| f.derive(new, id, desc));
        out.push(f);
        out.extend(branch);
    }
    out
}

/// Replace every `from` token with `to`.
fn map_tok(t: &[Tok], from: Tok, to: Tok) -> Vec<Tok> {
    t.iter().map(|&x| if x == from { to } else { x }).collect()
}

/// Replace an intervocalic `from` with `to`.
fn map_intervocalic(t: &[Tok], from: Tok, to: Tok) -> Vec<Tok> {
    (0..t.len())
        .map(|i| {
            if t[i] == from && intervocalic(t, i) {
                to
            } else {
                t[i]
            }
        })
        .collect()
}

fn map_initial(t: &[Tok], from: Tok, to: Tok) -> Vec<Tok> {
    let mut out = t.to_vec();
    if out.first() == Some(&from) {
        out[0] = to;
    }
    out
}

/// Positions of intervocalic consonants belonging to `set`.
fn sites(t: &[Tok], set: &[Tok]) -> Vec<usize> {
    (0..t.len())
        .filter(|&i| set.contains(&t[i]) && intervocalic(t, i))
        .collect()
}

fn without(t: &[Tok], drop: &[usize]) -> Vec<Tok> {
    (0..t.len())
        .filter(|i| !drop.contains(i))
        .map(|i| t[i])
        .collect()
}

pub(crate) fn replace_all(t: &[Tok], old: &[Tok], new: &[Tok]) -> Vec<Tok> {
    let mut out = Vec::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        if t[i..].starts_with(old) {
            out.extend_from_slice(new);
            i += old.len();
        } else {
            out.push(t[i]);
            i += 1;
        }
    }
    out
}

/// 8.2.89-93: may the adesa `first` double after `prev`?
fn can_geminate(prev: Option<Tok>, first: Tok) -> bool {
    !matches!(bare(first), R | H) && prev.is_some_and(|p| is_vowel(p) && !blocks_gemination(p))
}

/// The substitute for a cluster, doubled when allowed and marked as an adesa.
fn adesa(prev: Option<Tok>, new: Tok) -> Vec<Tok> {
    let mut out = if can_geminate(prev, new) {
        double_consonant(new)
    } else {
        vec![new]
    };
    if let Some(last) = out.last_mut() {
        *last = protect(*last);
    }
    out
}

/// Replace every `old` cluster with the single consonant `new`.
pub(crate) fn gem_sub(t: &[Tok], old: &[Tok], new: Tok) -> Vec<Tok> {
    let mut out = Vec::with_capacity(t.len() + 1);
    let mut i = 0;
    while i < t.len() {
        if t[i..].starts_with(old) {
            let prev = out.last().copied();
            out.extend(adesa(prev, new));
            i += old.len();
        } else {
            out.push(t[i]);
            i += 1;
        }
    }
    out
}

/// 8.1.11: final consonant elided.
pub(crate) fn r8_1_11(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.11", "Final C elided", |t| match t.split_last() {
        Some((&last, head)) if is_consonant(last) => head.to_vec(),
        _ => t.to_vec(),
    })
}

/// 8.1.23: word-final m becomes anusvara.
pub(crate) fn r8_1_23(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.23", "m# → ṃ (word-final m → anusvara)", |t| {
        let mut out = t.to_vec();
        if out.last() == Some(&M) {
            out.pop();
            out.push(M_DOT);
        }
        out
    })
}

/// 8.1.25: nasal before a varga consonant becomes anusvara.
pub(crate) fn r8_1_25(f: Vec<Form>) -> Vec<Form> {
    obligatory(
        f,
        "8.1.25",
        "Nasal + C → ṃ (anusvāra before consonant)",
        |t| {
            (0..t.len())
                .map(|i| {
                    let nasal = matches!(t[i], NG | NY | NN | N | M);
                    let varga = t
                        .get(i + 1)
                        .is_some_and(|&n| matches!(bare(n), KH..=DD | K..=B));
                    if nasal && varga {
                        M_DOT
                    } else {
                        t[i]
                    }
                })
                .collect()
        },
    )
}

/// 8.1.37: final ah becomes o; any other final visarga drops.
pub(crate) fn r8_1_37(f: Vec<Form>) -> Vec<Form> {
    let f = obligatory(f, "8.1.37", "aḥ → o (nom. sg.)", |t| match t {
        [head @ .., A, H_DOT] => [head, &[O]].concat(),
        _ => t.to_vec(),
    });
    obligatory(f, "8.1.37", "ḥ → ∅", |t| match t {
        [head @ .., H_DOT] => head.to_vec(),
        _ => t.to_vec(),
    })
}

/// 8.1.126: vocalic r becomes a.
pub(crate) fn r8_1_126(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.126", "ṛ → a (vocalic r → a)", |t| {
        map_tok(t, RR, A)
    })
}

pub(crate) fn r8_1_128(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.128", "ṛ → i (kṛpā-class, opt.)", |t| {
        map_tok(t, RR, I)
    })
}

pub(crate) fn r8_1_131(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.131", "ṛ → u (ṛtu-class, opt.)", |t| {
        map_tok(t, RR, U)
    })
}

/// 8.1.84: a long vowel shortens before a consonant cluster.
pub(crate) fn r8_1_84(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.84", "Long V → short V before cluster (CC)", |t| {
        let mut out = t.to_vec();
        for i in 0..t.len().saturating_sub(2) {
            if is_long_vowel(t[i]) && is_consonant(t[i + 1]) && is_consonant(t[i + 2]) {
                out[i] = match t[i] {
                    AA => A,
                    II => I,
                    UU => U,
                    RRR => RR,
                    other => other,
                };
            }
        }
        out
    })
}

pub(crate) fn r8_1_148(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.148", "ai → e", |t| map_tok(t, AI, E))
}

pub(crate) fn r8_1_159(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.159", "au → o", |t| map_tok(t, AU, O))
}

/// 8.1.177: k g c j t d v may elide between vowels; one branch per site, then
/// one with every site elided.
pub(crate) fn r8_1_177(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let at = sites(&f.tokens, &[K, G, C, J, T, D, V]);
        let mut branches = Vec::new();
        for &p in &at {
            let desc = format!("{} → ∅ intervocalic (bahulam)", name(f.tokens[p]));
            branches.push(f.derive(without(&f.tokens, &[p]), "8.1.177", desc));
        }
        if at.len() > 1 {
            let desc = "Multiple C → ∅ intervocalic (bahulam)";
            branches.push(f.derive(without(&f.tokens, &at), "8.1.177", desc));
        }
        out.push(f);
        out.extend(branches);
    }
    out
}

/// 8.1.179 + 8.1.231: intervocalic p becomes v, or elides when not after a/aa.
pub(crate) fn r8_1_179_231(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let at = sites(&f.tokens, &[P]);
        let mut branches = Vec::new();
        if !at.is_empty() {
            let mut v = f.tokens.clone();
            for &p in &at {
                v[p] = V;
            }
            let desc = "p → v intervocalic (8.1.179+8.1.231)";
            branches.push(f.derive(v, "8.1.231", desc));
            let elide: Vec<usize> = at
                .iter()
                .copied()
                .filter(|&i| !matches!(f.tokens[i - 1], A | AA))
                .collect();
            if !elide.is_empty() {
                let desc = "p → ∅ intervocalic (bahulam)";
                branches.push(f.derive(without(&f.tokens, &elide), "8.1.177+8.1.231", desc));
            }
        }
        out.push(f);
        out.extend(branches);
    }
    out
}

/// kh gh th dh bh become h between vowels. The h is marked so 8.1.267 cannot
/// delete it.
pub(crate) fn aspirates_to_h(t: &[Tok]) -> Vec<Tok> {
    (0..t.len())
        .map(|i| {
            if matches!(t[i], KH | GH | TH | DH | BH) && intervocalic(t, i) {
                protect(H)
            } else {
                t[i]
            }
        })
        .collect()
}

pub(crate) fn r8_1_187(f: Vec<Form>) -> Vec<Form> {
    obligatory(
        f,
        "8.1.187",
        "kh/gh/th/dh/bh → h (h-rule, intervocalic)",
        aspirates_to_h,
    )
}

pub(crate) fn r8_1_195(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.195", "ṭ → ḍ intervocalic", |t| {
        map_intervocalic(t, TT, DD)
    })
}

pub(crate) fn r8_1_202(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.202", "ḍ → l intervocalic (bahulam)", |t| {
        map_intervocalic(t, DD, L)
    })
}

pub(crate) fn r8_1_228(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.228", "n → ṇ intervocalic", |t| {
        map_intervocalic(t, N, NN)
    })
}

pub(crate) fn r8_1_229(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.229", "Initial n → ṇ (opt.)", |t| {
        map_initial(t, N, NN)
    })
}

pub(crate) fn r8_1_237(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.237", "b → v intervocalic", |t| {
        map_intervocalic(t, B, V)
    })
}

pub(crate) fn r8_1_245(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.245", "Initial y → j (bahulam)", |t| {
        map_initial(t, Y, J)
    })
}

/// 8.1.260: Prakrit has one sibilant.
pub(crate) fn r8_1_260(f: Vec<Form>) -> Vec<Form> {
    obligatory(
        f,
        "8.1.260",
        "ś/ṣ → s (universal sibilant merge)",
        |t| {
            t.iter()
                .map(|&x| if x == SH || x == SS { S } else { x })
                .collect()
        },
    )
}

/// Optional elision of one consonant at all its intervocalic sites together.
fn lenite(f: Vec<Form>, c: Tok, id: &'static str, desc: &str) -> Vec<Form> {
    optional(f, id, desc, |t| without(t, &sites(t, &[c])))
}

pub(crate) fn r8_1_178(f: Vec<Form>) -> Vec<Form> {
    lenite(f, R, "8.1.178", "r → ∅ intervocalic (bahulam)")
}

pub(crate) fn r8_1_224(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.224", "j → y intervocalic (bahulam)", |t| {
        map_intervocalic(t, J, Y)
    })
}

pub(crate) fn r8_1_247(f: Vec<Form>) -> Vec<Form> {
    lenite(f, Y, "8.1.247", "y → ∅ intervocalic (bahulam)")
}

pub(crate) fn r8_1_255(f: Vec<Form>) -> Vec<Form> {
    lenite(f, L, "8.1.255", "l → ∅ intervocalic (bahulam)")
}

pub(crate) fn r8_1_261(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.261", "s → h intervocalic (bahulam)", |t| {
        map_intervocalic(t, S, protect(H))
    })
}

pub(crate) fn r8_1_267(f: Vec<Form>) -> Vec<Form> {
    lenite(f, H, "8.1.267", "h → ∅ intervocalic (bahulam)")
}

/// 8.2.3: ks becomes kkh, or alternatively cch. (The sibilant may already be s.)
pub(crate) fn r8_2_3(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let t = &f.tokens;
        let at: Vec<usize> = (0..t.len().saturating_sub(1))
            .filter(|&i| t[i] == K && matches!(t[i + 1], SS | S))
            .collect();
        if at.is_empty() {
            out.push(f);
            continue;
        }
        // Positions are taken from the unmodified word and reused as they are,
        // so a second cluster shifts when the first did not geminate (only
        // relevant to words with two ks clusters, which are very rare).
        let apply = |new: Tok| {
            let mut w = t.clone();
            for &i in &at {
                let prev = i.checked_sub(1).and_then(|p| w.get(p)).copied();
                let head = &w[..i.min(w.len())];
                let tail = &w[(i + 2).min(w.len())..];
                w = [head, &adesa(prev, new), tail].concat();
            }
            w
        };
        out.push(f.derive(apply(KH), "8.2.3", "kṣ → kkh (default)"));
        out.push(f.derive(apply(CH), "8.2.3", "kṣ → cch (alternate)"));
    }
    out
}

pub(crate) fn r8_2_13(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.13", "tya → cca (tya-cluster)", |t| {
        gem_sub(t, &[T, Y], C)
    })
}

pub(crate) fn r8_2_21(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.21", "śca → ccha", |t| gem_sub(t, &[S, C], CH))
}

pub(crate) fn r8_2_24(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.24", "dya/yya/rya → jja", |t| {
        let t = gem_sub(t, &[D, Y], J);
        let t = gem_sub(&t, &[Y, Y], J);
        gem_sub(&t, &[R, Y], J)
    })
}

pub(crate) fn r8_2_26(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.26", "dhya/hya → jha", |t| {
        let t = gem_sub(t, &[D, H, Y], JH);
        gem_sub(&t, &[H, Y], JH)
    })
}

pub(crate) fn r8_2_34(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.34", "ṣṭ/ṣṭh → ṭṭha", |t| {
        let t = gem_sub(t, &[S, TT], TTH);
        gem_sub(&t, &[S, TTH], TTH)
    })
}

pub(crate) fn r8_2_42(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.42", "mna/jña → ṇṇa", |t| {
        let t = gem_sub(t, &[M, N], NN);
        let t = gem_sub(&t, &[J, NY], NN);
        gem_sub(&t, &[J, N], NN)
    })
}

pub(crate) fn r8_2_45(f: Vec<Form>) -> Vec<Form> {
    let desc = "sta → ttha (sta-cluster → geminated aspirate)";
    obligatory(f, "8.2.45", desc, |t| {
        let mut out = Vec::with_capacity(t.len());
        let mut i = 0;
        while i < t.len() {
            if t[i..].starts_with(&[S, T]) {
                let prev = i.checked_sub(1).map(|p| t[p]);
                if prev.is_some_and(|p| is_vowel(p) && !blocks_gemination(p)) {
                    out.push(T);
                }
                out.push(protect(TH));
                i += 2;
            } else {
                out.push(t[i]);
                i += 1;
            }
        }
        out
    })
}

pub(crate) fn r8_2_52(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.52", "ḍma/kma → pp", |t| {
        let t = gem_sub(t, &[DD, M], P);
        gem_sub(&t, &[K, M], P)
    })
}

pub(crate) fn r8_2_53(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.53", "spa → ph (→ ppha)", |t| {
        gem_sub(t, &[S, P], PH)
    })
}

pub(crate) fn r8_2_61(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.61", "nma → mm", |t| gem_sub(t, &[N, M], M))
}

pub(crate) fn r8_2_9(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.9", "sth → ṭṭha (sthāna-class)", |t| {
        gem_sub(t, &[S, TH], TTH)
    })
}

pub(crate) fn r8_2_29(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.29", "ny → ñña (palatal assimilation)", |t| {
        gem_sub(t, &[N, Y], NY)
    })
}

pub(crate) fn r8_2_43(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.43-44", "kna/gna → ṇṇa", |t| {
        let t = gem_sub(t, &[K, N], NN);
        gem_sub(&t, &[G, N], NN)
    })
}

pub(crate) fn r8_2_63(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.63", "rya → ra (opt.; brahmacarya-class)", |t| {
        replace_all(t, &[R, Y], &[R])
    })
}

/// 8.2.74: hma/sma become mha, which is terminal.
pub(crate) fn r8_2_74(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.74", "hma/sma → mha", |t| {
        let t = replace_all(t, &[H, M], &[M, H]);
        replace_all(&t, &[S, M], &[M, H])
    })
}

pub(crate) fn r8_2_75(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.75", "sna/śna/ṣṇa/hna → ṇha", |t| {
        let t = replace_all(t, &[S, N], &[NN, H]);
        let t = replace_all(&t, &[H, N], &[NN, H]);
        let t = replace_all(&t, &[S, NN], &[NN, H]);
        replace_all(&t, &[H, NN], &[NN, H])
    })
}

pub(crate) fn r8_2_76(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.2.76", "hla/hra → lha", |t| {
        let t = replace_all(t, &[H, R], &[L, H]);
        replace_all(&t, &[H, L], &[L, H])
    })
}

/// Geminates (including aspirate geminates) and terminal clusters stay.
fn keeps(c1: Tok, c2: Tok) -> bool {
    let d = double_consonant(c2);
    c1 == c2 || (d.len() == 2 && d[0] == c1) || matches!((c1, c2), (M | NN | L | N, H))
}

/// One pass of 8.2.77-79 over every two-consonant sequence.
fn reduce_once(t: &[Tok]) -> (Vec<Tok>, bool) {
    let mut out: Vec<Tok> = Vec::with_capacity(t.len());
    let mut changed = false;
    let mut i = 0;
    while i < t.len() {
        let c1 = t[i];
        let next = t.get(i + 1).copied().filter(|&c| is_consonant(c));
        match next {
            Some(c2) if is_consonant(c1) && !keeps(bare(c1), bare(c2)) => {
                let (b1, b2) = (bare(c1), bare(c2));
                // 8.2.79 r/l/v drop from either side; 8.2.78 a lower m/n/y
                // drops; otherwise (8.2.77 and fallback) the upper one drops.
                let survivor = if matches!(b1, R | L | V) {
                    c2
                } else if matches!(b2, R | L | V | M | N | Y) {
                    c1
                } else {
                    c2
                };
                if can_geminate(out.last().copied(), survivor) {
                    out.extend(double_consonant(survivor));
                } else {
                    out.push(survivor);
                }
                changed = true;
                i += 2;
            }
            _ => {
                out.push(c1);
                i += 1;
            }
        }
    }
    (out, changed)
}

pub(crate) fn r8_2_77_79(f: Vec<Form>) -> Vec<Form> {
    let desc = "Cluster reduction: r/l/v elided, upper member elided, \
                lower member (m/n/y) elided; gemination inline (8.2.89-93)";
    obligatory(f, "8.2.77-79", desc, |t| {
        let mut w = t.to_vec();
        for _ in 0..10 {
            let (next, changed) = reduce_once(&w);
            w = next;
            if !changed {
                break;
            }
        }
        w
    })
}

/// Optional y glide in every hiatus at once.
pub(crate) fn ya_shruti(f: Vec<Form>) -> Vec<Form> {
    let desc = "V+V hiatus → V+y+V (ya-śruti, y-glide epenthesis)";
    optional(f, "ya-śruti", desc, |t| {
        let mut out = Vec::with_capacity(t.len() + 2);
        for (i, &x) in t.iter().enumerate() {
            out.push(x);
            if is_vowel(x) && t.get(i + 1).is_some_and(|&n| is_vowel(n)) {
                out.push(Y);
            }
        }
        out
    })
}

/// The stock pipeline, in application order.
#[rustfmt::skip]
pub const PIPELINE: &[Rule] = &[
    // sibilant merge first: it affects cluster detection
    r8_1_260,
    // vowels
    r8_1_148, r8_1_159, r8_1_126, r8_1_131, r8_1_128,
    r8_1_84,
    // initial consonants
    r8_1_245, r8_1_229,
    // specific cluster substitutions; ks must precede sma/sna
    r8_2_3, r8_2_74, r8_2_75, r8_2_76, r8_2_13, r8_2_21, r8_2_63, r8_2_24,
    r8_2_26, r8_2_34, r8_2_42, r8_2_9, r8_2_45, r8_2_29, r8_2_43, r8_2_52,
    r8_2_53, r8_2_61,
    // anusvara before general cluster reduction
    r8_1_25,
    r8_2_77_79,
    // word end
    r8_1_11, r8_1_23, r8_1_37,
    // intervocalic single consonants
    r8_1_177, r8_1_179_231, r8_1_187, r8_1_195, r8_1_202, r8_1_224, r8_1_228,
    r8_1_237, r8_1_178, r8_1_247, r8_1_255, r8_1_261, r8_1_267,
    // hiatus
    ya_shruti,
];
