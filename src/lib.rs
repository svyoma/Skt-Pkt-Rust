//! Rule-based Sanskrit to Prakrit derivation after Hemacandra's
//! Siddhahemasabdanusasana (8.1-8.2).

pub mod engine;
pub mod exceptions;
pub mod lexicon;
pub mod links;
pub mod phonemes;
pub mod rules;
pub mod translit;
pub mod variants;

use serde::Serialize;
use serde_json::{Map, Value};

use lexicon::{normalise, Lexicon};
use links::{dictionary_links, sutras, DictLink, Sutra};

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Also offer k to g softened forms.
    pub soften_k: bool,
    /// Use the extra variant rules.
    pub variants: bool,
}

#[derive(Debug, Serialize)]
pub struct RuleStep {
    pub id: &'static str,
    pub desc: String,
    pub sutras: Vec<Sutra>,
}

#[derive(Debug, Serialize)]
pub struct Candidate {
    pub prakrit: String,
    pub devanagari: String,
    pub rules: Vec<RuleStep>,
    pub softened: bool,
    pub evidence: &'static str,
    pub confidence: f64,
    pub dictionaries: Vec<DictLink>,
}

/// A form the lexicon records that the rules did not produce.
#[derive(Debug, Serialize)]
pub struct Underived {
    pub prakrit: String,
    pub devanagari: String,
    pub evidence: &'static str,
    pub confidence: f64,
    pub rules: Vec<RuleStep>,
    pub dictionaries: Vec<DictLink>,
}

#[derive(Debug, Serialize)]
pub struct Translation {
    pub input: String,
    pub input_script: &'static str,
    pub sanskrit_iast: String,
    pub sanskrit_devanagari: String,
    pub stem: String,
    pub vibhakti_stripped: Option<&'static str>,
    pub from_exception: bool,
    pub has_k: bool,
    pub variants: bool,
    /// Best evidence first; ties keep rule order.
    pub forms: Vec<Candidate>,
    pub attested_not_derived: Vec<Underived>,
    pub lexicon: Option<Map<String, Value>>,
}

/// Translate one Sanskrit word given in IAST or Devanagari. An empty
/// [`Lexicon`] ranks by derivation length alone.
pub fn translate(word: &str, lex: &Lexicon, opts: Options) -> Result<Translation, String> {
    let word = word.trim();
    if word.is_empty() {
        return Err("No word provided".into());
    }
    if word.chars().count() > engine::MAX_CHARS {
        return Err(format!(
            "input is longer than {} characters; give one word at a time",
            engine::MAX_CHARS
        ));
    }
    let devanagari_input = translit::is_devanagari(word);
    let iast = if devanagari_input {
        translit::to_iast(word).trim().to_string()
    } else {
        word.to_string()
    };
    let d = engine::derive(&iast, opts.soften_k, opts.variants);

    let has_k = d.forms.iter().any(|f| f.surface().contains('k'));
    let mut forms: Vec<Candidate> = d
        .forms
        .into_iter()
        .map(|f| {
            let prakrit = f.surface();
            let (evidence, confidence) =
                lex.evidence(&iast, &prakrit, f.rules.len(), d.from_exception);
            let devanagari = translit::to_devanagari(&prakrit);
            Candidate {
                dictionaries: dictionary_links(&devanagari),
                rules: f
                    .rules
                    .into_iter()
                    .map(|s| RuleStep {
                        sutras: sutras(s.id),
                        id: s.id,
                        desc: s.desc,
                    })
                    .collect(),
                softened: f.softened,
                prakrit,
                devanagari,
                evidence,
                confidence,
            }
        })
        .collect();

    let got: Vec<String> = forms.iter().map(|f| normalise(&f.prakrit)).collect();
    let attested_not_derived = lex
        .forms_for(&iast)
        .iter()
        .filter(|a| !got.contains(&normalise(a)))
        .map(|a| {
            let devanagari = translit::to_devanagari(a);
            Underived {
                dictionaries: dictionary_links(&devanagari),
                prakrit: a.clone(),
                devanagari,
                evidence: "attested_pair",
                confidence: 0.97,
                rules: Vec::new(),
            }
        })
        .collect();

    // sort_by is stable
    forms.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));

    Ok(Translation {
        input: word.to_string(),
        input_script: if devanagari_input {
            "Devanagari"
        } else {
            "IAST"
        },
        sanskrit_devanagari: if devanagari_input {
            word.to_string()
        } else {
            translit::to_devanagari(&iast)
        },
        sanskrit_iast: iast,
        stem: d.stem,
        vibhakti_stripped: d.vibhakti_stripped,
        from_exception: d.from_exception,
        has_k,
        variants: opts.variants,
        forms,
        attested_not_derived,
        lexicon: Some(lex.meta.clone()),
    })
}
