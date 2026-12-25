//! nami's language: `system laptop { packages { firefox } }`. A file
//! becomes the [`Value`] the same thing in YAML would.
//! What each word is: README.md.
//!
//! One rule: a line is a name, with a value or a block after it when it takes one. Whether a
//! block is a set (`packages`) or settings is the word's to say, never a guess from what's in it.
//! An import becomes the address nami reads that package by today.

use serde_yaml::value::{Tag, TaggedValue};
use serde_yaml::{Mapping, Value};

/// What's wrong in a file: where, and what to do about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mistake {
    /// 1-based.
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub hint: Option<String>,
}

impl std::fmt::Display for Mistake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for Mistake {}

const KINDS: [&str; 4] = ["system", "user", "package", "test"];
/// Words whose block is a set of names. (`tools` is one under a file, [`set`].)
const SETS: [&str; 9] = ["packages", "exclude", "services", "requires", "setuid", "patches", "cargo-flags", "cmake-flags", "go-flags"];
/// Words with another name in YAML.
const YAML: [(&str, &str); 5] = [("exclude", "without"), ("environment", "env"), ("requires", "deps"), ("authentication", "login"), ("build-environment", "build-env")];
/// YAML's names, for whoever writes one here.
const WAS: [(&str, &str); 7] = [("without", "exclude"), ("env", "environment"), ("deps", "requires"), ("build-deps", "requires"), ("runtime-deps", "requires"), ("login", "authentication"), ("build-env", "build-environment")];

/// Whether `text` is in the language: what it says first is one of its blocks or an import.
/// (In YAML a key ends in `:`, so `system laptop {` is never the start of any.)
pub fn is(text: &str) -> bool {
    let first = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("//")).unwrap_or_default();
    let mut words = first.split_whitespace();
    match (words.next(), words.next()) {
        (Some("from"), Some(_)) => words.next() == Some("import"),
        (Some(k), Some(title)) => KINDS.contains(&k) && !title.starts_with(':') && first.ends_with(['{', '}', '"', '`']),
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Word(String),
    Text(String),
    Mark(char),
    End,
    Eof,
}

fn mistake(line: usize, message: impl Into<String>) -> Mistake {
    Mistake { line, column: 1, message: message.into(), hint: None }
}

fn hinted(line: usize, message: impl Into<String>, hint: impl Into<String>) -> Mistake {
    Mistake { hint: Some(hint.into()), ..mistake(line, message) }
}

fn tokens(src: &str) -> Result<Vec<(Token, usize)>, Mistake> {
    let rows: Vec<&str> = src.split('\n').collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < rows.len() {
        let (row, line) = (rows[at].trim_end_matches('\r'), at + 1);
        at += 1;
        let mut rest = row.trim_start();
        while !rest.is_empty() && !rest.starts_with("//") {
            let c = rest.chars().next().unwrap_or_default();
            match c {
                '{' | '}' | '[' | ']' => {
                    out.push((Token::Mark(c), line));
                    rest = &rest[1..];
                }
                '"' => {
                    let (text, used) = quoted(rest, line)?;
                    out.push((Token::Text(text), line));
                    rest = &rest[used..];
                }
                // Text of several lines, up to a backtick on a line of its own, indented as that is.
                '`' if rest.trim_end() == "`" => {
                    let end = (at..rows.len()).find(|&i| rows[i].trim() == "`").ok_or_else(|| hinted(line, "this text is never closed", "End it with a ` on a line of its own."))?;
                    let pad = &rows[end][..rows[end].len() - rows[end].trim_start().len()];
                    let mut text = String::new();
                    for (i, r) in rows[at..end].iter().enumerate() {
                        let r = r.trim_end_matches('\r');
                        match r.strip_prefix(pad) {
                            Some(r) => text.push_str(r),
                            None if r.trim().is_empty() => {}
                            None => return Err(hinted(at + i + 1, "this line starts left of the ` that ends its text", "Indent it as far as that `.")),
                        }
                        text.push('\n');
                    }
                    out.push((Token::Text(text), line));
                    (at, rest) = (end + 1, "");
                }
                '`' => {
                    let end = rest[1..].find('`').ok_or_else(|| hinted(line, "this ` is never closed on its line", "Text of several lines starts after a ` that ends its line."))?;
                    out.push((Token::Text(rest[1..=end].to_string()), line));
                    rest = &rest[end + 2..];
                }
                _ => {
                    let end = rest.find(|c: char| c.is_whitespace() || "{}[]\"`".contains(c)).unwrap_or(rest.len());
                    out.push((Token::Word(rest[..end].to_string()), line));
                    rest = &rest[end..];
                }
            }
            rest = rest.trim_start();
        }
        out.push((Token::End, line));
    }
    out.push((Token::Eof, rows.len()));
    Ok(out)
}

/// The text of a `"..."` at the start of `s`, and how much of it that was.
fn quoted(s: &str, line: usize) -> Result<(String, usize), Mistake> {
    let mut out = String::new();
    let mut chars = s.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, i + 1)),
            '\\' => match chars.next().map(|(_, c)| c) {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('e') => out.push('\u{1b}'),
                Some(c @ ('"' | '\\')) => out.push(c),
                Some('u') => {
                    let hex: String = chars.by_ref().map(|(_, c)| c).skip_while(|c| *c == '{').take_while(|c| *c != '}').collect();
                    out.push(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).ok_or_else(|| mistake(line, format!("\\u{{{hex}}} is no character")))?);
                }
                Some(c) => return Err(hinted(line, format!("\\{c} means nothing in \"...\""), "Text in `...` is taken as it is.")),
                None => break,
            },
            c => out.push(c),
        }
    }
    Err(hinted(line, "this \" is never closed on its line", "Text of several lines goes between backticks."))
}

/// What's written, before its word says what it is.
#[derive(Debug, Clone)]
enum Node {
    Word(String),
    Text(String),
    Tagged(String, String),
    Rows(Vec<Row>),
    List(Vec<Node>),
}

#[derive(Debug, Clone)]
struct Row {
    name: Node,
    values: Vec<Node>,
    line: usize,
}

struct Reader {
    tokens: Vec<(Token, usize)>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> &Token {
        &self.tokens[self.at.min(self.tokens.len() - 1)].0
    }
    fn next(&mut self) -> (Token, usize) {
        let t = self.tokens[self.at.min(self.tokens.len() - 1)].clone();
        self.at += 1;
        t
    }
    fn skip(&mut self) {
        while *self.peek() == Token::End {
            self.at += 1;
        }
    }
    fn value(&mut self) -> Result<Node, Mistake> {
        let (t, line) = self.next();
        Ok(match t {
            Token::Text(s) => Node::Text(s),
            Token::Word(w) if w == "secret" || w == "gvariant" => match self.peek().clone() {
                Token::Text(s) => {
                    self.at += 1;
                    Node::Tagged(w, s)
                }
                _ => Node::Word(w),
            },
            Token::Word(w) => Node::Word(w),
            Token::Mark('{') => Node::Rows(self.rows(line)?),
            Token::Mark('[') => Node::List(self.list(line)?),
            _ => return Err(mistake(line, "a value is missing here")),
        })
    }
    fn rows(&mut self, opened: usize) -> Result<Vec<Row>, Mistake> {
        let mut out = Vec::new();
        loop {
            self.skip();
            let (t, line) = self.next();
            let name = match t {
                Token::Mark('}') => return Ok(out),
                Token::Eof => return Err(mistake(opened, "this { is never closed")),
                Token::Word(w) => Node::Word(w),
                Token::Text(s) => Node::Text(s),
                Token::Mark(c) => return Err(mistake(line, format!("{c} where a name should start the line"))),
                Token::End => continue,
            };
            let mut values = Vec::new();
            while !matches!(self.peek(), Token::End | Token::Eof | Token::Mark('}')) {
                values.push(self.value()?);
                if values.len() > 2 || matches!(values.last(), Some(Node::Rows(_))) {
                    break;
                }
            }
            if values.len() > 2 || !matches!(self.peek(), Token::End | Token::Eof | Token::Mark('}')) {
                return Err(hinted(line, "one thing to a line", "Several names go in { }, one to a line."));
            }
            out.push(Row { name, values, line });
        }
    }
    fn list(&mut self, opened: usize) -> Result<Vec<Node>, Mistake> {
        let mut out = Vec::new();
        loop {
            self.skip();
            match self.peek() {
                Token::Mark(']') => {
                    self.at += 1;
                    return Ok(out);
                }
                Token::Eof => return Err(mistake(opened, "this [ is never closed")),
                _ => out.push(self.value()?),
            }
        }
    }
}

/// What the file imports: the name it has here, the address nami reads it by, and its line.
struct Import {
    here: String,
    address: String,
    line: usize,
}

fn import(r: &mut Reader, line: usize) -> Result<Vec<Import>, Mistake> {
    let Token::Word(source) = r.next().0 else { return Err(mistake(line, "from needs a folder or an address")) };
    let address = |name: &str| match source.split_once('/').or(Some((source.as_str(), ""))) {
        _ if source == "." || source == ".." || source.starts_with("./") || source.starts_with("../") => Some(format!("{}/{name}", source.trim_end_matches('/'))),
        Some(("github.com", repo)) if repo.split('/').count() == 2 && repo.split('/').all(|p| !p.is_empty()) => Some(format!("github:{repo}/packages/{name}")),
        _ => None,
    };
    if address("x").is_none() {
        return Err(hinted(line, format!("{source} isn't somewhere nami imports from"), "A folder is written ./desktops, and a repository github.com/owner/name."));
    }
    if r.next().0 != Token::Word("import".into()) {
        return Err(mistake(line, format!("from {source} needs import, and the names")));
    }
    let many = *r.peek() == Token::Mark('{');
    r.at += usize::from(many);
    let mut out = Vec::new();
    loop {
        if many {
            r.skip();
        }
        let (t, at) = r.next();
        let name = match t {
            Token::Mark('}') if many => return Ok(out),
            Token::Word(w) if w == "*" => return Err(hinted(at, "import takes names, not everything", "Write the ones this file uses.")),
            Token::Word(w) => w,
            _ => return Err(mistake(at, "import needs the names it brings")),
        };
        let mut here = name.clone();
        if *r.peek() == Token::Word("as".into()) {
            r.at += 1;
            let Token::Word(w) = r.next().0 else { return Err(mistake(at, format!("{name} as what?"))) };
            here = w;
        }
        out.push(Import { here, address: address(&name).unwrap_or_default(), line: at });
        if !many {
            return Ok(out);
        }
    }
}

/// A number or a yes/no when it's written as one; else the word. (`version` and a package's never are.)
fn plain(w: &str) -> Value {
    match w {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        "none" => Value::Null,
        _ => {
            let digits = w.strip_prefix('-').unwrap_or(w);
            let whole = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && (digits == "0" || !digits.starts_with('0'));
            let decimal = digits.split_once('.').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()));
            match (whole, decimal) {
                (true, _) => w.parse::<i64>().map(Value::from).unwrap_or_else(|_| w.into()),
                (_, true) => w.parse::<f64>().map(Value::from).unwrap_or_else(|_| w.into()),
                _ => w.into(),
            }
        }
    }
}

fn data(n: &Node) -> Result<Value, Mistake> {
    Ok(match n {
        Node::Word(w) => plain(w),
        Node::Text(s) => Value::String(s.clone()),
        Node::Tagged(t, s) => Value::Tagged(Box::new(TaggedValue { tag: Tag::new(t.clone()), value: Value::String(s.clone()) })),
        Node::List(l) => Value::Sequence(l.iter().map(data).collect::<Result<_, _>>()?),
        Node::Rows(rows) => settings(rows, &|_, n, _| data(n))?,
    })
}

fn text(n: &Node) -> Option<&str> {
    match n {
        Node::Word(s) | Node::Text(s) => Some(s),
        _ => None,
    }
}

type Reads<'a> = &'a dyn Fn(&str, &Node, usize) -> Result<Value, Mistake>;

/// A block of settings: each line a name and its value, none twice.
fn settings(rows: &[Row], read: Reads) -> Result<Value, Mistake> {
    let mut out = Mapping::new();
    let mut lines = std::collections::HashMap::new();
    for r in rows {
        let name = text(&r.name).unwrap_or_default();
        let value = match r.values.as_slice() {
            [] => return Err(mistake(r.line, format!("{name} has no value"))),
            [v] => read(name, v, r.line)?,
            _ => return Err(hinted(r.line, format!("{name} takes one value"), "Several go in { }, one to a line.")),
        };
        if let Some(first) = lines.insert(name.to_string(), r.line) {
            return Err(hinted(r.line, format!("{name} is given twice, first on line {first}"), "Keep one."));
        }
        out.insert(name.into(), value);
    }
    Ok(Value::Mapping(out))
}

/// A set: names, one to a line, each once; one with a version or a setup of its own is a `name: that`.
fn set(word: &str, n: &Node, line: usize) -> Result<Value, Mistake> {
    let rows = match n {
        Node::Rows(rows) => rows.clone(),
        Node::Word(_) | Node::Text(_) => vec![Row { name: n.clone(), values: Vec::new(), line }],
        _ => return Err(hinted(line, format!("{word} takes names"), format!("{word} {{ ... }}, one to a line."))),
    };
    let mut out = Vec::new();
    let mut had = std::collections::HashSet::new();
    for r in &rows {
        let name = text(&r.name).unwrap_or_default();
        if name == "true" || name == "false" {
            return Err(mistake(r.line, format!("{word} takes names, and {name} is a yes or no")));
        }
        // (Flags may well come twice: they're text.)
        if matches!(r.name, Node::Word(_)) && !had.insert(name.to_string()) {
            return Err(hinted(r.line, format!("{name} is in {word} twice"), "Keep one."));
        }
        out.push(match r.values.as_slice() {
            [] => name.into(),
            // A version is what's written: 3.10 is no 3.1.
            [Node::Word(v)] => Value::Mapping([(name.into(), Value::from(v.as_str()))].into_iter().collect()),
            [v] => Value::Mapping([(name.into(), data(v)?)].into_iter().collect()),
            _ => return Err(mistake(r.line, "one thing to a line")),
        });
    }
    Ok(Value::Sequence(out))
}

fn word(kind: &str, name: &str, n: &Node, line: usize) -> Result<Value, Mistake> {
    if let Some((_, now)) = WAS.iter().find(|(was, _)| *was == name) {
        return Err(hinted(line, format!("{name} is YAML's word"), format!("Here it's {now}.")));
    }
    if SETS.contains(&name) {
        return set(name, n, line);
    }
    match (name, n) {
        ("version", Node::Word(v)) => Ok(v.as_str().into()),
        ("source", Node::Word(s)) if kind == "package" => {
            let key = if s.starts_with("./") || s.starts_with("../") { "path" } else { "url" };
            Ok(Value::Mapping([(key.into(), Value::from(s.as_str()))].into_iter().collect()))
        }
        // Each variable is text, whatever it looks like.
        ("environment" | "aliases", Node::Rows(rows)) => settings(rows, &|k, n, l| match n {
            Node::Text(_) | Node::Tagged(..) => data(n),
            _ => Err(hinted(l, format!("{k} needs text"), format!("Put it in quotes: {k} \"{}\"", text(n).unwrap_or("...")))),
        }),
        ("files", Node::Rows(rows)) => settings(rows, &|_, n, _| match n {
            Node::Rows(of) => settings(of, &|k, n, l| match (k, n) {
                ("tools" | "packages", _) => set(k, n, l),
                // (An octal number, never the number 755.)
                ("mode", Node::Word(m)) => Ok(m.as_str().into()),
                _ => data(n),
            }),
            _ => data(n),
        }),
        _ => data(n),
    }
}

/// The file as the value its YAML would be.
pub fn from_str(src: &str) -> Result<Value, Mistake> {
    let mut r = Reader { tokens: tokens(src)?, at: 0 };
    let mut imports: Vec<Import> = Vec::new();
    let mut out: Option<(String, Mapping)> = None;
    loop {
        r.skip();
        let (t, line) = r.next();
        let kind = match t {
            Token::Eof => break,
            Token::Word(w) if w == "from" => {
                for i in import(&mut r, line)? {
                    if imports.iter().any(|o| o.here == i.here) {
                        return Err(hinted(i.line, format!("{} is imported twice", i.here), "Give one another name: import ... as ..."));
                    }
                    imports.push(i);
                }
                continue;
            }
            Token::Word(w) if KINDS.contains(&w.as_str()) => w,
            Token::Word(w) => return Err(hinted(line, format!("{w}: a file has blocks named system, user, package or test"), "Each starts as `package hello {`.")),
            _ => return Err(mistake(line, "a block starts with system, user, package or test")),
        };
        let title = match r.next().0 {
            Token::Word(s) | Token::Text(s) => s,
            _ => return Err(mistake(line, format!("{kind} needs a name"))),
        };
        // (nami reads one computer, person or package from a file; the checks have a file of their own.)
        if let Some((k, _)) = out.as_ref().filter(|(k, _)| *k != kind || kind != "test") {
            return Err(hinted(line, format!("this file has a {k} already"), format!("Put this {kind} in a file of its own.")));
        }
        let to = &mut out.get_or_insert_with(|| (kind.clone(), Mapping::new())).1;
        if kind == "test" {
            if to.contains_key(title.as_str()) {
                return Err(mistake(line, format!("there's a test {title:?} already")));
            }
            let check = match r.value()? {
                Node::Text(expect) => Value::Mapping([("run".into(), Value::from(title.as_str())), ("expect".into(), expect.into())].into_iter().collect()),
                Node::Rows(rows) => {
                    let Value::Mapping(m) = settings(&rows, &|_, n, _| data(n))? else { unreachable!() };
                    m.into_iter().map(|(k, v)| (if k == "command" { "run".into() } else { k }, v)).collect::<Mapping>().into()
                }
                _ => return Err(mistake(line, "a test is a command and the text it has to say")),
            };
            to.insert(title.into(), check);
            continue;
        }
        let Node::Rows(rows) = r.value()? else { return Err(mistake(line, format!("{kind} {title} needs a {{ on its line"))) };
        for row in &rows {
            if let ("test" | "provides", 2) = (text(&row.name).unwrap_or_default(), row.values.len()) {
                return Err(hinted(row.line, format!("nami doesn't read {} in a {kind} yet", text(&row.name).unwrap_or_default()), "Tests go in a checks.nami next to it."));
            }
        }
        let Value::Mapping(body) = settings(&rows, &|name, n, line| word(&kind, name, n, line))? else { unreachable!() };
        // Its title: the computer's name, or a built package's. (One that only sets things up has its folder's.)
        if kind == "system" {
            to.insert("hostname".into(), title.into());
        } else if kind == "package" && ["source", "install", "build", "patches", "version", "requires"].iter().any(|k| body.contains_key(*k)) {
            to.insert("name".into(), title.into());
        }
        for (k, v) in body {
            let k = k.as_str().unwrap_or_default().to_string();
            to.insert(YAML.iter().find(|(here, _)| *here == k).map_or(k.as_str(), |(_, y)| y).into(), v);
        }
        one_list(to);
    }
    let (_, mut body) = out.unwrap_or_default();
    bring(&mut body, &imports)?;
    Ok(Value::Mapping(body))
}

/// A nami file's text, in either language, as what's wanted of it.
pub fn read<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, serde_yaml::Error> {
    if !is(text) {
        return serde_yaml::from_str(text);
    }
    serde_yaml::from_value(from_str(text).map_err(|m| <serde_yaml::Error as serde::de::Error>::custom(m))?)
}

/// What a package made ready elsewhere requires, it may also open as it runs, and that can't be
/// seen in it: it finds all of it.
fn one_list(package: &mut Mapping) {
    const READY: &str = "autoPatchelfHook";
    let Some(Value::Sequence(all)) = package.get("deps") else { return };
    if all.iter().any(|d| d == READY) {
        let runs: Vec<Value> = all.iter().filter(|d| *d != READY).cloned().collect();
        package.insert("runtime-deps".into(), runs.into());
    }
}

/// Imported names, wherever packages are listed, as the addresses they stand for.
fn bring(body: &mut Mapping, imports: &[Import]) -> Result<(), Mistake> {
    let mut used = std::collections::HashSet::new();
    let mut is = |name: &str| imports.iter().find(|i| i.here == name).map(|i| (used.insert(i.here.clone()), i.address.clone()).1);
    for list in ["packages", "without", "deps"] {
        let Some(Value::Sequence(l)) = body.get_mut(list) else { continue };
        for x in l {
            match x {
                Value::String(s) => {
                    if let Some(a) = is(s) {
                        *s = a;
                    }
                }
                Value::Mapping(m) => {
                    let named = m.iter().next().and_then(|(k, v)| Some((is(k.as_str()?)?, v.clone())));
                    if let Some((a, v)) = named {
                        *m = [(a.into(), v)].into_iter().collect();
                    }
                }
                _ => {}
            }
        }
    }
    match imports.iter().find(|i| !used.contains(&i.here)) {
        Some(i) => Err(hinted(i.line, format!("{} is imported and never used", i.here), "List it under packages, or take the import out.")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yaml(s: &str) -> Value {
        serde_yaml::from_str(s).unwrap()
    }
    fn wrong(s: &str) -> (usize, String) {
        let m = from_str(s).unwrap_err();
        (m.line, m.message)
    }

    #[test]
    fn a_computer_is_the_value_its_yaml_is() {
        let here = r#"
// Ada's laptop.
from ./desktops import hyprland-desktop
from github.com/shiolabs/nami-packages import {
	miniflux
	atuin as history
}

system laptop {
	timezone Europe/Copenhagen
	packages {
		firefox
		python3 3.10
		hyprland-desktop
		miniflux
		history
		git {
			~/.gitconfig {
				user { name "Ada Lovelace" }
			}
		}
	}
	exclude printing
	environment {
		LEVEL "010"
	}
	files {
		/etc/hello {
			mode 0755
			content `
				#!/bin/sh

				  echo "`hostname`"
				`
		}
		/etc/list.json { sizes [1 2.5 "3"] }
	}
}
"#;
        assert!(is(here));
        let there = "hostname: laptop\ntimezone: Europe/Copenhagen\npackages:\n  - firefox\n  - python3: \"3.10\"\n  - ./desktops/hyprland-desktop\n  - github:shiolabs/nami-packages/packages/miniflux\n  - github:shiolabs/nami-packages/packages/atuin\n  - git:\n      ~/.gitconfig:\n        user:\n          name: Ada Lovelace\nwithout:\n  - printing\nenv:\n  LEVEL: \"010\"\nfiles:\n  /etc/hello:\n    mode: \"0755\"\n    content: |\n      #!/bin/sh\n\n        echo \"`hostname`\"\n  /etc/list.json:\n    sizes: [1, 2.5, \"3\"]\n";
        assert_eq!(from_str(here).unwrap(), yaml(there));
    }

    #[test]
    fn a_package_has_one_list_of_what_it_requires() {
        let p = from_str("package bat-bin {\n\tversion 0.27\n\tsource https://example.org/bat.tar.gz\n\trequires {\n\t\tautoPatchelfHook\n\t\tlibgcc.lib\n\t}\n}\n").unwrap();
        assert_eq!(p, yaml("name: bat-bin\nversion: \"0.27\"\nsource:\n  url: https://example.org/bat.tar.gz\ndeps:\n  - autoPatchelfHook\n  - libgcc.lib\nruntime-deps:\n  - libgcc.lib\n"));
        let p = from_str("package tool {\n\tsource ./src\n\trequires zlib\n}\n").unwrap();
        assert_eq!(p, yaml("name: tool\nsource:\n  path: ./src\ndeps:\n  - zlib\n"));
        // One that only sets things up is named by its folder, as in YAML.
        assert_eq!(from_str("package look {\n\tpackages git\n}\n").unwrap(), yaml("packages:\n  - git\n"));
    }

    #[test]
    fn a_folder_above_is_one_too() {
        let p = |s: &str| from_str(&format!("from {s} import vpn\nuser a {{\n\tpackages vpn\n}}\n"));
        for (from, at) in [("..", "../vpn"), (".", "./vpn"), ("../shared/", "../shared/vpn")] {
            assert_eq!(p(from).unwrap(), yaml(&format!("packages:\n  - {at}\n")));
        }
        assert!(p("shared").is_err() && p("github.com/ada").is_err() && p("https://github.com/a/b").is_err());
    }

    #[test]
    fn checks_are_tests() {
        let t = from_str("test `rg --version` \"ripgrep\"\ntest \"it runs\" {\n\tcommand `systemctl is-active x`\n\texpect  \"^active\"\n}\n").unwrap();
        assert_eq!(t, yaml("rg --version:\n  run: rg --version\n  expect: ripgrep\nit runs:\n  run: systemctl is-active x\n  expect: ^active\n"));
    }

    #[test]
    fn mistakes_are_on_their_line() {
        assert_eq!(wrong("system x {\n\tpackages {\n\t\tgit\n\t\tgit\n\t}\n}\n"), (4, "git is in packages twice".into()));
        assert_eq!(wrong("system x {\n\ttimezone UTC\n\ttimezone UTC\n}\n"), (3, "timezone is given twice, first on line 2".into()));
        assert_eq!(wrong("system x {\n\tpackages git vim emacs\n}\n"), (2, "one thing to a line".into()));
        assert_eq!(wrong("system x {\n\tpackages {\n\t\tgit\n"), (2, "this { is never closed".into()));
        assert_eq!(wrong("user a {\n\tenvironment {\n\t\tLEVEL 010\n\t}\n}\n"), (3, "LEVEL needs text".into()));
        assert_eq!(wrong("user a {\n\tenv { A \"b\" }\n}\n"), (2, "env is YAML's word".into()));
        assert_eq!(wrong("from ./d import vpn\nuser a {\n\tpackages git\n}\n"), (1, "vpn is imported and never used".into()));
        assert_eq!(wrong("from ./d import *\nuser a { }\n"), (1, "import takes names, not everything".into()));
        assert_eq!(wrong("user a {\n\tpackages {\n\t\tgit\n\t}\n}\nuser b { }\n"), (6, "this file has a user already".into()));
    }

    #[test]
    fn yaml_is_never_taken_for_it() {
        for y in ["packages:\n  - git\n", "system: x\n", "# system laptop {\npackages: []\n", "", "name: package\n", "test: \"a\"\n", "\"test it\":\n  run: x\n"] {
            assert!(!is(y), "{y:?}");
        }
        for l in ["system laptop {\n", "// hi\n\nuser ada { }\n", "from ./x import y\n", "test `a` \"b\"\n"] {
            assert!(is(l), "{l:?}");
        }
    }

    #[test]
    fn the_examples_read() {
        for f in [include_str!("../examples/laptop.nami"), include_str!("../examples/ripgrep.nami"), include_str!("../examples/desktops/hyprland-desktop/package.nami"), include_str!("../examples/checks.nami")] {
            assert!(is(f));
            from_str(f).unwrap();
        }
    }
}
