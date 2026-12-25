//! Text over several lines, and functions with any usual name, stay in one entry (audit M5).

use wenv::model::EntryType::{self, Alias, Code, EnvVar, Function, Source};
use wenv::parser::{BashParser, Parser};

/// Types, names and line ranges; also checks that the sample rebuilds byte for byte.
fn outline(content: &str) -> Vec<(EntryType, String, usize, usize)> {
    let entries = BashParser::new().parse(content).entries;
    let rebuilt: String = entries.iter().map(|e| format!("{}\n", e.value)).collect();
    assert_eq!(rebuilt, content, "sample must rebuild byte for byte");
    entries
        .into_iter()
        .map(|e| {
            let lines = (e.line_number.unwrap(), e.end_line.unwrap());
            (e.entry_type, e.name, lines.0, lines.1)
        })
        .collect()
}

/// `text` must be one entry, and the aliases around it entries of their own.
#[track_caller]
fn one_entry(text: &str, entry_type: EntryType, name: &str) {
    let n = text.lines().count();
    let name = match entry_type {
        Code if n == 1 => "L2".to_string(),
        Code => format!("L2-L{}", n + 1),
        _ => name.to_string(),
    };
    assert_eq!(
        outline(&format!("alias a0=1\n{text}\nalias z=1\n")),
        [
            (Alias, "a0".to_string(), 1, 1),
            (entry_type, name, 2, n + 1),
            (Alias, "z".to_string(), n + 2, n + 2)
        ],
        "{text}"
    );
}

#[test]
fn heredocs_stay_whole() {
    for text in [
        "cat <<EOF\nalias x=1\nexport Y=2\nEOF",
        "cat <<'EOF' > f # it's\nit's\nalias x=1\nEOF",
        "cat <<-EOF\n\talias x=1\n\tEOF",
        "cat <<A <<B\nalias x=1\nA\nalias y=1\nB",
        "cat <<EOF\nif you like\nEOF",
        "if a; then\ncat <<EOF\nfi\nalias x=1\nEOF\nfi",
    ] {
        one_entry(text, Code, "");
    }
    for body in ["}\nalias x=1", "{", "it's"] {
        one_entry(
            &format!("f() {{\ncat <<EOF\n{body}\nEOF\n}}"),
            Function,
            "f",
        );
    }
    one_entry("export A=$(cat <<EOF\nalias x=1\nEOF\n)", EnvVar, "A");
}

#[test]
fn quoted_text_stays_whole() {
    one_entry("export A=\"one\nalias x=1\ntwo\"", EnvVar, "A");
    one_entry("export A=$'it\\'s\nalias x=1'", EnvVar, "A");
    one_entry("export A='x\\\n'\"it's\n\"", EnvVar, "A");
    one_entry("alias a=\"one\nexport B=1\ntwo\"", Alias, "a");
    one_entry("alias a=\"one \\\"\nexport B=1\ntwo\"  # it's", Alias, "a");
    one_entry("alias a='it'\\''s\nmore'", Alias, "a");
    one_entry("echo \"one\nalias x=1\ntwo\"", Code, "");
    one_entry("echo 'one\nalias x=1\ntwo'", Code, "");
    one_entry("echo '\nif a; then\n'", Code, "");
    one_entry("f() {\necho \"\n}\n\"\nalias q=1\n}", Function, "f");
    one_entry("f() { echo \"\n}\"; }", Function, "f");
    one_entry("() { echo '\n'; }", Function, "(fL2-L3)");
}

#[test]
fn escaped_quotes_do_not_hide_a_brace() {
    one_entry("f() {\nk=\"${m//[\\\":]}\"\nalias x=1\n}", Function, "f");
}

#[test]
fn continued_lines_stay_whole() {
    one_entry("export A=one\\\ntwo", EnvVar, "A");
    one_entry("export A=\"one\\\nalias x=1\"", EnvVar, "A");
    one_entry("alias a=one\\\ntwo", Alias, "a");
    one_entry("source ~/dir/\\\nmore.sh", Source, "more");
    one_entry("run \\\nalias x=1", Code, "");
    one_entry("a || \\\nf() {\nalias x=1\n}", Code, "");
    one_entry("if a \\\n&& b; then\nalias x=1\nfi", Code, "");
}

#[test]
fn a_comment_above_joins_as_for_one_line() {
    assert_eq!(
        outline("# about\nexport A=\"\n\"\n\nalias z=1\n"),
        [
            (EnvVar, "A".to_string(), 1, 4),
            (Alias, "z".to_string(), 5, 5)
        ]
    );
    assert_eq!(
        outline("a || \\\n{\nalias x=1\n}\n\nalias z=1\n"),
        [
            (Code, "L1-L5".to_string(), 1, 5),
            (Alias, "z".to_string(), 6, 6)
        ]
    );
}

#[test]
fn lines_that_only_look_open_stand_alone() {
    for line in [
        "cat <<< word",
        "echo $((1<<2))",
        "((x = 1<<2))",
        "echo # it's",
        "echo \"$(echo \"it's\")\"",
        "echo \\\"",
        "echo $# ${#a} \"${b:-it's}\"",
        "echo 'never closed",
        "echo \"never closed",
        "cat <<EOF",
        "echo $(never closed \\' ",
    ] {
        let found = outline(&format!("{line}\n\nalias z=1\n"));
        // An open parenthesis is still followed by the parser, as before
        if !line.contains("$(never") {
            assert_eq!(
                found.last(),
                Some(&(Alias, "z".to_string(), 3, 3)),
                "{line}"
            );
        }
    }
    for line in [
        "export A=\"o\\\"ne\"",
        "export A='x\\'",
        "export A='x'\"it's\"",
    ] {
        assert_eq!(
            outline(&format!("{line}\nalias z=1\n")),
            [
                (EnvVar, "A".to_string(), 1, 1),
                (Alias, "z".to_string(), 2, 2)
            ],
            "{line}"
        );
    }
}

#[test]
fn function_names_with_punctuation() {
    for name in ["my-fn", "my.fn:a", "a+b", "@x", "_omz::help"] {
        for head in [
            format!("{name}() {{"),
            format!("{name}()\n{{"),
            format!("{name} () {{"),
            format!("function {name} {{"),
            format!("function {name}() {{"),
        ] {
            one_entry(
                &format!("{head}\nalias x=1\nexport Y=2\n}}"),
                Function,
                name,
            );
        }
        one_entry(&format!("{name}() {{ a; }}"), Function, name);
    }
}

#[test]
fn function_body_in_parentheses() {
    for name in ["f", "my-fn"] {
        one_entry(&format!("{name}() (\nalias x=1\n(b)\n)"), Function, name);
        one_entry(&format!("{name}() ( a; (b) )"), Function, name);
        let case = "case $1 in\nfunction) (g) ;;\nesac # )\ng() { a; }";
        one_entry(
            &format!("{name} () (\n{case}\nalias x=1\n)"),
            Function,
            name,
        );
    }
}

#[test]
fn one_line_aliases_with_joined_quotes() {
    for text in [
        r#"alias a="say \"hi\" x""#,
        r"alias a='it'\''s x'",
        "alias a=$'a b'",
        "alias -g a='x y'\"z w\" # it's",
    ] {
        one_entry(text, Alias, "a");
    }
    for text in [
        "alias c='x y' d='p q'",
        "alias e=\"a b\"; ls",
        "alias e=\"a b\";ls",
        "alias e='a b'&&ls",
        "alias e='a b'>f",
        "alias g=\"$(echo \"a b\")\"",
    ] {
        one_entry(text, Code, "");
    }
}

#[test]
fn top_level_brace_blocks_stay_whole() {
    for text in [
        "check && {\nalias d=1\n}",
        "{\nalias d=1\n}",
        "{\nf() {\nalias d=1\n}\n} always {\nexport Y=1\n}",
        "a || { b\nalias d=1 # }\necho '}'\n} > f",
    ] {
        one_entry(text, Code, "");
    }
    one_entry("if a; then {\nalias d=1\n}\nfi", Code, "");
    one_entry("{ a; b; }", Code, "");
}

#[test]
fn a_brace_that_never_closes_does_not_swallow_the_rest() {
    for line in ["{", "echo {", "check && {", "a || \\\n{"] {
        let n = line.lines().count();
        assert_eq!(
            outline(&format!("{line}\n\nalias d=1\nf() {{\na\n}}\n")),
            [
                (
                    Code,
                    if n == 1 { "L1-L2" } else { "L1-L3" }.to_string(),
                    1,
                    n + 1
                ),
                (Alias, "d".to_string(), n + 2, n + 2),
                (Function, "f".to_string(), n + 3, n + 5)
            ],
            "{line}"
        );
    }
}
