//! A comment joined to plain code is Code of its own; it does not run into the next entry (B22).

use wenv::model::EntryType::{self, Alias, Code, EnvVar, Function, Source};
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

const BASH: &[(EntryType, &str)] = &[
    (Alias, "alias a='1'"),
    (Alias, "alias a='1\n2'"),
    (EnvVar, "export B=2"),
    (Source, "source ~/x"),
    (Function, "f() { x; }"),
    (Function, "f() {\n  x\n}"),
    (Code, "plugins=(\n  git\n)"),
];

const PWSH: &[(EntryType, &str)] = &[
    (Alias, "Set-Alias a b"),
    (EnvVar, "$env:B = '2'"),
    (Source, ". ./x.ps1"),
    (Function, "function f { x }"),
    (Function, "function f {\n  x\n}"),
];

fn check(parser: &dyn Parser, samples: &[(EntryType, &str)], code: &str) {
    for (kind, entry) in samples {
        let len = entry.lines().count();
        assert_eq!(
            outline(parser, &format!("# c\n{code}\n{entry}\n")),
            [(Code, 1, 2), (*kind, 3, 2 + len)],
            "{entry}"
        );
        // A lone comment still belongs to the entry below it
        assert_eq!(
            outline(parser, &format!("# c\n{entry}\n")),
            [(*kind, 1, 1 + len)],
            "{entry}"
        );
    }
}

#[test]
fn bash_comment_and_code_do_not_join_the_next_entry() {
    check(&BashParser::new(), BASH, "eval x");
}

#[test]
fn pwsh_comment_and_code_do_not_join_the_next_entry() {
    check(&PowerShellParser::new(), PWSH, "Write-Host x");
}

#[test]
fn multi_line_block_below_code_is_the_same_with_and_without_a_comment() {
    // Bash joins plain code to the block below it
    let bash = BashParser::new();
    let block = "eval x\nif a; then\n  b\nfi\n";
    assert_eq!(outline(&bash, block), [(Code, 1, 4)]);
    assert_eq!(outline(&bash, &format!("# c\n{block}")), [(Code, 1, 5)]);

    // PowerShell joins only a lone comment
    let pwsh = PowerShellParser::new();
    let block = "if (a) {\n  b\n}\n";
    assert_eq!(outline(&pwsh, &format!("# c\n{block}")), [(Code, 1, 4)]);
    assert_eq!(
        outline(&pwsh, &format!("x\n{block}")),
        [(Code, 1, 1), (Code, 2, 4)]
    );
    assert_eq!(
        outline(&pwsh, &format!("# c\nx\n{block}")),
        [(Code, 1, 2), (Code, 3, 5)]
    );
}
