//! Optional ranking evidence, read from a user-supplied JSON file. Without one
//! every form counts as derived and longer derivations rank lower.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::Deserialize;
use serde_json::{Map, Value};

const EXACT_PAIR: f64 = 0.97;
const LENIENT_PAIR: f64 = 0.88;
const WORD: f64 = 0.72;
const WORD_LENIENT: f64 = 0.66;
const LEXICAL: f64 = 0.60;
const DERIVED: f64 = 0.40;
const RULE_PENALTY: f64 = 0.015;

#[derive(Deserialize, Default)]
struct File {
    #[serde(default)]
    meta: Map<String, Value>,
    /// Kept in file order, which `forms_for` depends on.
    #[serde(default)]
    skt2pkt: Map<String, Value>,
    #[serde(default)]
    attested: Vec<String>,
}

#[derive(Default)]
pub struct Lexicon {
    pub meta: Map<String, Value>,
    pairs: HashMap<String, Vec<String>>,
    attested: HashSet<String>,
    /// normalised Sanskrit -> the first headword that folds to it
    first: HashMap<String, String>,
    norm_pairs: HashMap<String, HashSet<String>>,
    norm_attested: HashSet<String>,
}

/// Fold the spelling variation sources disagree about.
pub fn normalise(s: &str) -> String {
    const HOMORGANIC: [(&str, &str); 10] = [
        ("ṅk", "ṃk"),
        ("ṅg", "ṃg"),
        ("ñc", "ṃc"),
        ("ñj", "ṃj"),
        ("ṇṭ", "ṃṭ"),
        ("ṇḍ", "ṃḍ"),
        ("nt", "ṃt"),
        ("nd", "ṃd"),
        ("mp", "ṃp"),
        ("mb", "ṃb"),
    ];
    let mut s = s.trim().replace('ṁ', "ṃ");
    for (a, b) in HOMORGANIC {
        if s.contains(a) {
            s = s.replace(a, b);
        }
    }
    s.chars()
        .map(|c| match c {
            'ï' => 'i',
            'ü' => 'u',
            'ṇ' | 'ṅ' | 'ñ' => 'n',
            other => other,
        })
        .collect()
}

impl Lexicon {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read lexicon {}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("invalid lexicon {}: {e}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        let file: File = serde_json::from_str(text)?;
        let mut lex = Lexicon {
            meta: file.meta,
            ..Lexicon::default()
        };
        for (skt, forms) in file.skt2pkt {
            let forms: Vec<String> = serde_json::from_value(forms)?;
            let key = normalise(&skt);
            lex.norm_pairs
                .entry(key.clone())
                .or_default()
                .extend(forms.iter().map(|f| normalise(f)));
            lex.first.entry(key).or_insert_with(|| skt.clone());
            lex.pairs.insert(skt, forms);
        }
        lex.norm_attested = file.attested.iter().map(|f| normalise(f)).collect();
        lex.attested = file.attested.into_iter().collect();
        Ok(lex)
    }

    /// (evidence tier, confidence) for one candidate. `steps` is the length of
    /// its derivation.
    pub fn evidence(
        &self,
        skt: &str,
        form: &str,
        steps: usize,
        from_exception: bool,
    ) -> (&'static str, f64) {
        let exact = self
            .pairs
            .get(skt)
            .is_some_and(|v| v.iter().any(|x| x == form));
        let (tier, conf) = if exact {
            ("attested_pair", EXACT_PAIR)
        } else {
            let nf = normalise(form);
            let pair = self.norm_pairs.get(&normalise(skt));
            if pair.is_some_and(|p| p.contains(&nf)) {
                ("attested_pair_variant", LENIENT_PAIR)
            } else if self.attested.contains(form) {
                ("attested_word", WORD)
            } else if self.norm_attested.contains(&nf) {
                ("attested_word_variant", WORD_LENIENT)
            } else {
                let base = if from_exception { LEXICAL } else { DERIVED };
                let conf = base - RULE_PENALTY * steps.saturating_sub(1) as f64;
                ("derived", conf.max(0.15))
            }
        };
        (tier, (conf.min(0.99) * 1000.0).round() / 1000.0)
    }

    /// Attested Prakrit forms recorded for this Sanskrit headword.
    pub fn forms_for(&self, skt: &str) -> &[String] {
        self.pairs
            .get(skt)
            .or_else(|| self.pairs.get(self.first.get(&normalise(skt))?))
            .map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers() {
        let lex = Lexicon::parse(r#"{"skt2pkt":{"deva":["deva"]},"attested":["namo"]}"#).unwrap();
        assert_eq!(
            lex.evidence("deva", "deva", 0, false),
            ("attested_pair", 0.97)
        );
        assert_eq!(
            lex.evidence("x", "ṇamo", 0, false).0,
            "attested_word_variant"
        );
        assert_eq!(lex.evidence("x", "y", 3, false), ("derived", 0.37));
    }
}
