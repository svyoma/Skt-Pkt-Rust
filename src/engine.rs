//! Orchestrates case-ending stripping, exception lookup and the rule pipeline.

use std::collections::HashSet;

use crate::exceptions::lookup;
use crate::phonemes::{strip_vibhakti, tokenize, Tok, G, K};
use crate::rules::{ya_shruti, Form, Rule, Step, PIPELINE};
use crate::variants;

/// Words longer than this are refused: the number of branches grows with length.
pub const MAX_CHARS: usize = 200;

#[derive(Debug)]
pub struct Derivation {
    pub stem: String,
    pub vibhakti_stripped: Option<&'static str>,
    pub from_exception: bool,
    /// Candidates in rule order, unique by surface string.
    pub forms: Vec<Form>,
}

/// Keep the first form for each non-empty surface string.
fn deduplicate(forms: Vec<Form>) -> Vec<Form> {
    let mut seen = HashSet::new();
    forms
        .into_iter()
        .filter(|f| {
            let key: Vec<Tok> = f.tokens.iter().map(|&t| crate::phonemes::bare(t)).collect();
            // Token sequences can differ yet spell the same (a+i and ai), so
            // compare what is written.
            !key.is_empty() && seen.insert(crate::phonemes::detokenize(&key))
        })
        .collect()
}

fn run(tokens: Vec<Tok>, rules: &[Rule], cap: usize) -> Vec<Form> {
    let mut forms = vec![Form::new(tokens, Vec::new())];
    for rule in rules {
        forms = rule(forms);
        if forms.len() > cap {
            forms = deduplicate(forms);
            forms.truncate(cap);
        }
    }
    deduplicate(forms)
}

/// Add a g-variant of every form containing k.
fn soften(mut forms: Vec<Form>) -> Vec<Form> {
    let extra: Vec<Form> = forms
        .iter()
        .filter(|f| f.tokens.contains(&K))
        .map(|f| {
            let new = f
                .tokens
                .iter()
                .map(|&t| if t == K { G } else { t })
                .collect();
            let mut s = f.derive(new, "soften", "k → g (voiced softening)");
            s.softened = true;
            s
        })
        .collect();
    forms.extend(extra);
    deduplicate(forms)
}

/// Derive Prakrit candidates for one Sanskrit word written in IAST.
pub fn derive(word: &str, soften_k: bool, with_variants: bool) -> Derivation {
    let word = word.trim();
    if word.is_empty() {
        return Derivation {
            stem: String::new(),
            vibhakti_stripped: None,
            from_exception: false,
            forms: Vec::new(),
        };
    }
    let (stem, ending) = strip_vibhakti(word);

    let mut hit = None;
    for candidate in [stem.as_str(), word] {
        if let Some(entries) = lookup(candidate) {
            hit = Some((candidate.to_string(), entries));
            break;
        }
    }

    let from_exception = hit.is_some();
    let (stem, mut forms) = match hit {
        Some((candidate, entries)) => {
            let forms = entries
                .iter()
                .map(|&(prakrit, ids, desc)| {
                    let mut trace: Vec<Step> = ids.iter().map(|&id| Step::new(id, "")).collect();
                    if !desc.is_empty() {
                        trace.push(Step::new("lexical", desc));
                    }
                    Form::new(tokenize(prakrit), trace)
                })
                .collect();
            (candidate, deduplicate(ya_shruti(forms)))
        }
        None => {
            let tokens = tokenize(&stem);
            let forms = if tokens.is_empty() {
                Vec::new()
            } else if with_variants {
                run(tokens, variants::PIPELINE, variants::CAP)
            } else {
                run(tokens, PIPELINE, 64)
            };
            (stem, forms)
        }
    };
    if soften_k {
        forms = soften(forms);
    }
    Derivation {
        stem,
        vibhakti_stripped: ending,
        from_exception,
        forms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn surfaces(d: &Derivation) -> Vec<String> {
        d.forms.iter().map(Form::surface).collect()
    }

    #[test]
    fn exception_takes_priority() {
        let d = derive("agni", false, false);
        assert!(d.from_exception);
        assert_eq!(surfaces(&d), ["aggi"]);
    }

    #[test]
    fn pipeline_branches() {
        let d = derive("rāja", false, false);
        assert_eq!(surfaces(&d), ["rāja", "rāya", "rāa"]);
        assert_eq!(d.forms[2].rules[1].id, "8.1.247");
    }

    #[test]
    fn variants_add_forms() {
        let plain = surfaces(&derive("kṛta", false, false));
        let wide = surfaces(&derive("kṛta", false, true));
        assert!(!plain.iter().any(|s| s == "kiya"));
        assert!(wide.iter().any(|s| s == "kiya"));
    }

    #[test]
    fn empty_and_unknown_input() {
        assert!(derive("", false, false).forms.is_empty());
        assert!(derive("123", false, false).forms.is_empty());
    }
}
