//! One-line control blocks end on their own line, and multi-line ones stay whole (audit H7).

use wenv::model::EntryType::{self, Alias, Code, EnvVar, Function};
use wenv::parser::{BashParser, Parser, PowerShellParser};

/// Entry types with their line ranges; also checks that the sample rebuilds byte for byte.
fn outline(parser: &dyn Parser, content: &str) -> Vec<(EntryType, usize, usize)> {
    let entries = parser.parse(content).entries;
    let rebuilt: String = entries.iter().map(|e| format!("{}\n", e.value)).collect();
    assert_eq!(rebuilt, content, "sample must rebuild byte for byte");
    entries
        .iter()
        .map(|e| (e.entry_type, e.line_number.unwrap(), e.end_line.unwrap()))
        .collect()
}

fn bash(content: &str) -> Vec<(EntryType, usize, usize)> {
    outline(&BashParser::new(), content)
}

fn pwsh(content: &str) -> Vec<(EntryType, usize, usize)> {
    outline(&PowerShellParser::new(), content)
}

#[test]
fn bash_one_line_blocks_end_on_their_line() {
    for line in [
        "if [ -f x ]; then . x; fi",
        "if a; then b; fi; if c; then d; fi",
        "if a; then if b; then c; fi; fi",
        "for f in *; do if a; then b; fi; done",
        "for ((i=0; i<3; i++)); do echo $i; done",
        "while read l; do echo $l; done < f",
        "case $x in a) b ;; done) c ;; esac",
        "if a; then echo done; fi # if only",
        "if a; then (b) fi",
        "x=$(if a; then b; fi)",
        "for((i=0; i<3; i++)); do echo $i; done",
        "if a; then echo \"it's; if\"; fi",
    ] {
        assert_eq!(
            bash(&format!("{line}\nalias a='1'\nexport B=2\n")),
            [(Code, 1, 1), (Alias, 2, 2), (EnvVar, 3, 3)],
            "{line}"
        );
    }
}

#[test]
fn bash_multi_line_blocks_stay_whole() {
    for block in [
        "if a; then # all done\n  alias x='1'\nfi",
        "while x; do echo done\n  alias x='1'\ndone",
        "if a; then if b; then\n  c\n fi\n alias x='1'\nfi",
        "for i in 1; do\n if a; then\n  alias x='1'\n fi; done",
        "if a; then\n  if b; then c; fi\n  alias x='1'\nfi",
        "case $1 in\n done) alias x='1' ;;\n start|done) b ;;\n done|if) c ;;\nesac",
        "if [[ $a =~ ^(if|done) ]]; then\n  alias x='1'\nfi",
        "if a; then\n  arr=(if done)\n  alias x='1'\nfi",
        "if a; then\n  b\nfi; if c; then\n  alias x='1'\nfi",
    ] {
        let n = block.lines().count();
        assert_eq!(
            bash(&format!("{block}\nalias a='1'\n")),
            [(Code, 1, n), (Alias, n + 1, n + 1)],
            "{block}"
        );
    }
}

#[test]
fn bash_block_left_open_in_parentheses_does_not_swallow_the_rest() {
    let content = "x=$(if a; then\n  b\nfi)\nalias a='1'\n";
    assert_eq!(bash(content).last(), Some(&(Alias, 4, 4)));

    // jq inside a multi-line string
    let content = "f='\n  select(a) |\n  (if b then c else d end)\n'\nalias a='1'\n";
    assert_eq!(bash(content).last(), Some(&(Alias, 5, 5)));
}

#[test]
fn bash_function_opening_with_a_block_stays_a_function() {
    assert_eq!(
        bash("f() { if a; then\n  b\n fi\n}\nalias a='1'\n"),
        [(Function, 1, 4), (Alias, 5, 5)]
    );
    assert_eq!(
        bash("f() { if a; then b; fi; }\nalias a='1'\n"),
        [(Function, 1, 1), (Alias, 2, 2)]
    );
}

#[test]
fn one_line_block_follows_the_code_merging_rules() {
    assert_eq!(
        bash("# why\nif a; then b; fi\neval x\nalias a='1'\n"),
        [(Code, 1, 3), (Alias, 4, 4)]
    );
}

#[test]
fn pwsh_one_line_blocks_end_on_their_line() {
    for line in [
        "if (Test-Path x) { . x }",
        "if (x) { y } else { z }",
        "do { x } while ($y)",
        "try { x } catch { y }",
        "foreach ($i in 1, 2) { if ($i) { x } }",
        "if (x) { $f = { y } } # note",
        "if (x) { y; if (z) { w } }",
        "if ($a -match '{') { y }",
    ] {
        assert_eq!(
            pwsh(&format!("{line}\nSet-Alias a b\n")),
            [(Code, 1, 1), (Alias, 2, 2)],
            "{line}"
        );
    }
}

#[test]
fn pwsh_multi_line_blocks_stay_whole() {
    for block in [
        "if (x) { y }\nelse {\n  Set-Alias x y\n}",
        "if (x) { y }\nelse { z }",
        "if (x) { y }\n\nelse { z }",
        "try { x }\ncatch {\n  Set-Alias x y\n}\nfinally { z }",
        "if (x) {\n  y\n}\nelse {\n  Set-Alias x y\n}",
        "if (x) {\n  y\n} else { z }",
        "if (x)\n{\n  Set-Alias x y\n}",
        "if (Test @{ a = 1 })\n{\n  Set-Alias x y\n}",
        "foreach ($i in 1) {\n  if (x) { y }\n  Set-Alias x y\n}",
        "foreach ($i in 1) {\n  if (x) {\n  }\n  else {\n  }\n  Set-Alias x y\n}",
    ] {
        let n = block.lines().count();
        assert_eq!(
            pwsh(&format!("{block}\nSet-Alias a b\n")),
            [(Code, 1, n), (Alias, n + 1, n + 1)],
            "{block}"
        );
    }
}
