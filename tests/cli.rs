use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_skt-pkt"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).ok();
    child.wait_with_output().unwrap()
}

fn json_lines(out: &Output) -> Vec<serde_json::Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn batch_from_stdin_in_both_scripts() {
    let out = run(&["--json"], "dharma धर्म\n");
    assert!(out.status.success());
    let lines = json_lines(&out);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["forms"][0]["prakrit"], "dhamma");
    assert_eq!(lines[1]["sanskrit_iast"], "dharma");
    assert_eq!(lines[1]["forms"][0]["devanagari"], "धम्म");
}

#[test]
fn example_lexicon_ranks_forms() {
    let lex = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/lexicon.json");
    let out = run(&["--json", "--lexicon", lex, "nagara"], "");
    assert!(out.status.success());
    let first = &json_lines(&out)[0]["forms"][0];
    assert_eq!(first["prakrit"], "ṇayara");
    assert_eq!(first["evidence"], "attested_pair");
}

#[test]
fn exit_codes() {
    assert_eq!(run(&["123"], "").status.code(), Some(1));
    assert_eq!(run(&[], "").status.code(), Some(2));
    assert_eq!(
        run(&["--lexicon", "no-such-file", "deva"], "")
            .status
            .code(),
        Some(2)
    );
}
