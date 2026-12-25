//! # Control Structure Detection (PowerShell)
//!
//! Detects PowerShell control structure keywords for tracking nesting depth.
//!
//! ## Tracked Structures
//!
//! | Start Keywords |
//! |----------------|
//! | `if` |
//! | `foreach` |
//! | `while` |
//! | `for` |
//! | `switch` |
//! | `try` |
//! | `do` |
//! | `else`, `elseif`, `catch`, `finally` at the start of a line |
//!
//! ## End Detection
//!
//! PowerShell control structures end with `}`. `} else {` closes one block and
//! opens the next, so it leaves the depth unchanged.
//!
//! ## Usage
//!
//! ```rust,ignore
//! let starts = count_control_start("if ($true) {");  // returns 1
//! let ends = count_control_end("}");  // returns 1
//! let ends = count_control_end("} else {");  // returns 0 (continuation)
//! ```

use crate::parser::builders::count_braces_outside_quotes;

/// Keywords that continue the block before them.
const CONTINUATIONS: [&str; 4] = ["else", "elseif", "catch", "finally"];

/// The lowercase word a line starts with.
fn first_word(line: &str) -> String {
    line.trim()
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// Check if a line continues the block before it (`else`, `elseif`, `catch`, `finally`).
pub fn is_continuation(line: &str) -> bool {
    CONTINUATIONS.contains(&first_word(line).as_str())
}

/// Check if a line begins with a control keyword.
pub fn is_control_line(line: &str) -> bool {
    is_continuation(line) || count_keywords(line.split(';').next().unwrap_or(line)) > 0
}

/// Count the control structures a line leaves open.
///
/// Matches: `if`, `foreach`, `while`, `for`, `switch`, `try`, `do` and the
/// continuations. A block that also closes on the line is not counted; one whose
/// `{` is on the next line is.
///
/// # Arguments
///
/// - `line`: The line to analyze (should be trimmed)
///
/// # Returns
///
/// Number of control structures opened and not closed on the line.
pub fn count_control_start(line: &str) -> usize {
    let keywords = count_keywords(line) + usize::from(is_continuation(line));
    if keywords == 0 {
        return 0;
    }
    let (open, close) = count_braces_outside_quotes(line);
    if open == 0 && close == 0 {
        return keywords; // `if (x)` with `{` on the next line
    }
    if open != close {
        return open.saturating_sub(close);
    }
    // Balanced: complete, unless the braces belong to the condition: `if (F @{ a = 1 })`
    let rest = line.rsplit('}').next().unwrap_or("").trim().to_lowercase();
    let is_complete = rest.is_empty()
        || rest.starts_with([';', '#'])
        || rest.starts_with("while")
        || rest.starts_with("until");
    if is_complete {
        0
    } else {
        keywords
    }
}

/// Count the control keywords that start a statement in a line.
fn count_keywords(line: &str) -> usize {
    let mut count = 0;
    let lower = line.to_lowercase();

    for part in lower.split(';') {
        let part = part.trim();
        let starts_control = part.starts_with("if ")
            || part.starts_with("if(")
            || part == "if"
            || part.starts_with("foreach ")
            || part.starts_with("foreach(")
            || part.starts_with("while ")
            || part.starts_with("while(")
            || part.starts_with("for ")
            || part.starts_with("for(")
            || part.starts_with("switch ")
            || part.starts_with("switch(")
            || part.starts_with("try ")
            || part == "try"
            || part.starts_with("try{")
            || part.starts_with("do ")
            || part.starts_with("do{")
            || part == "do";

        if starts_control {
            count += 1;
        }
    }
    count
}

/// Count the number of control structure closings in a line.
///
/// In PowerShell, control structures end with `}`; only closings without a
/// matching `{` on the same line count.
///
/// # Arguments
///
/// - `line`: The line to analyze (should be trimmed)
///
/// # Returns
///
/// Number of control structure endings found.
pub fn count_control_end(line: &str) -> usize {
    let trimmed = line.trim();
    let lower = trimmed.to_lowercase();

    // A lone closing brace ends a control structure
    if trimmed == "}" {
        return 1;
    }

    // `} while (...)` or `} until (...)` ends a do loop
    if (lower.contains("} while ")
        || lower.contains("}while ")
        || lower.contains("} until ")
        || lower.contains("}until "))
        && !lower.contains('{')
    {
        return 1;
    }

    if trimmed.ends_with('}') {
        let (open, close) = count_braces_outside_quotes(trimmed);
        return close.saturating_sub(open);
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_control_start_if() {
        assert_eq!(count_control_start("if ($true) {"), 1);
        assert_eq!(count_control_start("if($x)"), 1);
    }

    #[test]
    fn test_count_control_start_loops() {
        assert_eq!(count_control_start("foreach ($i in @(1,2,3)) {"), 1);
        assert_eq!(count_control_start("while ($true) {"), 1);
        assert_eq!(count_control_start("for ($i=0; $i -lt 10; $i++) {"), 1);
    }

    #[test]
    fn test_count_control_start_switch() {
        assert_eq!(count_control_start("switch ($x) {"), 1);
    }

    #[test]
    fn test_count_control_start_try() {
        assert_eq!(count_control_start("try {"), 1);
        assert_eq!(count_control_start("try{"), 1);
    }

    #[test]
    fn test_count_control_end_simple() {
        assert_eq!(count_control_end("}"), 1);
    }

    #[test]
    fn test_count_control_end_continuation() {
        assert_eq!(count_control_end("} else {"), 0);
        assert_eq!(count_control_end("} elseif ($x) {"), 0);
        assert_eq!(count_control_end("} catch {"), 0);
        assert_eq!(count_control_end("} finally {"), 0);
    }

    #[test]
    fn test_count_control_end_none() {
        assert_eq!(count_control_end("Write-Host 'hello'"), 0);
    }

    #[test]
    fn test_count_control_start_do() {
        assert_eq!(count_control_start("do {"), 1);
        assert_eq!(count_control_start("do{"), 1);
    }
}
