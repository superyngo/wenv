use wenv::model::EntryType;
use wenv::parser::{Parser, PowerShellParser};

#[test]
fn test_powershell_heredoc_integration() {
    let content = r#"# Test file
$env:EDITOR = "code"

$env:PATH = @"
C:\Program Files\bin
D:\tools
"@

$env:SHELL = "pwsh"

Set-Alias ll Get-ChildItem
"#;

    let parser = PowerShellParser::new();
    let result = parser.parse(content);

    // Check env vars
    let envs: Vec<_> = result
        .entries
        .iter()
        .filter(|e| e.entry_type == EntryType::EnvVar)
        .collect();

    assert_eq!(envs.len(), 3, "Should parse 3 environment variables");

    // Verify single-line env var (comment merged into it)
    let editor = envs.iter().find(|e| e.name == "EDITOR").unwrap();
    assert!(editor.value.starts_with("# Test file"));
    assert!(editor.value.contains("$env:EDITOR = \"code\""));
    assert_eq!(editor.line_number, Some(1));
    assert_eq!(editor.end_line, Some(3)); // Absorbs trailing blank line

    // Verify multi-line env var
    let path = envs.iter().find(|e| e.name == "PATH").unwrap();
    // Value contains complete syntax including heredoc markers
    assert!(path.value.contains("$env:PATH = @\""));
    assert!(path.value.contains("C:\\Program Files\\bin"));
    assert!(path.value.contains("D:\\tools"));
    assert!(path.end_line.is_some(), "Multi-line should have end_line");

    // Verify alias still works
    let aliases: Vec<_> = result
        .entries
        .iter()
        .filter(|e| e.entry_type == EntryType::Alias)
        .collect();

    assert_eq!(aliases.len(), 1);
    assert_eq!(aliases[0].name, "ll");
}
