//! Change the `paths` lists in the text of `config.toml` and nothing else (comments, layout, unknown keys).

use std::collections::HashMap;

use anyhow::{anyhow, Result};
use toml_edit::{Array, DocumentMut, Item, RawString, Table, Value};

use crate::model::FilesConfig;

/// Return `text` with the `paths` list of every shell in `files` brought up to date.
/// Lists that already match are left as written.
pub fn update_paths(text: &str, files: &HashMap<String, FilesConfig>) -> Result<String> {
    let mut doc: DocumentMut = text.parse()?;
    let mut shells: Vec<_> = files.iter().collect();
    shells.sort_by_key(|(shell, _)| *shell);

    let sections = doc.entry("files").or_insert_with(|| {
        let mut t = Table::new();
        t.set_implicit(true);
        Item::Table(t)
    });
    let sections = sections
        .as_table_like_mut()
        .ok_or_else(|| anyhow!("`files` is not a table"))?;
    for (shell, wanted) in shells {
        if !sections.contains_key(shell) {
            sections.insert(shell, Item::Table(Table::new()));
        }
        let section = sections
            .get_mut(shell)
            .and_then(Item::as_table_like_mut)
            .ok_or_else(|| anyhow!("`files.{shell}` is not a table"))?;
        if !section.contains_key("paths") {
            section.insert("paths", Item::Value(Value::Array(Array::new())));
        }
        let paths = section
            .get_mut("paths")
            .and_then(Item::as_array_mut)
            .ok_or_else(|| anyhow!("`files.{shell}.paths` is not a list"))?;
        if !paths
            .iter()
            .map(Value::as_str)
            .eq(wanted.paths.iter().map(|p| Some(p.as_str())))
        {
            set_paths(paths, &wanted.paths);
        }
    }

    let edited = doc.to_string();
    // Never hand back text that would load as something else
    let check: crate::model::Config = toml::from_str(&edited)?;
    for (shell, wanted) in files {
        if check.files.get(shell).map(|f| &f.paths) != Some(&wanted.paths) {
            return Err(anyhow!("could not update `files.{shell}.paths`"));
        }
    }
    Ok(edited)
}

/// One path with the text that belongs to it.
struct PathItem {
    value: Value,
    /// Text between the end of the previous item's line and this path: a line break,
    /// comment lines, indentation. No line break when it shares a line with that item.
    above: String,
    /// Rest of the line after the path, such as ` # comment`.
    beside: String,
}

fn set_paths(array: &mut Array, wanted: &[String]) {
    let (head, mut items, mut tail) = split(array);
    let trailing_comma = array.trailing_comma();
    let multi_line = tail.contains('\n') || items.iter().any(|i| i.above.contains('\n'));
    let new_line = items
        .iter()
        .rev()
        .find_map(|i| i.above.rfind('\n').map(|at| i.above[at..].to_string()))
        .unwrap_or_else(|| "\n  ".to_string());
    let first_above = match items.first() {
        Some(first) => first.above.clone(),
        None => String::new(),
    };

    // Which old item each wanted path takes over
    let mut taken = vec![false; items.len()];
    let sources: Vec<Option<usize>> = wanted
        .iter()
        .map(|path| {
            let at = (0..items.len()).find(|&i| !taken[i] && items[i].value.as_str() == Some(path));
            if let Some(i) = at {
                taken[i] = true;
            }
            at
        })
        .collect();

    // Remove the others: their line goes, comment lines above it stay
    let mut previous = None; // last kept item before `i`
    for i in 0..items.len() {
        if taken[i] {
            previous = Some(i);
            continue;
        }
        let above = std::mem::take(&mut items[i].above);
        let beside = std::mem::take(&mut items[i].beside);
        let own_line = above.rfind('\n');
        let next = match items.get_mut(i + 1) {
            Some(item) => &mut item.above,
            None => &mut tail,
        };
        if i + 1 < taken.len() && !next.contains('\n') {
            *next = above; // the next path shared this line and now starts it
        } else if let Some(at) = own_line {
            next.insert_str(0, &above[..at]);
        } else if let Some(p) = previous {
            items[p].beside.push_str(&beside); // the comment is about the whole line
        }
    }
    let kept: Vec<usize> = (0..taken.len()).filter(|&i| taken[i]).collect();
    let old_previous = |i: usize| kept.iter().rev().find(|&&k| k < i).copied();

    let mut old: Vec<Option<PathItem>> = items.into_iter().map(Some).collect();
    let mut result: Vec<PathItem> = Vec::new();
    for (n, path) in wanted.iter().enumerate() {
        let mut item = match sources[n].and_then(|i| old[i].take()) {
            Some(item) => item,
            None => PathItem {
                value: Value::from(path.as_str()),
                above: String::new(),
                beside: String::new(),
            },
        };
        let same_neighbour = match (sources[n], n.checked_sub(1).map(|p| sources[p])) {
            (Some(i), Some(before)) => before.is_some() && before == old_previous(i),
            (Some(i), None) => old_previous(i).is_none(),
            (None, _) => false,
        };
        if !multi_line {
            item.above = if n == 0 {
                first_above.clone()
            } else {
                " ".to_string()
            };
        } else if !same_neighbour && !item.above.contains('\n') {
            item.above = new_line.clone();
        }
        result.push(item);
    }

    array.clear();
    let mut before = head; // text already due before the next path
    let count = result.len();
    for (n, item) in result.into_iter().enumerate() {
        let prefix = join(&before, &item.above, &new_line);
        before = item.beside;
        let suffix = if n + 1 == count && !trailing_comma {
            join(
                &std::mem::take(&mut before),
                &std::mem::take(&mut tail),
                "\n",
            )
        } else {
            String::new()
        };
        array.push_formatted(item.value.decorated(prefix, suffix));
    }
    array.set_trailing(join(&before, &tail, "\n"));
    array.set_trailing_comma(trailing_comma && count > 0);
}

/// Append `after` to `before`, on a new line when `before` ends in a comment.
fn join(before: &str, after: &str, line_break: &str) -> String {
    if before.contains('#') && !after.starts_with('\n') {
        format!("{before}{line_break}{}", after.trim_start())
    } else {
        format!("{before}{after}")
    }
}

/// Split the list into the comment beside `[`, the paths, and the text before `]`.
fn split(array: &Array) -> (String, Vec<PathItem>, String) {
    let text = |raw: Option<&RawString>| raw.and_then(RawString::as_str).unwrap_or("").to_string();
    // The rest of a line and what follows it; text without a line break is all "what follows"
    let cut = |gap: String| match gap.find('\n') {
        Some(at) => (gap[..at].trim_end().to_string(), gap[at..].to_string()),
        None => (String::new(), gap),
    };

    let mut items: Vec<PathItem> = Vec::new();
    let mut head = String::new();
    let mut gap = String::new(); // text since the previous path
    for value in array.iter() {
        gap.push_str(&text(value.decor().prefix()));
        let (beside, above) = cut(std::mem::take(&mut gap));
        match items.last_mut() {
            Some(previous) => previous.beside = beside,
            None => head = beside,
        }
        gap = text(value.decor().suffix());
        items.push(PathItem {
            value: value.clone(),
            above,
            beside: String::new(),
        });
    }
    gap.push_str(&text(Some(array.trailing())));
    let (beside, tail) = cut(gap);
    match items.last_mut() {
        Some(last) => last.beside = beside,
        None => head = beside,
    }
    (head, items, tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(text: &str, paths: &[&str]) -> String {
        let paths = paths.iter().map(|p| p.to_string()).collect();
        let files = HashMap::from([("bash".to_string(), FilesConfig { paths })]);
        update_paths(text, &files).unwrap()
    }

    fn list(body: &str) -> String {
        format!("# top\n[ui]\nlanguage = 'en' # lang\n\n[files.bash]\n# list\npaths = {body} # end\n\n[mine]\nx = 1\n")
    }

    const COMMENTED: &str =
        "[\n  # group\n  \"a\", # is a\n  'b',\n\n  # above c\n  \"c\", # is c\n  # last\n]";

    #[track_caller]
    fn check(before: &str, paths: &[&str], after: &str) {
        assert_eq!(set(&list(before), paths), list(after));
    }

    #[test]
    fn same_list_is_untouched() {
        check(COMMENTED, &["a", "b", "c"], COMMENTED);
        check("[ 'a','b' ,]", &["a", "b"], "[ 'a','b' ,]");
    }

    #[test]
    fn add_keeps_comments() {
        check(
            COMMENTED,
            &["a", "b", "c", "d"],
            "[\n  # group\n  \"a\", # is a\n  'b',\n\n  # above c\n  \"c\", # is c\n  \"d\",\n  # last\n]",
        );
        // No final comma
        check(
            "[\n    \"a\" # is a\n]",
            &["a", "b"],
            "[\n    \"a\", # is a\n    \"b\"\n]",
        );
        check(
            "[ # head\n  \"a\"\n]",
            &["a", "b"],
            "[ # head\n  \"a\",\n  \"b\"\n]",
        );
    }

    #[test]
    fn remove_takes_the_line_and_leaves_comment_lines() {
        check(
            COMMENTED,
            &["b", "c"],
            "[\n  # group\n  'b',\n\n  # above c\n  \"c\", # is c\n  # last\n]",
        );
        check(
            COMMENTED,
            &["a", "b"],
            "[\n  # group\n  \"a\", # is a\n  'b',\n\n  # above c\n  # last\n]",
        );
        check(COMMENTED, &[], "[\n  # group\n\n  # above c\n  # last\n]");
        check("[\n  \"a\",\n  \"b\" # is b\n]", &["a"], "[\n  \"a\"\n]");
    }

    #[test]
    fn reorder_moves_comments_with_the_path() {
        check(
            COMMENTED,
            &["b", "a", "c"],
            "[\n  'b',\n  # group\n  \"a\", # is a\n\n  # above c\n  \"c\", # is c\n  # last\n]",
        );
        check(
            "[\n  \"a\", # is a\n  \"b\" # is b\n]",
            &["b", "a"],
            "[\n  \"b\", # is b\n  \"a\" # is a\n]",
        );
    }

    #[test]
    fn one_line_lists_stay_on_one_line() {
        check("[\"a\", 'b']", &["a", "b", "c"], "[\"a\", 'b', \"c\"]");
        check("[\"a\", 'b']", &["b"], "['b']");
        check("[\"a\", 'b']", &["b", "a"], "['b', \"a\"]");
        check("[ \"a\", \"b\", ]", &["a"], "[ \"a\", ]");
        check("[\"a\"]", &[], "[]");
        check("[\"a\",]", &[], "[]");
        check("[]", &["a"], "[\"a\"]");
    }

    #[test]
    fn empty_multi_line_lists_accept_a_path() {
        check("[\n]", &["a"], "[\n  \"a\"\n]");
        check("[\n  # none\n]", &["a"], "[\n  \"a\"\n  # none\n]");
        check("[ # none\n]", &["a"], "[ # none\n  \"a\"\n]");
    }

    #[test]
    fn paths_sharing_a_line() {
        let shared = "[\n  \"a\", \"b\", # both\n  \"c\"]";
        check(shared, &["b", "c"], "[\n  \"b\", # both\n  \"c\"]");
        check(shared, &["a", "c"], "[\n  \"a\", # both\n  \"c\"]");
        check(
            shared,
            &["c", "a", "b"],
            "[\n  \"c\",\n  \"a\", \"b\" # both\n]",
        );
        check(shared, &["a", "b"], "[\n  \"a\", \"b\" # both\n]");
    }

    /// Every way to pick and order paths must load back as asked and lose no comment line.
    #[test]
    fn every_change_loads_back() {
        let bodies = [
            COMMENTED,
            "[ # head\n  \"a\", \"b\" # is b\n  , \"c\" # is c\n]",
            "[\"a\",\n \"b\", 'c'\n # last\n]",
            "[\n# group\n\"a\"\n,\n# x\n\n\"b\",\"c\",]",
            "[\"a\",\"b\",\"c\"]",
            "[\"a\", # is a\n\"b\", # is b\n\"c\"]",
        ];
        let names = ["a", "b", "c", "new", "a"];
        for body in bodies {
            let text = list(body);
            for code in 0..6usize.pow(4) {
                let picked: Vec<&str> = (0..4)
                    .filter_map(|n| names.get(code / 6usize.pow(n) % 6).copied())
                    .collect();
                // `set` fails when the result does not load as `picked`
                let after = set(&text, &picked);
                for line in body.lines().filter(|l| l.trim_start().starts_with('#')) {
                    assert!(after.contains(line.trim()), "{picked:?}\n{after}");
                }
            }
        }
    }

    #[test]
    fn new_shell_section_is_added() {
        let text = "# top\n[ui]\nlanguage = \"en\" # lang\n\n[files.zsh]\npaths = [\"z\"] # z\n\n[mine]\nx = 1\n";
        let after = set(text, &["a"]);
        assert!(after.contains("[files.bash]\npaths = [\"a\"]\n"), "{after}");
        assert_eq!(after.replace("\n[files.bash]\npaths = [\"a\"]\n", ""), text);
        for text in [
            "",
            "files = { zsh = { paths = ['z'] } }\n",
            "files.zsh.paths = ['z']\n[ui]\n",
        ] {
            set(text, &["a"]);
        }
    }

    #[test]
    fn unusable_text_is_an_error() {
        let files = HashMap::from([("bash".to_string(), FilesConfig { paths: vec![] })]);
        for text in [
            "not toml [",
            "files = 1",
            "[files]\nbash = 1",
            "[files.bash]\npaths = 1",
        ] {
            assert!(update_paths(text, &files).is_err(), "{text}");
        }
    }
}
