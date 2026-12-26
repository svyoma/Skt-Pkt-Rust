//! Links from a rule id to the sutra text, and from a form to a dictionary.

use serde::Serialize;

const SUTRA_BASE: &str = "https://grammar.theprakritblog.com/sutra.html?id=";
const SHETH: &str = "https://dsal.uchicago.edu/cgi-bin/app/sheth_query.py";
const VIRAMA: char = '\u{94d}';

#[derive(Debug, Clone, Serialize)]
pub struct Sutra {
    #[serde(rename = "ref")]
    pub reference: String,
    pub id: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DictLink {
    pub source: &'static str,
    pub label: &'static str,
    pub title: String,
    pub url: String,
}

fn number(s: &str) -> Option<u32> {
    if s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

/// "8.2.77-79" or "8.1.4" to (adhyaya, pada, first, last).
fn parse(part: &str) -> Option<(&str, &str, u32, Option<u32>)> {
    let mut it = part.splitn(3, '.');
    let (a, p, rest) = (it.next()?, it.next()?, it.next()?);
    number(a)?;
    number(p)?;
    match rest.split_once('-') {
        Some((lo_s, hi_s)) => {
            let lo = number(lo_s)?;
            let mut hi = number(hi_s)?;
            if hi < lo {
                // "77-9" shares the leading digits of the low end.
                let lo_text = lo.to_string();
                let keep = lo_text.len().checked_sub(hi.to_string().len())?;
                hi = number(&format!("{}{hi}", &lo_text[..keep]))?;
            }
            Some((a, p, lo, Some(hi)))
        }
        None => Some((a, p, number(rest)?, None)),
    }
}

/// The sutras named by a rule id; empty for ids such as "lexical".
pub fn sutras(rule_id: &str) -> Vec<Sutra> {
    let mut out: Vec<Sutra> = Vec::new();
    let mut add = |reference: String, a: &str, p: &str, n: u32| {
        let id = format!("H{a}{p}{n:03}");
        if !out.iter().any(|s| s.id == id) {
            let url = format!("{SUTRA_BASE}{id}");
            out.push(Sutra { reference, id, url });
        }
    };
    for part in rule_id.split('+') {
        let part = part.trim();
        let Some((a, p, lo, hi)) = parse(part) else {
            continue;
        };
        match hi {
            None => add(part.to_string(), a, p, lo),
            // too long to be a real run
            Some(hi) if hi.saturating_sub(lo) > 24 => add(part.to_string(), a, p, lo),
            Some(hi) => {
                for n in lo..=hi {
                    add(format!("{a}.{p}.{n}"), a, p, n);
                }
            }
        }
    }
    out
}

/// Headword search in Sheth's Paia-sadda-mahannavo for a Devanagari form.
pub fn dictionary_links(devanagari: &str) -> Vec<DictLink> {
    let headword = devanagari.trim().trim_end_matches(VIRAMA);
    if headword.is_empty() {
        return Vec::new();
    }
    let mut encoded = String::new();
    for b in headword.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
            encoded.push(b as char);
        } else {
            encoded.push_str(&format!("%{b:02X}"));
        }
    }
    vec![DictLink {
        source: "sheth",
        label: "DSAL Sheth",
        title: format!(
            "Look up {headword} in Sheth\u{2019}s Pāia-sadda-mahaṇṇavo at DSAL (opens in a new tab)"
        ),
        url: format!("{SHETH}?qs={encoded}&searchhws=yes&matchtype=default"),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_and_compounds() {
        let ids: Vec<String> = sutras("8.2.77-79").into_iter().map(|s| s.id).collect();
        assert_eq!(ids, ["H82077", "H82078", "H82079"]);
        assert_eq!(sutras("8.1.177+8.1.231").len(), 2);
        assert_eq!(sutras("8.1.195+").len(), 1);
        assert!(sutras("ya-śruti").is_empty());
    }
}
