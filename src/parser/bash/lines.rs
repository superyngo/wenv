//! # Joined Lines
//!
//! Joins the lines that belong to one statement before the parser looks at them:
//! text in quotes, `$(…)`, `${…}` and backticks, heredocs, function bodies in
//! parentheses, and lines ending in `\`.
//!
//! Braces, other parentheses and control keywords are not joined here; the parser counts
//! those over whole statements, using [`Statement::bare`].
//!
//! A quote or heredoc that never closes joins nothing: its first line stands alone and
//! scanning restarts on the next one, so a misread quote cannot swallow the file.

use std::borrow::Cow;
use std::collections::VecDeque;

/// One or more lines that belong together.
#[derive(Debug)]
pub struct Statement<'a> {
    /// The lines as written.
    pub text: Cow<'a, str>,
    /// `text` without heredoc bodies and line continuations.
    pub code: Cow<'a, str>,
    /// `code` for counting braces, parentheses and keywords: everything quoted, escaped,
    /// substituted or in a comment is replaced by `_`. A line left open is as written.
    pub bare: Cow<'a, str>,
    /// Number of lines.
    pub lines: usize,
}

/// Split `lines` into statements. Every line ends up in exactly one of them.
pub fn statements<'a>(lines: &[&'a str]) -> Vec<Statement<'a>> {
    let mut result = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let mut scanner = Scanner::default();
        let closed = lines[at..].iter().position(|line| {
            scanner.line(line);
            scanner.is_closed()
        });
        let count = closed.map_or(1, |last| last + 1);
        let line = Cow::Borrowed(lines[at]);
        result.push(Statement {
            text: match count {
                1 => line.clone(),
                _ => lines[at..at + count].join("\n").into(),
            },
            code: match count {
                1 => line.clone(),
                _ => scanner.code.into(),
            },
            bare: match closed {
                Some(_) => scanner.bare.into(),
                None => line,
            },
            lines: count,
        });
        at += count;
    }
    result
}

/// Whether `text` ends inside a single-quoted string.
pub fn ends_in_single_quote(text: &str) -> bool {
    let mut scanner = Scanner::default();
    text.split('\n').for_each(|line| scanner.line(line));
    scanner.open.last() == Some(&Open::Single)
}

/// Something that must close before the statement can end.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    /// `'…'`
    Single,
    /// `$'…'`
    Ansi,
    /// `"…"`
    Double,
    /// `` `…` ``
    Backtick,
    /// `${…}`; in double quotes, `'` is plain text in `${x:-it's}`
    Param { plain_single: bool },
    /// `$(…)` or `f() (…)`, with the parentheses and `case` blocks open inside it
    Command {
        parens: usize,
        cases: usize,
        arithmetic: bool,
    },
}

#[derive(Debug)]
struct Heredoc {
    end: String,
    strip_tabs: bool,
}

#[derive(Debug, Default)]
struct Scanner {
    open: Vec<Open>,
    heredocs: VecDeque<Heredoc>,
    /// The next line is heredoc text.
    in_heredoc: bool,
    /// The last line ended in `\`.
    continued: bool,
    /// Inside `((…))` outside any substitution, where `<<` is a shift.
    arithmetic: bool,
    /// Current word, to notice `case` and `esac` inside `$(…)`.
    word: String,
    code: String,
    bare: String,
}

impl Scanner {
    fn is_closed(&self) -> bool {
        self.open.is_empty() && self.heredocs.is_empty() && !self.continued
    }

    fn line(&mut self, line: &str) {
        if self.in_heredoc {
            if let Some(heredoc) = self.heredocs.front() {
                let text = if heredoc.strip_tabs {
                    line.trim_start_matches('\t')
                } else {
                    line
                };
                if text == heredoc.end {
                    self.heredocs.pop_front();
                    self.in_heredoc = !self.heredocs.is_empty();
                }
            }
            return;
        }
        if !self.code.is_empty() && !self.continued {
            self.code.push('\n');
            self.bare
                .push(if self.open.is_empty() { '\n' } else { '_' });
        }
        self.continued = false;

        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let outside = self.open.is_empty();
            let used = self.step(&chars, i);
            let end = (i + used).min(chars.len());
            // One plain character outside everything keeps its meaning for the counters
            let plain = outside && self.open.is_empty() && used == 1;
            for &c in &chars[i..end] {
                self.code.push(c);
                self.bare.push(if plain { c } else { '_' });
            }
            if self.continued {
                self.code.pop();
                self.bare.pop();
            }
            i = end;
        }
        self.end_word();

        let in_text = matches!(
            self.open.last(),
            Some(Open::Single | Open::Ansi | Open::Double | Open::Param { .. })
        );
        self.in_heredoc = !self.heredocs.is_empty() && !self.continued && !in_text;
    }

    /// Read what starts at `chars[i]` and return how many characters it takes.
    fn step(&mut self, chars: &[char], i: usize) -> usize {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let top = self.open.last().copied();

        if top == Some(Open::Single) {
            if c == '\'' {
                self.open.pop();
            }
            return 1;
        }
        if c == '\\' {
            self.continued = next.is_none() && top != Some(Open::Ansi);
            self.word.push(c);
            return 2;
        }
        if top == Some(Open::Ansi) {
            if c == '\'' {
                self.open.pop();
            }
            return 1;
        }

        let in_double = top == Some(Open::Double);
        match (c, next) {
            ('"', _) if in_double => {
                self.open.pop();
                return 1;
            }
            ('`', _) => {
                match self.open.iter().rposition(|o| *o == Open::Backtick) {
                    Some(at) => self.open.truncate(at),
                    None => self.open.push(Open::Backtick),
                }
                return 1;
            }
            ('$', Some('(')) => {
                self.end_word();
                self.open.push(Open::Command {
                    parens: 0,
                    cases: 0,
                    arithmetic: chars.get(i + 2) == Some(&'('),
                });
                return 2;
            }
            ('$', Some('{')) => {
                let in_double =
                    in_double || matches!(top, Some(Open::Param { plain_single: true }));
                self.open.push(Open::Param {
                    plain_single: in_double && !has_pattern(&chars[i + 2..]),
                });
                return 2;
            }
            _ if in_double => return 1,
            ('"', _) => {
                self.word.push(c);
                self.open.push(Open::Double);
                return 1;
            }
            _ => {}
        }

        if let Some(Open::Param { plain_single }) = top {
            match (c, next) {
                // Zsh nests braces: `${x:-%F{green}}`
                ('{', _) => self.open.push(Open::Param { plain_single }),
                ('}', _) => {
                    self.open.pop();
                }
                ('$', Some('\'')) if !plain_single => {
                    self.open.push(Open::Ansi);
                    return 2;
                }
                ('\'', _) if !plain_single => self.open.push(Open::Single),
                _ => {}
            }
            return 1;
        }

        let arithmetic = match top {
            Some(Open::Command { arithmetic, .. }) => arithmetic,
            _ => self.arithmetic,
        };
        match (c, next) {
            ('$', Some('\'')) => {
                self.word.push(c);
                self.open.push(Open::Ansi);
                return 2;
            }
            ('\'', _) => {
                self.word.push(c);
                self.open.push(Open::Single);
                return 1;
            }
            ('#', _) if self.word.is_empty() && (i == 0 || is_comment_start(chars[i - 1])) => {
                return chars.len() - i;
            }
            ('<', Some('<')) if !arithmetic => {
                self.end_word();
                return if chars.get(i + 2) == Some(&'<') {
                    3
                } else {
                    self.heredoc(chars, i)
                };
            }
            _ => {}
        }

        if c.is_whitespace() || ";&|()<>".contains(c) {
            self.end_word();
        } else {
            self.word.push(c);
        }
        match self.open.last_mut() {
            Some(Open::Command { parens, cases, .. }) => match c {
                '(' => *parens += 1,
                ')' if *parens > 0 => *parens -= 1,
                // `a)` in a `case` block is a pattern
                ')' if *cases == 0 => {
                    self.open.pop();
                }
                _ => {}
            },
            Some(_) => {}
            // A function body in parentheses: `f() ( … )`
            None if c == '(' && self.code.trim_end().ends_with("()") => {
                self.open.push(Open::Command {
                    parens: 0,
                    cases: 0,
                    arithmetic: next == Some('('),
                });
            }
            None => match (c, next) {
                ('(', Some('(')) => self.arithmetic = true,
                (')', Some(')')) => self.arithmetic = false,
                _ => {}
            },
        }
        1
    }

    /// Finish the current word; inside `$(…)`, follow `case` and `esac`.
    fn end_word(&mut self) {
        if let Some(Open::Command { cases, .. }) = self.open.last_mut() {
            match self.word.as_str() {
                "case" => *cases += 1,
                "esac" => *cases = cases.saturating_sub(1),
                _ => {}
            }
        }
        self.word.clear();
    }

    /// Read `<<`, an optional `-` and the end word; returns how many characters they take.
    fn heredoc(&mut self, chars: &[char], start: usize) -> usize {
        let mut i = start + 2;
        let strip_tabs = chars.get(i) == Some(&'-');
        i += usize::from(strip_tabs);
        while matches!(chars.get(i), Some(' ' | '\t')) {
            i += 1;
        }
        let word_start = i;
        let mut end = String::new();
        let mut quote = None;
        while let Some(&c) = chars.get(i) {
            match (quote, c) {
                (Some(q), _) if c == q => quote = None,
                (Some(_), _) => end.push(c),
                (None, '\'' | '"') => quote = Some(c),
                (None, '\\') => {
                    i += 1;
                    end.extend(chars.get(i));
                }
                (None, _) if c.is_whitespace() || ";&|()<>`".contains(c) => break,
                (None, _) => end.push(c),
            }
            i += 1;
        }
        if i > word_start && quote.is_none() {
            self.heredocs.push_back(Heredoc { end, strip_tabs });
        }
        i - start
    }
}

fn is_comment_start(before: char) -> bool {
    before.is_whitespace() || before == ';'
}

/// Whether `${…}` takes a pattern (`${x#…}`, `${x%…}`, `${x/…}`, `${x^…}`, `${x,…}`),
/// where `'` quotes even in double quotes. `rest` starts after `${`.
fn has_pattern(rest: &[char]) -> bool {
    let mut chars = rest.iter().copied().peekable();
    chars.next_if_eq(&'!');
    // A name, or one special parameter such as `@`
    if chars
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
    {
        while chars
            .next_if(|c| c.is_alphanumeric() || *c == '_')
            .is_some()
        {}
    }
    if chars.next_if_eq(&'[').is_some() {
        chars.by_ref().find(|c| *c == ']');
    }
    chars.next().is_some_and(|c| "#%/^,".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Number of lines in each statement.
    fn sizes(text: &str) -> Vec<usize> {
        let lines: Vec<&str> = text.split('\n').collect();
        let found = statements(&lines);
        let rebuilt: Vec<&str> = found.iter().map(|s| s.text.as_ref()).collect();
        assert_eq!(rebuilt.join("\n"), text);
        found.iter().map(|s| s.lines).collect()
    }

    #[test]
    fn open_text_joins_until_it_closes() {
        for text in [
            "a 'x\ny'",
            "a \"x\ny\"",
            "a $'x\\'\ny'",
            "a `x\ny`",
            "a $(x\ny)",
            "a ${x:-\ny}",
            "a \\\nb",
            "a \"x \\\ny\"",
            "a \"$(b \"\n\")\"",
            "a \"$(b \"it's\"\n)\"",
            "a \"${x:-it's}\n\"",
            "a \"${x//'\"'/}\n\"",
            "a $(case x in\na) b;; esac)",
            "a $(b # it's )\n)",
            "a 'it'\\''s\nmore'",
        ] {
            assert_eq!(sizes(&format!("{text}\nz")), [2, 1], "{text}");
        }
    }

    #[test]
    fn heredocs_join_through_their_end_word() {
        for text in [
            "a <<E\nit's {\nE",
            "a <<-E\nb\n\tE",
            "a << 'E F'\nb\nE F",
            "a <<\"E\" | b # it's\nb\nE",
            "a <<\\E\n E\nE",
            "a <<E \\\n| b\nE",
            "a $(b <<E\nE\n)",
        ] {
            assert_eq!(sizes(&format!("{text}\nz")), [3, 1], "{text}");
        }
        assert_eq!(sizes("a <<E <<F\nF\nE\nE\nF\nz"), [5, 1]);
    }

    #[test]
    fn closed_lines_stand_alone() {
        for text in [
            "a <<< 'x'",
            "a $((1<<2))",
            "((x = 1<<2))",
            "a # it's",
            "a ${x:-%F{green}} \"${x:-%{b%}}\"",
            "a ${#x} $#",
            "a \"$(b \"it's\")\"",
            "a \\\\",
            "a \\' b",
            "'a\\'",
            "a \"it's\"",
            "# a \\",
        ] {
            assert_eq!(sizes(&format!("{text}\nz\n2")), [1, 1, 1], "{text}");
        }
    }

    #[test]
    fn what_never_closes_joins_nothing() {
        for text in ["a 'x", "a \"x", "a <<E", "a $(b", "a ${b", "a `b"] {
            assert_eq!(sizes(&format!("{text}\ny \\\nb\nz")), [1, 2, 1], "{text}");
        }
        assert_eq!(sizes("a\nb \\"), [1, 1]);
    }

    #[test]
    fn bare_hides_text_from_the_counters() {
        let found = statements(&["f() { a \"{", "\" $(b {) \\{ <<E # {", "}", "E"]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, "f() { a \"{\n\" $(b {) \\{ <<E # {");
        assert_eq!(found[0].bare.matches(['{', '}']).count(), 1);

        let found = statements(&["a ${x:-%F{green}} \\} '}' {"]);
        assert_eq!(found[0].bare.matches(['{', '}']).count(), 1);
    }
}
