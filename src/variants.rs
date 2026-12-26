//! Optional extra rules ("dialect variants"). They relax some obligatory rules
//! into options and add branches the stock pipeline lacks, so every word gets
//! more candidates. Meant to be used with a lexicon that can sort them.

use crate::phonemes::*;
use crate::rules::*;

/// Intermediate results are capped here (the stock pipeline uses 64).
pub const CAP: usize = 320;

/// 8.1.187 as an option.
fn aspirates_optional(f: Vec<Form>) -> Vec<Form> {
    optional(
        f,
        "8.1.187",
        "kh/gh/th/dh/bh → h (h-rule, intervocalic; bahulam)",
        aspirates_to_h,
    )
}

fn voiced(t: Tok) -> Option<Tok> {
    match t {
        K => Some(G),
        T => Some(D),
        P => Some(B),
        TH => Some(DH),
        PH => Some(BH),
        _ => None,
    }
}

/// Intervocalic voicing: one branch per site, then all sites together.
fn voicing(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let t = &f.tokens;
        let at: Vec<(usize, Tok)> = (0..t.len())
            .filter(|&i| intervocalic(t, i))
            .filter_map(|i| voiced(t[i]).map(|v| (i, v)))
            .collect();
        let mut branches = Vec::new();
        for &(p, v) in &at {
            let mut new = t.clone();
            new[p] = protect(v);
            let desc = format!("{} → {} intervocalic (Śaurasenī-type)", name(t[p]), name(v));
            branches.push(f.derive(new, "voicing", desc));
        }
        if at.len() > 1 {
            let mut new = t.clone();
            for &(p, v) in &at {
                new[p] = protect(v);
            }
            let desc = "Multiple C voiced intervocalic (Śaurasenī-type)";
            branches.push(f.derive(new, "voicing", desc));
        }
        out.push(f);
        out.extend(branches);
    }
    out
}

/// Replace an unmarked intervocalic `from` with a marked `to`.
fn medial(t: &[Tok], from: Tok, to: Tok) -> Vec<Tok> {
    (0..t.len())
        .map(|i| {
            if t[i] == from && intervocalic(t, i) {
                protect(to)
            } else {
                t[i]
            }
        })
        .collect()
}

fn t_to_retroflex(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.195+", "t → ḍ intervocalic (bahulam)", |t| {
        medial(t, T, DD)
    })
}

/// Ya-sruti branching per hiatus instead of all or nothing.
fn ya_shruti_per_site(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let t = &f.tokens;
        let at: Vec<usize> = (0..t.len().saturating_sub(1))
            .filter(|&i| is_vowel(t[i]) && is_vowel(t[i + 1]))
            .collect();
        let glide = |only: Option<usize>| {
            let mut new = Vec::with_capacity(t.len() + at.len());
            for (i, &x) in t.iter().enumerate() {
                new.push(x);
                if only.map_or_else(|| at.contains(&i), |p| p == i) {
                    new.push(Y);
                }
            }
            new
        };
        let mut branches = Vec::new();
        for &p in &at {
            let desc = "V+V hiatus → V+y+V at one site (ya-śruti)";
            branches.push(f.derive(glide(Some(p)), "ya-śruti", desc));
        }
        if at.len() > 1 {
            let desc = "V+V hiatus → V+y+V at every site (ya-śruti)";
            branches.push(f.derive(glide(None), "ya-śruti", desc));
        }
        out.push(f);
        out.extend(branches);
    }
    out
}

/// Vocalic r as a three-way alternative (a, i, u). With several of them, all
/// take the same vowel.
fn vocalic_r(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let count = f.tokens.iter().filter(|&&t| t == RR).count();
        if count == 0 {
            out.push(f);
            continue;
        }
        for (vowel, sutra) in [(A, "8.1.126"), (I, "8.1.128"), (U, "8.1.131")] {
            let new = f
                .tokens
                .iter()
                .map(|&t| if t == RR { vowel } else { t })
                .collect();
            let all = if count == 1 { "" } else { " throughout" };
            let desc = format!("ṛ → {}{all} (vocalic r)", name(vowel));
            out.push(f.derive(new, sutra, desc));
        }
    }
    out
}

fn b_to_v_optional(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.237", "b → v intervocalic (bahulam)", |t| {
        (0..t.len())
            .map(|i| {
                if t[i] == B && intervocalic(t, i) {
                    V
                } else {
                    t[i]
                }
            })
            .collect()
    })
}

/// e and o may surface as i and u before a cluster.
fn raise_before_cluster(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.84", "e → i, o → u before cluster", |t| {
        let mut out = t.to_vec();
        for i in 0..t.len().saturating_sub(2) {
            if is_consonant(t[i + 1]) && is_consonant(t[i + 2]) {
                out[i] = match t[i] {
                    E => I,
                    O => U,
                    other => other,
                };
            }
        }
        out
    })
}

/// vy to vv medially, to v initially.
fn vy_cluster(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.24", "vy → vv (initially vy → v)", |t| {
        let mut new = Vec::with_capacity(t.len());
        let mut i = 0;
        while i < t.len() {
            if t[i..].starts_with(&[V, Y]) {
                if i > 0 {
                    new.push(protect(V));
                }
                new.push(protect(V));
                i += 2;
            } else {
                new.push(t[i]);
                i += 1;
            }
        }
        new
    })
}

fn medial_y_to_j(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.245", "y → j intervocalic (bahulam)", |t| {
        medial(t, Y, J)
    })
}

fn sk_cluster(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.3", "ṣk → kkh", |t| {
        let t = gem_sub(t, &[SS, K, R], KH);
        let t = gem_sub(&t, &[SS, K], KH);
        gem_sub(&t, &[S, K], KH)
    })
}

fn gna_to_gga(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.43", "gna → gga (beside ṇṇa)", |t| {
        let t = gem_sub(t, &[G, N], G);
        gem_sub(&t, &[K, N], K)
    })
}

fn stha_to_ttha(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.9", "sth → tth (beside ṭṭh)", |t| {
        gem_sub(t, &[S, TH], TH)
    })
}

/// Final -at may be the present participle in -ṃta.
fn at_participle(forms: Vec<Form>) -> Vec<Form> {
    let mut out = Vec::new();
    for f in forms {
        let branch = match f.tokens.as_slice() {
            [head @ .., A, T] => Some(f.derive(
                [head, &[A, M_DOT, T, A]].concat(),
                "8.1.11",
                "-at → -ṃta (present participle)",
            )),
            _ => None,
        };
        out.push(f);
        out.extend(branch);
    }
    out
}

/// The stock dhya pattern never matches because dh is one token.
fn dhya_fixed(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.26", "dhya → jjha", |t| gem_sub(t, &[DH, Y], JH))
}

fn visarga_medial(f: Vec<Form>) -> Vec<Form> {
    obligatory(f, "8.1.37", "ḥ → ∅ (medial visarga)", |t| {
        t.iter().copied().filter(|&x| x != H_DOT).collect()
    })
}

fn t_to_dh(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.1.195", "ṭ → ḍh intervocalic (bahulam)", |t| {
        medial(t, TT, DDH)
    })
}

fn ts_cluster(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.21", "ts → ccha", |t| gem_sub(t, &[T, S], CH))
}

/// rt (vocalic or consonantal r) to retroflex tt. Runs before the vowel branch.
fn rt_retroflex(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.34", "ṛt → ṭṭ (retroflexion)", |t| {
        let mut new = Vec::with_capacity(t.len() + 1);
        let mut i = 0;
        while i < t.len() {
            let first = t[i];
            if (first == RR || first == R) && t.get(i + 1) == Some(&T) {
                let mut j = i + 2;
                let double = t.get(j) == Some(&T);
                if first == RR {
                    // The vowel leaves an a; t doubles only if already double.
                    new.extend([A, protect(TT)]);
                    if double {
                        new.push(protect(TT));
                    }
                } else {
                    new.extend([protect(TT), protect(TT)]);
                }
                if double {
                    j += 1;
                }
                i = j;
            } else {
                new.push(first);
                i += 1;
            }
        }
        new
    })
}

fn rs_to_anusvara(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.78", "rś/rṣ/rs → ṃs", |t| {
        let t = replace_all(t, &[R, SH], &[M_DOT, S]);
        let t = replace_all(&t, &[R, SS], &[M_DOT, S]);
        replace_all(&t, &[R, S], &[M_DOT, S])
    })
}

fn sma_simple(f: Vec<Form>) -> Vec<Form> {
    optional(f, "8.2.74", "sma → ma (ungeminated)", |t| {
        replace_all(t, &[S, M], &[protect(M)])
    })
}

/// The variant pipeline: the stock order with the extra rules slotted in and
/// 8.1.187, 8.1.237 and ya-sruti replaced.
#[rustfmt::skip]
pub const PIPELINE: &[Rule] = &[
    at_participle, visarga_medial,
    r8_1_260,
    // one three-way branch replaces 8.1.126/128/131
    r8_1_148, r8_1_159, rt_retroflex, vocalic_r,
    r8_1_84, raise_before_cluster,
    r8_1_245, r8_1_229,
    // vy must be settled before anything reduces the cluster
    vy_cluster, dhya_fixed, ts_cluster, rs_to_anusvara, sma_simple, sk_cluster,
    gna_to_gga, stha_to_ttha,
    r8_2_3, r8_2_74, r8_2_75, r8_2_76, r8_2_13, r8_2_21, r8_2_63, r8_2_24,
    r8_2_26, r8_2_34, r8_2_42, r8_2_9, r8_2_45, r8_2_29, r8_2_43, r8_2_52,
    r8_2_53, r8_2_61,
    r8_1_25,
    r8_2_77_79,
    r8_1_11, r8_1_23, r8_1_37,
    // voicing competes with elision, so it goes first
    voicing, t_to_retroflex, medial_y_to_j,
    r8_1_177, r8_1_179_231, aspirates_optional, t_to_dh, r8_1_195, r8_1_202,
    r8_1_224, r8_1_228, b_to_v_optional, r8_1_178, r8_1_247, r8_1_255,
    r8_1_261, r8_1_267,
    ya_shruti_per_site,
];
