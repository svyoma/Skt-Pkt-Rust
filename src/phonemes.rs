//! IAST phoneme inventory, tokenizer and case-ending stripper.
//!
//! A token is one byte: an index into [`NAMES`], with [`PROT`] set when the
//! phoneme is an adesa (a substitute). By Hemacandra's single-substitution
//! principle a marked token is not substituted again; an exact comparison with
//! an unmarked constant therefore never matches it.

pub type Tok = u8;
pub const PROT: Tok = 0x80;

/// Longest-first, so the tokenizer can take the first match.
#[rustfmt::skip]
pub const NAMES: [&str; 48] = [
    "ai", "au",
    "ā", "ī", "ū", "ṝ",
    "kh", "gh", "ch", "jh", "ṭh", "ḍh", "th", "dh", "ph", "bh",
    "ṭ", "ḍ", "ṇ", "ñ", "ṅ", "ś", "ṣ",
    "ṛ", "ḷ",
    "ṃ", "ḥ",
    "k", "g", "c", "j", "t", "d", "p", "b", "m",
    "y", "r", "l", "v", "s", "h", "n",
    "a", "i", "u", "e", "o",
];

macro_rules! toks {
    ($($name:ident = $i:expr),+ $(,)?) => { $(pub const $name: Tok = $i;)+ };
}

#[rustfmt::skip]
toks!(
    AI = 0, AU = 1, AA = 2, II = 3, UU = 4, RRR = 5,
    KH = 6, GH = 7, CH = 8, JH = 9, TTH = 10, DDH = 11, TH = 12, DH = 13, PH = 14, BH = 15,
    TT = 16, DD = 17, NN = 18, NY = 19, NG = 20, SH = 21, SS = 22,
    RR = 23, LL = 24, M_DOT = 25, H_DOT = 26,
    K = 27, G = 28, C = 29, J = 30, T = 31, D = 32, P = 33, B = 34, M = 35,
    Y = 36, R = 37, L = 38, V = 39, S = 40, H = 41, N = 42,
    A = 43, I = 44, U = 45, E = 46, O = 47,
);

pub const fn protect(t: Tok) -> Tok {
    t | PROT
}

pub const fn bare(t: Tok) -> Tok {
    t & !PROT
}

pub const fn is_protected(t: Tok) -> bool {
    t & PROT != 0
}

pub fn name(t: Tok) -> &'static str {
    NAMES[bare(t) as usize]
}

pub fn is_vowel(t: Tok) -> bool {
    matches!(
        bare(t),
        A | AA | I | II | U | UU | RR | RRR | LL | E | AI | O | AU
    )
}

pub fn is_consonant(t: Tok) -> bool {
    let b = bare(t);
    matches!(b, KH..=SS | LL | K..=N)
}

/// Unmarked vowels that are long (used by 8.1.84).
pub fn is_long_vowel(t: Tok) -> bool {
    matches!(t, AA | II | UU | RRR | E | O | AI | AU)
}

/// Only the true long vowels block gemination (8.2.92); e and o count as short.
pub fn blocks_gemination(t: Tok) -> bool {
    matches!(t, AA | II | UU | RRR)
}

/// A non-initial consonant between two vowels (8.1.176 adhikara).
pub fn intervocalic(t: &[Tok], i: usize) -> bool {
    is_consonant(t[i]) && i > 0 && i + 1 < t.len() && is_vowel(t[i - 1]) && is_vowel(t[i + 1])
}

pub fn tokenize(word: &str) -> Vec<Tok> {
    let mut rest = word.trim();
    let mut out = Vec::with_capacity(rest.len());
    while let Some(first) = rest.chars().next() {
        match NAMES.iter().position(|n| rest.starts_with(n)) {
            Some(i) => {
                out.push(i as Tok);
                rest = &rest[NAMES[i].len()..];
            }
            // Unknown characters are skipped.
            None => rest = &rest[first.len_utf8()..],
        }
    }
    out
}

pub fn detokenize(tokens: &[Tok]) -> String {
    tokens.iter().map(|&t| name(t)).collect()
}

/// 8.2.90: an aspirate doubles as unaspirated + aspirate. 8.2.93: r and h do
/// not double. The first (new) copy is always unmarked.
pub fn double_consonant(c: Tok) -> Vec<Tok> {
    let first = match bare(c) {
        R | H => return vec![c],
        KH => K,
        GH => G,
        CH => C,
        JH => J,
        TTH => TT,
        DDH => DD,
        TH => T,
        DH => D,
        PH => P,
        BH => B,
        other => other,
    };
    vec![first, c]
}

/// Unambiguous case endings, in the order they are tried.
const ENDINGS: [(&str, &str); 13] = [
    ("asya", "a"),
    ("asmin", "a"),
    ("āt", "a"),
    ("ena", "a"),
    ("āya", "a"),
    ("aḥ", "a"),
    ("am", "a"),
    ("āḥ", "a"),
    ("ān", "a"),
    ("āyāḥ", "ā"),
    ("āyām", "ā"),
    ("ḥ", ""),
    ("ṃ", ""),
];

/// Returns the stem and the ending removed, if any. The stem must keep at
/// least max(2, length of the ending) characters.
pub fn strip_vibhakti(word: &str) -> (String, Option<&'static str>) {
    for (suffix, repl) in ENDINGS {
        if let Some(head) = word.strip_suffix(suffix) {
            let stem = format!("{head}{repl}");
            if stem.chars().count() >= suffix.chars().count().max(2) {
                return (stem, Some(suffix));
            }
        }
    }
    (word.to_string(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_digraphs() {
        assert_eq!(tokenize("dharma"), [DH, A, R, M, A]);
        assert_eq!(detokenize(&tokenize("kṣetra")), "kṣetra");
    }

    #[test]
    fn strips_endings_with_guard() {
        assert_eq!(strip_vibhakti("devasya"), ("deva".into(), Some("asya")));
        assert_eq!(strip_vibhakti("am"), ("am".into(), None));
    }
}
