//! # Control Structure Detection
//!
//! Detects Bash control structure keywords for tracking nesting depth.
//!
//! ## Tracked Structures
//!
//! | Start Keywords | End Keywords |
//! |----------------|--------------|
//! | `if` | `fi` |
//! | `while` | `done` |
//! | `for` | `done` |
//! | `until` | `done` |
//! | `case` | `esac` |
//! | `select` | `done` |
//!
//! ## Usage
//!
//! ```rust,ignore
//! let (starts, ends) = count_control("if [ -f file ]; then");  // (1, 0)
//! let (starts, ends) = count_control("fi");  // (0, 1)
//! ```
//!
//! ## Integration
//!
//! The parser uses these functions to track nesting depth:
//! - Openings are added before closings are subtracted, so a block that opens and
//!   closes on one line leaves the depth unchanged
//! - Lines inside control structures are collected into a
//!   [`PendingBlock`](crate::parser::pending::PendingBlock)

const START_KEYWORDS: [&str; 6] = ["if", "while", "until", "for", "case", "select"];
const END_KEYWORDS: [&str; 3] = ["fi", "done", "esac"];
/// Words after which another command can start.
const PREFIX_KEYWORDS: [&str; 8] = ["then", "do", "else", "elif", "{", "}", "!", "time"];

/// Count the control structure openings and closings in a line.
///
/// A keyword counts only where a command can start: `echo done`, quoted text,
/// comments, `[[ … ]]` tests and `case` patterns such as `done)` do not.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(count_control("if [ -f file ]; then # all done"), (1, 0));
/// assert_eq!(count_control("if a; then b; fi"), (1, 1));
/// assert_eq!(count_control("echo done"), (0, 0));
/// ```
pub fn count_control(line: &str) -> (usize, usize) {
    let (mut starts, mut ends) = (0, 0);
    let mut word = String::new();
    let mut at_command = true;
    let mut in_test = false;
    let mut parens = 0usize;
    // Openings inside parentheses, not closed yet
    let mut starts_in_parens = 0usize;
    let mut prev = ' ';
    let mut chars = line.chars();

    loop {
        let next = chars.next();
        // End of line ends the last word like whitespace does
        let c = next.unwrap_or(' ');
        match c {
            '#' if prev.is_whitespace() || prev == ';' => {
                chars = "".chars();
                continue;
            }
            '\\' => {
                word.push(c);
                chars.next();
            }
            '\'' | '"' => {
                word.push(c);
                while let Some(quoted) = chars.next() {
                    if quoted == c {
                        break;
                    }
                    if quoted == '\\' && c == '"' {
                        chars.next();
                    }
                }
            }
            _ if c.is_whitespace() || ";&|()<>".contains(c) => {
                let finished = std::mem::take(&mut word);
                let word = finished.as_str();
                if in_test {
                    in_test = word != "]]";
                    at_command = false;
                } else if at_command && !word.is_empty() {
                    if START_KEYWORDS.contains(&word)
                        && (c.is_whitespace() || (c == '(' && word == "for"))
                    {
                        starts += 1;
                        starts_in_parens += usize::from(parens > 0);
                        at_command = !matches!(word, "for" | "case" | "select");
                    } else if END_KEYWORDS.contains(&word) {
                        // `done)` and `done|x)` are case patterns
                        let is_pattern =
                            (c == ')' && parens == 0) || (c == '|' && chars.as_str().contains(')'));
                        if !is_pattern {
                            ends += 1;
                            starts_in_parens = starts_in_parens.saturating_sub(1);
                        }
                    } else {
                        in_test = word == "[[";
                        at_command = PREFIX_KEYWORDS.contains(&word);
                    }
                }
                if !in_test {
                    match c {
                        ';' | '&' | '|' => at_command = true,
                        '(' => {
                            parens += 1;
                            // `x=(…)` is a list, `(…)` and `$(…)` hold commands
                            at_command = word.is_empty() || word.ends_with('$');
                        }
                        ')' => {
                            parens = parens.saturating_sub(1);
                            at_command = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => word.push(c),
        }
        if next.is_none() {
            // `x=$(if a; then` closes with `fi)`, which reads as a case pattern,
            // so a block left open inside parentheses is not tracked
            return (starts - starts_in_parens, ends);
        }
        prev = c;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_control_start_if() {
        assert_eq!(count_control("if [ -f file ]; then").0, 1);
        assert_eq!(count_control("if").0, 1);
    }

    #[test]
    fn test_count_control_start_loops() {
        assert_eq!(count_control("while true; do").0, 1);
        assert_eq!(count_control("for i in 1 2 3; do").0, 1);
        assert_eq!(count_control("until false; do").0, 1);
    }

    #[test]
    fn test_count_control_start_case() {
        assert_eq!(count_control("case $x in").0, 1);
    }

    #[test]
    fn test_count_control_start_none() {
        assert_eq!(count_control("echo hello").0, 0);
        assert_eq!(count_control("alias ll='ls -la'").0, 0);
    }

    #[test]
    fn test_count_control_end_fi() {
        assert_eq!(count_control("fi").1, 1);
        assert_eq!(count_control("fi;").1, 1);
    }

    #[test]
    fn test_count_control_end_done() {
        assert_eq!(count_control("done").1, 1);
        assert_eq!(count_control("done < file.txt").1, 1);
    }

    #[test]
    fn test_count_control_end_esac() {
        assert_eq!(count_control("esac").1, 1);
    }

    #[test]
    fn test_count_control_end_none() {
        assert_eq!(count_control("echo hello").1, 0);
        assert_eq!(count_control("export PATH=value").1, 0);
        assert_eq!(count_control("echo done").1, 0);
    }
}
