use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use skt_pkt_translator::{lexicon::Lexicon, translate, Options, Translation};

/// Derive Prakrit forms of Sanskrit words by Hemacandra's rules.
///
/// Words may be IAST or Devanagari. With no WORD, whitespace-separated words
/// are read from standard input.
///
/// Exit status: 0 success, 1 some input gave no form, 2 usage or file error.
#[derive(Parser)]
#[command(name = "skt-pkt", version, verbatim_doc_comment)]
struct Cli {
    /// Sanskrit words
    words: Vec<String>,

    /// JSON output, one object per word per line
    #[arg(long)]
    json: bool,

    /// Show the rules applied to each form, with sutra links
    #[arg(short, long)]
    trace: bool,

    /// Include extra variant rules (more candidates)
    #[arg(short = 'x', long)]
    variants: bool,

    /// Also offer forms with k softened to g
    #[arg(short = 'k', long)]
    soften_k: bool,

    /// JSON lexicon used to rank forms
    #[arg(short, long, value_name = "PATH")]
    lexicon: Option<PathBuf>,

    /// Print at most N forms per word
    #[arg(short = 'n', long, value_name = "N")]
    limit: Option<usize>,
}

fn human(out: &mut impl Write, t: &Translation, trace: bool, ranked: bool) -> io::Result<()> {
    write!(out, "{} {}", t.sanskrit_iast, t.sanskrit_devanagari)?;
    if let Some(ending) = t.vibhakti_stripped {
        write!(out, "  (stem {}, ending -{ending} removed)", t.stem)?;
    }
    if t.from_exception {
        write!(out, "  [listed exception]")?;
    }
    writeln!(out)?;
    for (i, f) in t.forms.iter().enumerate() {
        write!(out, "{:>3}. {}  {}", i + 1, f.prakrit, f.devanagari)?;
        write!(out, "  {:.3}", f.confidence)?;
        if ranked {
            write!(out, "  {}", f.evidence)?;
        }
        writeln!(out)?;
        if trace {
            for step in &f.rules {
                write!(out, "       {}", step.id)?;
                if !step.desc.is_empty() {
                    write!(out, "  {}", step.desc)?;
                }
                writeln!(out)?;
                for s in &step.sutras {
                    writeln!(out, "         {} {}", s.reference, s.url)?;
                }
            }
            for d in &f.dictionaries {
                writeln!(out, "       {}: {}", d.label, d.url)?;
            }
        }
    }
    for a in &t.attested_not_derived {
        writeln!(
            out,
            "  in lexicon, not derived by rule: {}  {}",
            a.prakrit, a.devanagari
        )?;
    }
    Ok(())
}

fn run(cli: &Cli) -> Result<bool, String> {
    let lex = match &cli.lexicon {
        Some(path) => Lexicon::load(path)?,
        None => Lexicon::default(),
    };
    let opts = Options {
        soften_k: cli.soften_k,
        variants: cli.variants,
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut complete = true;
    let mut seen = 0usize;

    let mut one = |word: &str| -> Result<(), String> {
        seen += 1;
        let mut t = match translate(word, &lex, opts) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("skt-pkt: {e}");
                complete = false;
                return Ok(());
            }
        };
        complete &= !t.forms.is_empty();
        if t.forms.is_empty() {
            eprintln!("skt-pkt: no form derived for '{}'", t.input);
        }
        if let Some(n) = cli.limit {
            t.forms.truncate(n);
        }
        let written = if cli.json {
            serde_json::to_writer(&mut out, &t)
                .map_err(io::Error::from)
                .and_then(|()| writeln!(out))
        } else {
            (if seen > 1 { writeln!(out) } else { Ok(()) })
                .and_then(|()| human(&mut out, &t, cli.trace, cli.lexicon.is_some()))
        };
        written.map_err(|e| format!("cannot write output: {e}"))
    };

    if cli.words.is_empty() {
        for line in io::stdin().lock().lines() {
            let line = line.map_err(|e| format!("cannot read input: {e}"))?;
            for word in line.trim_start_matches('\u{feff}').split_whitespace() {
                one(word)?;
            }
        }
    } else {
        for word in &cli.words {
            one(word)?;
        }
    }
    out.flush()
        .map_err(|e| format!("cannot write output: {e}"))?;
    if seen == 0 {
        return Err("no words given".into());
    }
    Ok(complete)
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("skt-pkt: {e}");
            ExitCode::from(2)
        }
    }
}
