# skt-pkt-translator

A command line tool that derives Prakrit forms of Sanskrit words using the
phonological rules of Hemacandra's *Siddhahemaśabdānuśāsana* (adhyāya 8,
pādas 1 and 2). Every form comes with the sūtras that produced it.

It works on one word at a time and applies sound rules. It does not translate
sentences, and it does not analyse grammar beyond stripping a few common case
endings. Many of Hemacandra's rules are optional, so one word usually gives
several candidates, and not all of them are attested.

No dictionary is included. You can supply your own to rank the candidates.

## Install

You need a Rust toolchain.

```sh
cargo install --path .
```

This installs the `skt-pkt` binary. To build without installing, run
`cargo build --release` and use `target/release/skt-pkt`.

## Use

Words can be IAST or Devanagari. Each result is shown in both.

```console
$ skt-pkt dharma
dharma धर्म  [listed exception]
  1. dhamma  धम्म  0.570
```

The number is a confidence score, explained under [Ranking](#ranking).

`--trace` (`-t`) shows the rules applied to each form, with links to the sūtra
text and a headword search in Sheth's *Pāia-sadda-mahaṇṇavo*:

```console
$ skt-pkt -t -n 2 rāja
rāja राज
  1. rāja  राज  0.400
       DSAL Sheth: https://dsal.uchicago.edu/cgi-bin/app/sheth_query.py?qs=%E0%A4%B0%E0%A4%BE%E0%A4%9C&searchhws=yes&matchtype=default
  2. rāya  राय  0.400
       8.1.224  j → y intervocalic (bahulam)
         8.1.224 https://grammar.theprakritblog.com/sutra.html?id=H81224
       DSAL Sheth: https://dsal.uchicago.edu/cgi-bin/app/sheth_query.py?qs=%E0%A4%B0%E0%A4%BE%E0%A4%AF&searchhws=yes&matchtype=default
```

With no words on the command line, `skt-pkt` reads them from standard input,
separated by spaces or newlines.

```sh
skt-pkt --json < words.txt > forms.jsonl
```

| Option | Meaning |
| --- | --- |
| `--json` | one JSON object per word per line |
| `-t`, `--trace` | rules and links for each form |
| `-x`, `--variants` | extra rules: optional aspirate change, intervocalic voicing, more cluster outcomes. Gives many more candidates |
| `-k`, `--soften-k` | also offer forms with k changed to g |
| `-l`, `--lexicon PATH` | rank with your own lexicon |
| `-n`, `--limit N` | print at most N forms per word |

Exit status is 0 on success, 1 if some input produced no form, and 2 for a
usage or file error. Input is limited to 200 characters per word.

## Ranking

Without a lexicon, forms are scored by the length of their derivation: shorter
derivations first, ties in rule order.

With `--lexicon`, attested forms move to the top. The file is JSON:

```json
{
  "meta": { "sources": "invented example, not a real dictionary" },
  "skt2pkt": {
    "nagara": ["ṇayara"]
  },
  "attested": ["ṇayara", "deva"]
}
```

`skt2pkt` maps a Sanskrit headword to the Prakrit forms recorded for it.
`attested` lists Prakrit words known to exist. Both use IAST. `meta` is copied
into the JSON output as it is. The example above is in
`examples/lexicon.json`:

```console
$ skt-pkt -l examples/lexicon.json -n 3 nagara
nagara नगर
  1. ṇayara  णयर  0.970  attested_pair
  2. nayara  नयर  0.880  attested_pair_variant
  3. nagara  नगर  0.400  derived
```

| Evidence | Meaning | Confidence |
| --- | --- | --- |
| `attested_pair` | recorded for this headword | 0.97 |
| `attested_pair_variant` | the same, allowing for spelling variation | 0.88 |
| `attested_word` | a known Prakrit word, not tied to this headword | 0.72 |
| `attested_word_variant` | the same, allowing for spelling variation | 0.66 |
| `derived` | rules only | 0.40, or 0.60 for a listed exception, less 0.015 per step after the first |

Spelling variation covers anusvāra against a homorganic nasal, ï and ü against
i and u, and n against ṇ, ṅ and ñ. If the lexicon records a form that the rules
did not produce, it is listed separately.

## Known limitations

- The vowels ï and ü are skipped by the rule tokenizer. This affects
  Devanagari input with two vowels in hiatus, and a few listed exceptions that
  contain these letters.
- Case ending removal is a simple suffix match and can strip something that is
  part of the stem. The output says when it has done so.
- Compounds are not split.

## As a library

```rust
use skt_pkt_translator::{lexicon::Lexicon, translate, Options};

let result = translate("rāja", &Lexicon::default(), Options::default()).unwrap();
for form in &result.forms {
    println!("{}", form.prakrit);
}
```

## Licence

MIT. See [LICENSE](LICENSE).

You are free to use and modify this software, including commercially, provided
you keep the copyright and licence notice. A credit line such as this is
enough:

> Uses skt-pkt-translator by Vyom A. Shah, https://github.com/svyoma

Script conversion follows the conventions of
[Aksharamukha](https://github.com/virtualvinodh/aksharamukha) by Vinodh
Rajan. Sūtra links point to grammar.theprakritblog.com, and dictionary links to
the Digital South Asia Library.
