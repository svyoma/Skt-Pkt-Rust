//! Conversion between Devanagari and IAST. Follows the conventions of
//! Aksharamukha (https://github.com/virtualvinodh/aksharamukha) for the
//! characters used in Sanskrit and Prakrit, including the hiatus spelling
//! a + i = aï and a + u = aü.

const VIRAMA: char = '\u{94d}';
const NUKTA: char = '\u{93c}';

/// (Devanagari, IAST)
#[rustfmt::skip]
const CONSONANTS: &[(&str, &str)] = &[
    ("क", "k"), ("ख", "kh"), ("ग", "g"), ("घ", "gh"), ("ङ", "ṅ"),
    ("च", "c"), ("छ", "ch"), ("ज", "j"), ("झ", "jh"), ("ञ", "ñ"),
    ("ट", "ṭ"), ("ठ", "ṭh"), ("ड", "ḍ"), ("ढ", "ḍh"), ("ण", "ṇ"),
    ("त", "t"), ("थ", "th"), ("द", "d"), ("ध", "dh"), ("न", "n"),
    ("प", "p"), ("फ", "ph"), ("ब", "b"), ("भ", "bh"), ("म", "m"),
    ("य", "y"), ("र", "r"), ("ल", "l"), ("व", "v"),
    ("श", "ś"), ("ष", "ṣ"), ("स", "s"), ("ह", "h"), ("ळ", "l\u{324}"),
    // nukta letters
    ("\u{958}", "q"), ("\u{959}", "k\u{35f}h"), ("\u{95a}", "ġ"), ("\u{95b}", "z"),
    ("\u{95c}", "r\u{324}"), ("\u{95d}", "r\u{324}h"), ("\u{95e}", "f"),
    ("\u{95f}", "ẏ"), ("\u{929}", "ṉ"), ("\u{931}", "ṟ"), ("\u{934}", "ḻ"),
    ("ङ\u{93c}", "ṅ\u{308}"),
];

/// (independent, vowel sign, IAST). The sign of a is empty.
#[rustfmt::skip]
const VOWELS: &[(char, &str, &str)] = &[
    ('अ', "", "a"), ('आ', "ा", "ā"), ('इ', "ि", "i"), ('ई', "ी", "ī"),
    ('उ', "ु", "u"), ('ऊ', "ू", "ū"), ('ऋ', "ृ", "ṛ"), ('ॠ', "ॄ", "ṝ"),
    ('ऌ', "ॢ", "ḷ"), ('ॡ', "ॣ", "ḹ"), ('ए', "े", "e"), ('ऐ', "ै", "ai"),
    ('ओ', "ो", "o"), ('औ', "ौ", "au"), ('ऎ', "ॆ", "ĕ"), ('ऒ', "ॊ", "ŏ"),
    ('ऍ', "ॅ", "æ"), ('ऑ', "ॉ", "ô"),
];

#[rustfmt::skip]
const OTHERS: &[(&str, &str)] = &[
    ("ं", "ṃ"), ("ः", "ḥ"), ("ँ", "m\u{310}"), ("ऽ", "'"), ("।", "."), ("॥", ".."),
    ("०", "0"), ("१", "1"), ("२", "2"), ("३", "3"), ("४", "4"),
    ("५", "5"), ("६", "6"), ("७", "7"), ("८", "8"), ("९", "9"),
];

pub fn is_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c))
}

pub fn to_iast(text: &str) -> String {
    let chars: Vec<char> = text
        .chars()
        .filter(|&c| c != '\u{200c}' && c != '\u{200d}')
        .collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // A consonant, possibly followed by a combining nukta.
        let letter = |s: &str| {
            CONSONANTS
                .iter()
                .find(|(d, _)| *d == s)
                .map(|&(_, iast)| iast)
        };
        let composed = chars.get(i + 1).filter(|&&n| n == NUKTA).and_then(|_| {
            precompose(c)
                .and_then(|p| letter(&p.to_string()))
                .or_else(|| letter(&format!("{c}{NUKTA}")))
        });
        let plain = || letter(c.encode_utf8(&mut [0; 4]));
        if let Some((iast, used)) = composed.map(|s| (s, 2)).or_else(|| plain().map(|s| (s, 1))) {
            out.push_str(iast);
            i += used;
            let next = chars.get(i).copied();
            if next == Some(VIRAMA) {
                i += 1;
                // Keep a dead stop + h apart from the aspirate digraph.
                let stop = matches!(
                    iast,
                    "k" | "g" | "c" | "j" | "ṭ" | "ḍ" | "t" | "d" | "p" | "b"
                );
                if stop && chars.get(i) == Some(&'ह') {
                    out.push('_');
                }
            } else if let Some(v) = next.and_then(|n| {
                VOWELS
                    .iter()
                    .find(|v| !v.1.is_empty() && v.1.starts_with(n))
            }) {
                out.push_str(v.2);
                i += 1;
            } else {
                out.push('a');
            }
            continue;
        }
        if let Some(v) = VOWELS.iter().find(|v| v.0 == c) {
            // Keep a hiatus from reading back as a diphthong.
            match (out.ends_with('a'), v.2) {
                (true, "i") => out.push('ï'),
                (true, "u") => out.push('ü'),
                _ => out.push_str(v.2),
            }
        } else if let Some(v) = VOWELS
            .iter()
            .find(|v| !v.1.is_empty() && v.1.starts_with(c))
        {
            out.push_str(v.2);
        } else if c == 'ॐ' {
            out.push_str("oṃ");
        } else if let Some(&(_, s)) = OTHERS.iter().find(|(d, _)| d.starts_with(c)) {
            out.push_str(s);
        } else if c != VIRAMA {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn precompose(c: char) -> Option<char> {
    Some(match c {
        'क' => '\u{958}',
        'ख' => '\u{959}',
        'ग' => '\u{95a}',
        'ज' => '\u{95b}',
        'ड' => '\u{95c}',
        'ढ' => '\u{95d}',
        'फ' => '\u{95e}',
        'य' => '\u{95f}',
        'न' => '\u{929}',
        'र' => '\u{931}',
        'ळ' => '\u{934}',
        _ => return None,
    })
}

/// Longest entry of `table` that prefixes `s`.
fn longest<'a, T>(s: &str, table: impl Iterator<Item = (&'a str, T)>) -> Option<(usize, T)> {
    table
        .filter(|(key, _)| s.starts_with(key))
        .max_by_key(|(key, _)| key.len())
        .map(|(key, value)| (key.len(), value))
}

pub fn to_devanagari(text: &str) -> String {
    // A breve marks metrical shortness and is not a separate letter.
    let lower = text
        .to_lowercase()
        .replace('ṁ', "ṃ")
        .replace('ă', "a")
        .replace('ĭ', "i")
        .replace('ŭ', "u");
    let vowel = |s: &str| longest(s, VOWELS.iter().map(|v| (v.2, v)));
    let mut rest = lower.as_str();
    let mut out = String::new();
    // Whether the letter just written ends in the vowel a, which is what makes
    // a following ï, ü or _ a hiatus mark.
    let mut after_a = false;
    while let Some(c) = rest.chars().next() {
        let consonant = longest(rest, CONSONANTS.iter().map(|&(d, i)| (i, d)));
        let was_a = std::mem::take(&mut after_a);
        // m + candrabindu is a sign, not the consonant m.
        if let Some((len, deva)) = consonant.filter(|_| !rest.starts_with("m\u{310}")) {
            out.push_str(deva);
            rest = &rest[len..];
            if let Some((len, v)) = vowel(rest) {
                out.push_str(v.1);
                after_a = v.2 == "a";
                rest = &rest[len..];
            } else if let Some(tail) = rest.strip_prefix('ü') {
                out.push('\u{956}');
                rest = tail;
            } else {
                out.push(VIRAMA);
                // '_' only separates letters that would otherwise join.
                rest = rest.strip_prefix('_').unwrap_or(rest);
            }
        } else if let Some((len, v)) = vowel(rest) {
            out.push(v.0);
            after_a = v.2 == "a";
            rest = &rest[len..];
        } else if let Some((len, deva)) = longest(rest, OTHERS.iter().map(|&(d, i)| (i, d))) {
            out.push_str(deva);
            rest = &rest[len..];
        } else {
            let after = &rest[c.len_utf8()..];
            match c {
                'ï' if was_a => out.push('इ'),
                'ü' if was_a => out.push('उ'),
                'ü' => out.push('\u{976}'),
                '_' if after.starts_with(['i', 'u']) => {}
                _ => out.push(c),
            }
            rest = after;
        }
    }
    // Om is written as one sign only when it stands alone.
    if out.contains("ओं") {
        // Letters, signs and digits join; punctuation and the virama do not.
        let joins = |c: char| {
            !matches!(c, VIRAMA | 'ऽ' | '।' | '॥')
                && (c.is_alphanumeric() || ('\u{900}'..='\u{97f}').contains(&c))
        };
        let mut fixed = String::new();
        let mut tail = out.as_str();
        while let Some(at) = tail.find("ओं") {
            let after = &tail[at + "ओं".len()..];
            fixed.push_str(&tail[..at]);
            let alone = !fixed.chars().next_back().is_some_and(joins)
                && !after.chars().next().is_some_and(joins);
            fixed.push_str(if alone { "ॐ" } else { "ओं" });
            tail = after;
        }
        fixed.push_str(tail);
        return fixed;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for (deva, iast) in [("धर्म", "dharma"), ("कृष्ण", "kṛṣṇa"), ("अग्निः", "agniḥ")]
        {
            assert_eq!(to_iast(deva), iast);
            assert_eq!(to_devanagari(iast), deva);
        }
    }

    #[test]
    fn hiatus_and_om() {
        assert_eq!(to_iast("कइ"), "kaï");
        assert_eq!(to_devanagari("kaï"), "कइ");
        assert_eq!(to_devanagari("aü"), "अउ");
        assert_eq!(to_iast("अब्ह"), "ab_ha");
        assert_eq!(to_devanagari("oṃ"), "ॐ");
    }
}
