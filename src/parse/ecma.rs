//! The built-in TypeScript and JavaScript parser: oxc reads the file into its ESTree form; each
//! named part is found by its path within the file, and hashed over its
//! tree less what Prettier changes.
//!
//! The parts and their text are read from the ESTree form, a shape shared with other tools, not
//! from oxc's own types, so that an upgrade of oxc changes the text only where the ESTree form
//! changes; the digest test in `tests/parse.rs` holds the text fixed across upgrades.

use oxc_allocator::Allocator;
use oxc_parser::{ParseOptions, Parser};
use oxc_span::SourceType;
use serde_json::{Map, Value};

use super::{Part, PartKind};

/// Why a TypeScript or JavaScript file gives no parts.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("line {line}: {message}")]
pub struct EcmaError {
    /// The line of the error (1-based).
    pub line: usize,
    /// What oxc says.
    pub message: String,
}

/// The grammar a file is read with, from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dialect {
    /// TypeScript (`ts`, and any extension oxc does not know).
    Ts,
    /// TypeScript with JSX (`tsx`).
    Tsx,
    /// TypeScript, an ES module (`mts`).
    Mts,
    /// TypeScript, a CommonJS script (`cts`).
    Cts,
    /// JavaScript with JSX (`js`).
    Js,
    /// JavaScript with JSX (`jsx`).
    Jsx,
    /// JavaScript, an ES module (`mjs`).
    Mjs,
    /// JavaScript, a CommonJS script (`cjs`).
    Cjs,
}

impl Dialect {
    /// The dialect of an extension; TypeScript for one oxc does not know.
    pub fn of_ext(ext: &str) -> Dialect {
        match ext {
            "tsx" => Dialect::Tsx,
            "mts" => Dialect::Mts,
            "cts" => Dialect::Cts,
            "js" => Dialect::Js,
            "jsx" => Dialect::Jsx,
            "mjs" => Dialect::Mjs,
            "cjs" => Dialect::Cjs,
            _ => Dialect::Ts,
        }
    }

    /// The extension it is named by.
    pub fn name(self) -> &'static str {
        match self {
            Dialect::Ts => "ts",
            Dialect::Tsx => "tsx",
            Dialect::Mts => "mts",
            Dialect::Cts => "cts",
            Dialect::Js => "js",
            Dialect::Jsx => "jsx",
            Dialect::Mjs => "mjs",
            Dialect::Cjs => "cjs",
        }
    }

    /// As oxc reads the extension, with JSX in every JavaScript file.
    fn source_type(self) -> SourceType {
        match self {
            Dialect::Ts | Dialect::Mts => SourceType::ts(),
            Dialect::Tsx => SourceType::tsx(),
            Dialect::Cts => SourceType::ts().with_script(true),
            Dialect::Js | Dialect::Jsx => SourceType::jsx(),
            Dialect::Mjs => SourceType::mjs().with_jsx(true),
            Dialect::Cjs => SourceType::cjs().with_jsx(true),
        }
    }
}

/// The 1-based line of each byte offset.
struct Lines<'a> {
    src: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(src: &'a str) -> Lines<'a> {
        let mut starts = vec![0];
        starts.extend(src.match_indices('\n').map(|(i, _)| i + 1));
        Lines { src, starts }
    }

    fn line(&self, offset: usize) -> usize {
        self.starts.partition_point(|&s| s <= offset)
    }

    /// The source between two offsets, or nothing where they do not fall on characters.
    fn slice(&self, start: usize, end: usize) -> &'a str {
        self.src.get(start..end).unwrap_or("")
    }
}

/// Every named part of a TypeScript or JavaScript file, outermost first.
///
/// # Errors
///
/// Fails when oxc cannot parse the source in its dialect; the error names the line of the first
/// error.
pub fn parts(src: &str, dialect: Dialect) -> Result<Vec<Part>, EcmaError> {
    let allocator = Allocator::default();
    let options = ParseOptions {
        preserve_parens: false,
        ..ParseOptions::default()
    };
    let parsed = Parser::new(&allocator, src, dialect.source_type())
        .with_options(options)
        .parse();
    let lines = Lines::new(src);
    if let Some(e) = parsed.diagnostics.errors().next() {
        let offset = e
            .labels
            .first()
            .and_then(|l| usize::try_from(l.offset()).ok())
            .unwrap_or(0);
        return Err(EcmaError {
            line: lines.line(offset),
            message: e.to_string(),
        });
    }
    if parsed.fatal_error {
        return Err(EcmaError {
            line: 1,
            message: "the parser gave up".into(),
        });
    }
    let tree: Value =
        serde_json::from_str(&parsed.program.to_estree_json(true, false)).map_err(|e| {
            EcmaError {
                line: 1,
                message: format!("the syntax tree did not read back: {e}"),
            }
        })?;
    let mut out = Vec::new();
    let mut w = Walker {
        lines: &lines,
        out: &mut out,
    };
    w.statements(field_list(&tree, "body"), &[]);
    Ok(merge_same_paths(out))
}

/// Parts of one path and kind (the overloads of a function, a getter and its setter, two tests of
/// one name) are one part: their texts in file order, from the first one's first line to the last
/// one's last line. A test only if each is.
fn merge_same_paths(parts: Vec<Part>) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::with_capacity(parts.len());
    for p in parts {
        match out
            .iter_mut()
            .find(|o| o.path == p.path && o.kind == p.kind)
        {
            Some(o) => {
                o.text.push('\n');
                o.text.push_str(&p.text);
                o.first_line = o.first_line.min(p.first_line);
                o.last_line = o.last_line.max(p.last_line);
                o.test &= p.test;
            }
            None => out.push(p),
        }
    }
    out
}

fn field<'v>(node: &'v Value, key: &str) -> &'v Value {
    node.get(key).unwrap_or(&Value::Null)
}

fn field_list<'v>(node: &'v Value, key: &str) -> &'v [Value] {
    node.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn kind_of(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or("")
}

fn span(node: &Value) -> (usize, usize) {
    let at = |k: &str| {
        node.get(k)
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0)
    };
    (at("start"), at("end"))
}

/// The name a key gives a member: an identifier's name, `#name` for a private one, a literal's
/// value; none where it is computed.
fn key_name(member: &Value, key: &str) -> Option<String> {
    if field(member, "computed").as_bool() == Some(true) {
        return None;
    }
    let k = field(member, key);
    match kind_of(k) {
        "Identifier" => field(k, "name").as_str().map(str::to_owned),
        "PrivateIdentifier" => field(k, "name").as_str().map(|n| format!("#{n}")),
        "Literal" => match field(k, "value") {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        },
        _ => None,
    }
}

/// The names a binding pattern binds, in source order.
fn bound_names(pattern: &Value, out: &mut Vec<String>) {
    match kind_of(pattern) {
        "Identifier" => {
            if let Some(n) = field(pattern, "name").as_str() {
                out.push(n.to_owned());
            }
        }
        "ObjectPattern" => {
            for p in field_list(pattern, "properties") {
                match kind_of(p) {
                    "RestElement" => bound_names(field(p, "argument"), out),
                    _ => bound_names(field(p, "value"), out),
                }
            }
        }
        "ArrayPattern" => {
            for p in field_list(pattern, "elements") {
                bound_names(p, out);
            }
        }
        "RestElement" => bound_names(field(pattern, "argument"), out),
        "AssignmentPattern" => bound_names(field(pattern, "left"), out),
        _ => {}
    }
}

/// The name of a namespace: `A.B` for a qualified one, the string for `declare module "m"`.
fn module_name(id: &Value) -> Option<String> {
    match kind_of(id) {
        "Identifier" => field(id, "name").as_str().map(str::to_owned),
        "Literal" => field(id, "value").as_str().map(str::to_owned),
        "TSQualifiedName" => Some(format!(
            "{}.{}",
            module_name(field(id, "left"))?,
            module_name(field(id, "right"))?
        )),
        _ => None,
    }
}

/// What a call names, when it is a call of a test or of a group of tests.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TestCall {
    Test,
    Describe,
}

/// Whether a call is one of `it`, `test` or `describe`, with any modifiers: `it.only(..)`,
/// `test.each(table)(..)`, ``it.each`table`(..)``.
fn test_call(call: &Value) -> Option<TestCall> {
    let mut callee = field(call, "callee");
    loop {
        match kind_of(callee) {
            "Identifier" => {
                return match field(callee, "name").as_str() {
                    Some("it" | "test") => Some(TestCall::Test),
                    Some("describe") => Some(TestCall::Describe),
                    _ => None,
                };
            }
            "MemberExpression" => callee = field(callee, "object"),
            "CallExpression" => callee = field(callee, "callee"),
            "TaggedTemplateExpression" => callee = field(callee, "tag"),
            _ => return None,
        }
    }
}

struct Walker<'w, 'a> {
    lines: &'w Lines<'a>,
    out: &'w mut Vec<Part>,
}

impl Walker<'_, '_> {
    /// A part covering `outer`'s lines, hashed over `node`'s fixed form.
    fn push(
        &mut self,
        prefix: &[String],
        name: String,
        kind: PartKind,
        outer: &Value,
        text: String,
        test: bool,
    ) -> Vec<String> {
        let mut path = prefix.to_vec();
        path.push(name);
        let (start, end) = span(outer);
        self.out.push(Part {
            path: path.clone(),
            kind,
            first_line: self.lines.line(start),
            last_line: self.lines.line(end.saturating_sub(1).max(start)),
            test,
            text,
        });
        path
    }

    /// The statements of a file or a namespace.
    fn statements(&mut self, body: &[Value], prefix: &[String]) {
        for s in body {
            match kind_of(s) {
                "ExportNamedDeclaration" => {
                    let d = field(s, "declaration");
                    if !d.is_null() {
                        self.declaration(d, s, prefix);
                    }
                }
                "ExportDefaultDeclaration" => self.default_export(s, prefix),
                "ExpressionStatement" => self.test_statement(s, prefix),
                _ => self.declaration(s, s, prefix),
            }
        }
    }

    /// A declaration; `outer` is the statement around it (an `export`, or itself), whose lines
    /// and text the part takes.
    fn declaration(&mut self, d: &Value, outer: &Value, prefix: &[String]) {
        let name = || field(field(d, "id"), "name").as_str().map(str::to_owned);
        match kind_of(d) {
            "FunctionDeclaration" | "TSDeclareFunction" => {
                if let Some(n) = name() {
                    self.push(prefix, n, PartKind::Function, outer, fixed(outer), false);
                }
            }
            "ClassDeclaration" => {
                if let Some(n) = name() {
                    let path = self.push(prefix, n, PartKind::Type, outer, fixed(outer), false);
                    self.class_members(d, &path);
                }
            }
            "TSInterfaceDeclaration" | "TSTypeAliasDeclaration" => {
                if let Some(n) = name() {
                    self.push(prefix, n, PartKind::Type, outer, fixed(outer), false);
                }
            }
            "TSEnumDeclaration" => {
                if let Some(n) = name() {
                    let path = self.push(prefix, n, PartKind::Type, outer, fixed(outer), false);
                    for m in field_list(field(d, "body"), "members") {
                        if let Some(n) = key_name(m, "id") {
                            self.push(&path, n, PartKind::Variant, m, fixed(m), false);
                        }
                    }
                }
            }
            "TSModuleDeclaration" => {
                if let Some(n) = module_name(field(d, "id")) {
                    let path = self.push(prefix, n, PartKind::Module, outer, fixed(outer), false);
                    let mut body = field(d, "body");
                    // `namespace A.B {}` in older ESTree forms: a declaration in a declaration.
                    while kind_of(body) == "TSModuleDeclaration" {
                        body = field(body, "body");
                    }
                    self.statements(field_list(body, "body"), &path);
                }
            }
            "VariableDeclaration" => self.variables(d, outer, prefix),
            _ => {}
        }
    }

    /// Each binding of a `const`, `let` or `var`: one declarator gives the lines and text of the
    /// whole statement, several give each its own, with the keyword.
    fn variables(&mut self, d: &Value, outer: &Value, prefix: &[String]) {
        let declarators = field_list(d, "declarations");
        let alone = declarators.len() == 1;
        for v in declarators {
            let mut names = Vec::new();
            bound_names(field(v, "id"), &mut names);
            let (place, text) = if alone {
                (outer, fixed(outer))
            } else {
                let mut wrap = Map::new();
                wrap.insert("kind".into(), field(d, "kind").clone());
                wrap.insert("declare".into(), field(d, "declare").clone());
                wrap.insert("export".into(), Value::Bool(!std::ptr::eq(outer, d)));
                wrap.insert("declarator".into(), v.clone());
                (v, fixed(&Value::Object(wrap)))
            };
            for n in names {
                self.push(prefix, n, PartKind::Value, place, text.clone(), false);
            }
        }
    }

    fn default_export(&mut self, s: &Value, prefix: &[String]) {
        let d = field(s, "declaration");
        let kind = match kind_of(d) {
            "FunctionDeclaration"
            | "TSDeclareFunction"
            | "FunctionExpression"
            | "ArrowFunctionExpression" => PartKind::Function,
            "ClassDeclaration" | "ClassExpression" | "TSInterfaceDeclaration" => PartKind::Type,
            _ => PartKind::Value,
        };
        let path = self.push(prefix, "default".into(), kind, s, fixed(s), false);
        if matches!(kind_of(d), "ClassDeclaration" | "ClassExpression") {
            self.class_members(d, &path);
        }
    }

    fn class_members(&mut self, class: &Value, path: &[String]) {
        for m in field_list(field(class, "body"), "body") {
            let kind = match kind_of(m) {
                "MethodDefinition" | "TSAbstractMethodDefinition" => PartKind::Function,
                "PropertyDefinition"
                | "TSAbstractPropertyDefinition"
                | "AccessorProperty"
                | "TSAbstractAccessorProperty" => PartKind::Field,
                _ => continue,
            };
            if let Some(n) = key_name(m, "key") {
                self.push(path, n, kind, m, fixed(m), false);
            }
        }
    }

    /// A statement that is a call of `it`, `test` or `describe`; a `describe` gives the tests in
    /// its callback their first names.
    fn test_statement(&mut self, s: &Value, prefix: &[String]) {
        let call = field(s, "expression");
        if kind_of(call) != "CallExpression" {
            return;
        }
        let Some(what) = test_call(call) else {
            return;
        };
        let args = field_list(call, "arguments");
        let Some(name) = args.first().map(|a| self.test_name(a)) else {
            return;
        };
        match what {
            TestCall::Test => {
                self.push(prefix, name, PartKind::Function, s, fixed(s), true);
            }
            TestCall::Describe => {
                let mut path = prefix.to_vec();
                path.push(name);
                for a in args.iter().skip(1) {
                    if matches!(kind_of(a), "ArrowFunctionExpression" | "FunctionExpression") {
                        let body = field(a, "body");
                        if kind_of(body) == "BlockStatement" {
                            for t in field_list(body, "body") {
                                if kind_of(t) == "ExpressionStatement" {
                                    self.test_statement(t, &path);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// The name a test is given: a plain string's value, else the source as written, a template
    /// literal without its backticks.
    fn test_name(&self, arg: &Value) -> String {
        if let Some(s) = field(arg, "value").as_str()
            && kind_of(arg) == "Literal"
        {
            return s.to_owned();
        }
        let (start, end) = span(arg);
        let written = self.lines.slice(start, end);
        if kind_of(arg) == "TemplateLiteral" {
            return written
                .strip_prefix('`')
                .and_then(|w| w.strip_suffix('`'))
                .unwrap_or(written)
                .to_owned();
        }
        written.to_owned()
    }
}

/// Keys that hold no meaning: where a node is and how a literal was written.
const IGNORED: [&str; 8] = [
    "start", "end", "range", "loc", "raw", "comments", "extra", "hashbang",
];

/// Tags whose template Prettier formats as another language.
const EMBEDDED_TAGS: [&str; 6] = ["css", "gql", "graphql", "html", "md", "markdown"];

/// The fixed form of a node: its ESTree form less what Prettier changes, as compact JSON.
fn fixed(node: &Value) -> String {
    clean(node, None).map_or_else(String::new, |v| v.to_string())
}

/// A node less what Prettier changes (its massage-ast, narrowed); `None` where
/// the node itself goes.
fn clean(node: &Value, parent: Option<&str>) -> Option<Value> {
    match node {
        Value::Array(items) if items.iter().any(|i| kind_of(i).starts_with("JSX")) => {
            Some(Value::Array(jsx_children(items)))
        }
        Value::Array(items) => Some(Value::Array(
            items.iter().filter_map(|i| clean(i, parent)).collect(),
        )),
        Value::Object(map) => clean_object(node, map, parent),
        other => Some(other.clone()),
    }
}

fn clean_object(node: &Value, map: &Map<String, Value>, parent: Option<&str>) -> Option<Value> {
    let ty = kind_of(node);
    // Prettier drops `;` that stands alone in a list of statements.
    if ty == "EmptyStatement" && parent.is_none_or(|p| p == "list") {
        return None;
    }
    let mut out = Map::new();
    for (k, v) in map {
        if IGNORED.contains(&k.as_str()) {
            continue;
        }
        let ctx = if v.is_array() { "list" } else { "field" };
        if let Some(c) = clean(v, Some(ctx)) {
            out.insert(k.clone(), c);
        }
    }
    // Prettier quotes and unquotes keys: `{ 'a': 1 }` is `{ a: 1 }`.
    let key_field = match ty {
        "Property"
        | "MethodDefinition"
        | "PropertyDefinition"
        | "TSAbstractMethodDefinition"
        | "TSAbstractPropertyDefinition"
        | "AccessorProperty"
        | "TSAbstractAccessorProperty"
        | "TSPropertySignature"
        | "TSMethodSignature"
        | "ImportAttribute" => Some("key"),
        "TSEnumMember" => Some("id"),
        _ => None,
    };
    if let Some(k) = key_field
        && let Some(name) = key_name(node, k)
    {
        out.insert(k.into(), Value::String(name));
    }
    match ty {
        // Prettier sorts the flags of a regular expression.
        "Literal" => {
            if let Some(Value::Object(regex)) = out.get_mut("regex")
                && let Some(Value::String(flags)) = regex.get_mut("flags")
            {
                let mut f: Vec<char> = flags.chars().collect();
                f.sort_unstable();
                *flags = f.into_iter().collect();
            }
            if let Some(Value::String(b)) = out.get_mut("bigint") {
                *b = b.to_lowercase();
            }
        }
        // Prettier writes no parentheses in `(a?.b)?.c`.
        "ChainExpression" => {
            if let Some(e) = out.get_mut("expression") {
                unwrap_inner_chains(e);
            }
        }
        // Prettier changes the quotes of an attribute's string.
        "JSXAttribute" => {
            if let Some(Value::Object(v)) = out.get_mut("value")
                && v.get("type").and_then(Value::as_str) == Some("Literal")
                && let Some(Value::String(s)) = v.get_mut("value")
            {
                *s = s
                    .replace("&quot;", "\"")
                    .replace("&apos;", "\"")
                    .replace('\'', "\"");
            }
            // A `css` prop is written in CSS, which Prettier formats.
            if field(field(node, "name"), "name").as_str() == Some("css") {
                drop_template_text(out.get_mut("value"));
            }
        }
        // The text of a template that Prettier formats as another language.
        "TaggedTemplateExpression" => {
            let tag = field(node, "tag");
            let embedded = match kind_of(tag) {
                "MemberExpression" | "CallExpression" => true,
                "Identifier" => field(tag, "name")
                    .as_str()
                    .is_some_and(|n| EMBEDDED_TAGS.contains(&n)),
                _ => false,
            };
            if embedded {
                drop_template_text(out.get_mut("quasi"));
            }
        }
        // `<style jsx>` holds CSS, which Prettier formats.
        "JSXElement" => {
            let opening = field(node, "openingElement");
            let style = field(field(opening, "name"), "name").as_str() == Some("style")
                && field_list(opening, "attributes")
                    .iter()
                    .any(|a| field(field(a, "name"), "name").as_str() == Some("jsx"));
            if style && let Some(Value::Array(children)) = out.get_mut("children") {
                for c in children {
                    drop_template_text(c.get_mut("expression"));
                }
            }
        }
        _ => {}
    }
    Some(Value::Object(out))
}

/// The text of a template literal, taken out where Prettier formats it as another language.
fn drop_template_text(node: Option<&mut Value>) {
    let Some(node) = node else { return };
    let node = match node.get("type").and_then(Value::as_str) {
        Some("JSXExpressionContainer") => match node.get_mut("expression") {
            Some(e) => e,
            None => return,
        },
        _ => node,
    };
    if node.get("type").and_then(Value::as_str) != Some("TemplateLiteral") {
        return;
    }
    if let Some(Value::Array(quasis)) = node.get_mut("quasis") {
        for q in quasis {
            if let Value::Object(q) = q {
                q.remove("value");
            }
        }
    }
}

/// `(a?.b)?.c` as `a?.b?.c`: a chain inside the object or callee of a chain is unwrapped.
fn unwrap_inner_chains(mut node: &mut Value) {
    loop {
        let key = match node.get("type").and_then(Value::as_str) {
            Some("MemberExpression") => "object",
            Some("CallExpression") => "callee",
            Some("TSNonNullExpression") => "expression",
            _ => return,
        };
        let Some(child) = node.get_mut(key) else {
            return;
        };
        if child.get("type").and_then(Value::as_str) == Some("ChainExpression")
            && let Some(inner) = child.get_mut("expression")
        {
            *child = inner.take();
        }
        node = child;
    }
}

/// The children of a JSX element or fragment, each run of text and of `{" "}` read as JSX shows
/// it, with its whitespace collapsed: Prettier moves text across lines and writes spaces as
/// `{" "}`, and neither changes what is shown.
fn jsx_children(items: &[Value]) -> Vec<Value> {
    fn flush(run: &mut String, out: &mut Vec<Value>) {
        if run.is_empty() {
            return;
        }
        let mut text = String::with_capacity(run.len());
        for c in run.chars() {
            if !c.is_whitespace() {
                text.push(c);
            } else if !text.ends_with(' ') {
                text.push(' ');
            }
        }
        run.clear();
        let mut m = Map::new();
        m.insert("type".into(), Value::String("JSXText".into()));
        m.insert("value".into(), Value::String(text));
        out.push(Value::Object(m));
    }
    let mut out = Vec::new();
    let mut run = String::new();
    for c in items {
        let e = field(c, "expression");
        match kind_of(c) {
            "JSXText" => run.push_str(&jsx_text(field(c, "value").as_str().unwrap_or(""))),
            "JSXExpressionContainer"
                if kind_of(e) == "Literal" && field(e, "value").as_str() == Some(" ") =>
            {
                run.push(' ');
            }
            _ => {
                flush(&mut run, &mut out);
                out.extend(clean(c, Some("list")));
            }
        }
    }
    flush(&mut run, &mut out);
    out
}

/// Text in JSX as it is shown: lines trimmed, except the first one's start and the last one's
/// end, and those left empty dropped, joined by a space.
fn jsx_text(raw: &str) -> String {
    if !raw.contains('\n') {
        return raw.to_owned();
    }
    let lines: Vec<&str> = raw.split('\n').collect();
    let last = lines.len().saturating_sub(1);
    let kept: Vec<&str> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| match (i == 0, i == last) {
            (true, _) => l.trim_end(),
            (_, true) => l.trim_start(),
            _ => l.trim(),
        })
        .filter(|l| !l.is_empty())
        .collect();
    kept.join(" ")
}
