//! Completion candidates from the catalog, read from the tokens before the cursor.

use std::borrow::Cow;
use std::ops::Range;

use crate::db::catalog::{CatalogObject, ObjectKind, quote_ident};
use crate::sql::lex::{LexError, Token, TokenKind, tokenize};

/// One completion candidate: what the popup shows, what accepting inserts, what the candidate is.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// Name as the popup shows it.
    pub label: String,
    /// Text that replaces the range `complete` returns.
    pub insert: String,
    /// Column type or object kind; empty for a keyword.
    pub detail: String,
}

/// Candidates at `cursor` (char index) of `text`: after FROM/JOIN/UPDATE/INTO tables and views; after `x.`
/// the columns of the table aliased or named `x`; else keywords, tables, and columns of the tables in FROM.
/// The word before the cursor filters (case-insensitive prefix, then substring), an object also on the
/// `schema.name` the popup shows. At most `limit`. The returned range is that word, also in char indices,
/// so accepting replaces it, including a `[` or `"` that opens it.
pub fn complete(
    text: &str,
    cursor: usize,
    catalog: &[CatalogObject],
    limit: usize,
) -> (Range<usize>, Vec<Candidate>) {
    let dot = byte_of(text, cursor);
    let word = word_before(text, dot);
    let start = text[..word.start].chars().count();
    if in_line_comment(text, word.start) {
        return (start..cursor, Vec::new());
    }
    let scanned = match tokens_before(text, &word) {
        Ok(tokens) => tokens,
        Err(LexError::UnterminatedString | LexError::UnterminatedComment) => {
            return (start..cursor, Vec::new());
        }
        Err(LexError::UnterminatedIdent) => Vec::new(),
    };
    let tokens = statement(&scanned);
    let typed = &text[word.start..word.end];
    let needle = Needle::new(typed.strip_prefix(['[', '"']).unwrap_or(typed));
    let (references, table_list) = scan_tables(tokens);
    let mut matches: Vec<(u8, Match<'_>)> = Vec::new();
    match trigger(tokens, &references, table_list, catalog) {
        Some(Trigger::Columns(objects)) => {
            for object in objects {
                columns_of(object, &needle, &mut matches);
            }
        }
        Some(Trigger::Objects(schema)) => {
            let qualified = schema.is_none();
            objects_in(catalog, schema, qualified, &needle, limit, &mut matches);
        }
        None => {
            for object in statement_objects(&references, catalog) {
                columns_of(object, &needle, &mut matches);
            }
            objects_in(catalog, None, true, &needle, limit, &mut matches);
            for keyword in KEYWORDS {
                push(Match::Keyword(keyword), keyword, &needle, &mut matches);
            }
        }
    }
    matches.sort_by_key(|(class, _)| *class);
    let candidates = matches
        .into_iter()
        .take(limit)
        .map(|(_, matched)| matched.candidate())
        .collect();
    (start..cursor, candidates)
}

/// The identifier (`[s].[t]`, `s.t`, `t`) under `cursor`, for go-to-definition.
pub fn identifier_at(text: &str, cursor: usize) -> Option<(Option<String>, String)> {
    let dot = byte_of(text, cursor);
    if let Err(LexError::UnterminatedString | LexError::UnterminatedComment) =
        tokenize(&text[..dot])
    {
        return None;
    }
    if in_line_comment(text, dot) {
        return None;
    }
    let (mut start, mut end) = part_at(text, dot)?;
    let mut parts = vec![unquote(&text[start..end])];
    while start > 0 && text.as_bytes()[start - 1] == b'.' {
        let (from, to) = part_before(text, start - 1)?;
        parts.insert(0, unquote(&text[from..to]));
        start = from;
    }
    while text.as_bytes().get(end) == Some(&b'.') {
        let (from, to) = part_after(text, end + 1)?;
        parts.push(unquote(&text[from..to]));
        end = to;
    }
    let name = parts.pop()?.into_owned();
    Some((parts.pop().map(|schema| schema.into_owned()), name))
}

/// What the token before the cursor asks for.
enum Trigger<'a> {
    /// Tables and views; the `Some` schema is the one typed before the dot.
    Objects(Option<&'a str>),
    /// Columns of the objects the word before the dot names.
    Columns(Vec<&'a CatalogObject>),
}

/// A table or view a statement names, with the schema it was named under and its alias.
struct Reference<'a> {
    schema: Option<Cow<'a, str>>,
    name: Cow<'a, str>,
    alias: Option<Cow<'a, str>>,
}

impl Reference<'_> {
    /// Whether `x` before a dot asks for this reference: its alias, its name or its schema.
    fn names(&self, x: &str) -> bool {
        self.alias
            .as_deref()
            .is_some_and(|alias| alias.eq_ignore_ascii_case(x))
            || self.name.eq_ignore_ascii_case(x)
            || self
                .schema
                .as_deref()
                .is_some_and(|schema| schema.eq_ignore_ascii_case(x))
    }

    /// Whether `object` is the object this reference names.
    fn refers(&self, object: &CatalogObject) -> bool {
        object.name.eq_ignore_ascii_case(&self.name)
            && self
                .schema
                .as_deref()
                .is_none_or(|schema| object.schema.eq_ignore_ascii_case(schema))
    }
}

/// A candidate, with the text its filter match was judged on.
enum Match<'a> {
    Column {
        name: &'a str,
        detail: &'a str,
    },
    Object {
        object: &'a CatalogObject,
        qualified: bool,
    },
    Keyword(&'a str),
}

impl Match<'_> {
    fn candidate(self) -> Candidate {
        match self {
            Match::Column { name, detail } => Candidate {
                label: name.to_string(),
                insert: name.to_string(),
                detail: detail.to_string(),
            },
            Match::Object { object, qualified } => Candidate {
                label: format!("{}.{}", object.schema, object.name),
                insert: if qualified {
                    object_insert(object)
                } else {
                    quote_ident(&object.name)
                },
                detail: kind_name(object.kind).to_string(),
            },
            Match::Keyword(word) => Candidate {
                label: word.to_string(),
                insert: word.to_string(),
                detail: String::new(),
            },
        }
    }
}

/// The tokens before the word being completed: an unterminated `[x` at the cursor is that word, not part
/// of the statement, so what comes before it still says what is being completed.
fn tokens_before<'a>(text: &'a str, word: &Range<usize>) -> Result<Vec<Token<'a>>, LexError> {
    match tokenize(&text[..word.end]) {
        Ok(tokens) => Ok(tokens),
        Err(LexError::UnterminatedIdent) => tokenize(&text[..word.start]),
        Err(error) => Err(error),
    }
}

/// The tokens of the statement the cursor sits in: since the last `;` or batch separator.
fn statement<'a, 't>(tokens: &'t [Token<'a>]) -> &'t [Token<'a>] {
    let since = tokens
        .iter()
        .rposition(|token| {
            token.kind == TokenKind::Semicolon
                || (token.kind == TokenKind::Word && token.text.eq_ignore_ascii_case("GO"))
        })
        .map_or(0, |index| index + 1);
    &tokens[since..]
}

/// What the last token of the statement asks for, or nothing where the cursor sits in open text.
fn trigger<'a>(
    tokens: &[Token<'_>],
    references: &[Reference<'_>],
    table_list: bool,
    catalog: &'a [CatalogObject],
) -> Option<Trigger<'a>> {
    match tokens {
        [.., before, last] if is_dot(last) => dot_trigger(before, references, catalog),
        [.., last] if is_table_word(last) || is_comma(last) && table_list => {
            Some(Trigger::Objects(None))
        }
        _ => None,
    }
}

/// What the word before the dot asks for: the columns of the objects it names, or, where it names a schema,
/// the objects of that schema.
fn dot_trigger<'a>(
    before: &Token<'_>,
    references: &[Reference<'_>],
    catalog: &'a [CatalogObject],
) -> Option<Trigger<'a>> {
    if !matches!(before.kind, TokenKind::Word | TokenKind::QuotedIdent) {
        return None;
    }
    let qualifier = unquote(before.text);
    let objects = named(&qualifier, references, catalog);
    if !objects.is_empty() {
        return Some(Trigger::Columns(objects));
    }
    catalog
        .iter()
        .find(|object| {
            is_object_kind(object.kind) && object.schema.eq_ignore_ascii_case(&qualifier)
        })
        .map(|object| Trigger::Objects(Some(object.schema.as_str())))
}

/// The tables and views a reference with this qualifier names.
fn named<'a>(
    qualifier: &str,
    references: &[Reference<'_>],
    catalog: &'a [CatalogObject],
) -> Vec<&'a CatalogObject> {
    catalog
        .iter()
        .filter(|object| {
            is_object_kind(object.kind)
                && references
                    .iter()
                    .any(|r| r.names(qualifier) && r.refers(object))
        })
        .collect()
}

/// The tables and views the statement names, in catalog order.
fn statement_objects<'a>(
    references: &[Reference<'_>],
    catalog: &'a [CatalogObject],
) -> Vec<&'a CatalogObject> {
    catalog
        .iter()
        .filter(|object| {
            is_object_kind(object.kind)
                && references.iter().any(|reference| reference.refers(object))
        })
        .collect()
}

/// The table references of the statement in the order they appear, and whether it ends in an open FROM
/// list: a table after a `,` of such a list is a reference like one after FROM or JOIN.
fn scan_tables<'a>(tokens: &[Token<'a>]) -> (Vec<Reference<'a>>, bool) {
    let mut references = Vec::new();
    let mut list = false;
    let mut depth = 0usize;
    let mut open = false;
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index];
        open = false;
        if token.kind == TokenKind::Punct && token.text == "(" {
            depth += 1;
        } else if token.kind == TokenKind::Punct && token.text == ")" {
            depth = depth.saturating_sub(1);
        } else if is_table_word(&token) {
            list = true;
            if let Some((reference, next)) = reference_at(tokens, index + 1) {
                references.push(reference);
                index = next;
                continue;
            }
        } else if is_clause_word(&token) {
            list = false;
        } else if is_comma(&token) {
            open = list && depth == 0;
            if open && let Some((reference, next)) = reference_at(tokens, index + 1) {
                references.push(reference);
                index = next;
                continue;
            }
        }
        index += 1;
    }
    (references, open)
}

/// The table reference starting at `index`, and the index of the first token after it.
fn reference_at<'a>(tokens: &[Token<'a>], index: usize) -> Option<(Reference<'a>, usize)> {
    let mut parts: Vec<Cow<'a, str>> = Vec::new();
    let mut next = index;
    while let Some(token) = tokens.get(next) {
        if !is_name(token, parts.is_empty()) {
            break;
        }
        parts.push(unquote(token.text));
        next += 1;
        if !tokens.get(next).is_some_and(is_dot) {
            break;
        }
        next += 1;
    }
    let name = parts.pop()?;
    let schema = parts.pop().filter(|schema| !schema.is_empty());
    let mut alias = None;
    let mut after = next;
    if tokens
        .get(after)
        .is_some_and(|t| t.kind == TokenKind::Word && t.text.eq_ignore_ascii_case("AS"))
    {
        after += 1;
    }
    if tokens.get(after).is_some_and(|t| is_name(t, true)) {
        alias = Some(unquote(tokens[after].text));
        after += 1;
    }
    let end = if alias.is_some() { after } else { next };
    Some((
        Reference {
            schema,
            name,
            alias,
        },
        end,
    ))
}

/// Columns of `object`, in column order.
fn columns_of<'a>(object: &'a CatalogObject, needle: &Needle, matches: &mut Vec<(u8, Match<'a>)>) {
    for column in &object.columns {
        push(
            Match::Column {
                name: &column.name,
                detail: &column.detail,
            },
            &column.name,
            needle,
            matches,
        );
    }
}

/// Tables and views of `catalog`, of one schema only when `schema` says which; `qualified` decides the insert.
/// Stops once `limit` prefix matches are in `matches`: the sort puts those first, in scan order.
fn objects_in<'a>(
    catalog: &'a [CatalogObject],
    schema: Option<&str>,
    qualified: bool,
    needle: &Needle,
    limit: usize,
    matches: &mut Vec<(u8, Match<'a>)>,
) {
    let mut prefixes = matches.iter().filter(|(class, _)| *class == 0).count();
    let mut label = String::new();
    for object in catalog.iter().filter(|object| is_object_kind(object.kind)) {
        if prefixes >= limit {
            break;
        }
        if schema.is_some_and(|schema| !object.schema.eq_ignore_ascii_case(schema)) {
            continue;
        }
        if let Some(class) = object_class(object, needle, &mut label) {
            prefixes += usize::from(class == 0);
            matches.push((class, Match::Object { object, qualified }));
        }
    }
}

/// The best filter class for an object: its name, or the `schema.name` the popup shows for it, built in `label`.
fn object_class(object: &CatalogObject, needle: &Needle, label: &mut String) -> Option<u8> {
    let name = match_class(&object.name, needle);
    if name == Some(0) {
        return Some(0);
    }
    label.clear();
    label.push_str(&object.schema);
    label.push('.');
    label.push_str(&object.name);
    match_class(label, needle).or(name)
}

/// Keep `matched` when its `name` passes the filter, tagged prefix (0) or substring (1).
fn push<'a>(matched: Match<'a>, name: &str, needle: &Needle, matches: &mut Vec<(u8, Match<'a>)>) {
    if let Some(class) = match_class(name, needle) {
        matches.push((class, matched));
    }
}

/// `[schema].[name]`, or `[name]` where `dbo` is implied.
fn object_insert(object: &CatalogObject) -> String {
    if object.schema == "dbo" {
        return quote_ident(&object.name);
    }
    format!(
        "{}.{}",
        quote_ident(&object.schema),
        quote_ident(&object.name)
    )
}

/// What the popup shows in an object candidate's detail column.
pub(crate) fn kind_name(kind: ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Table => "table",
        ObjectKind::View => "view",
        ObjectKind::Procedure => "procedure",
        ObjectKind::Function => "function",
    }
}

/// Tables and views: the objects a FROM, JOIN, UPDATE or INTO may name.
fn is_object_kind(kind: ObjectKind) -> bool {
    matches!(kind, ObjectKind::Table | ObjectKind::View)
}

/// Words that open a table reference.
fn is_table_word(token: &Token<'_>) -> bool {
    token.kind == TokenKind::Word
        && TABLE_WORDS
            .iter()
            .any(|word| token.text.eq_ignore_ascii_case(word))
}

/// Words that end a FROM list and never start a name.
fn is_clause_word(token: &Token<'_>) -> bool {
    token.kind == TokenKind::Word
        && CLAUSE_WORDS
            .iter()
            .any(|word| token.text.eq_ignore_ascii_case(word))
}

/// Whether `token` continues a dotted name, or starts one when `first` and is no clause word.
fn is_name(token: &Token<'_>, first: bool) -> bool {
    match token.kind {
        TokenKind::Word => !first || !is_clause_word(token),
        TokenKind::QuotedIdent => true,
        _ => false,
    }
}

/// Whether `token` is the `.` between two name parts.
fn is_dot(token: &Token<'_>) -> bool {
    token.kind == TokenKind::Punct && token.text == "."
}

/// Whether `token` is a `,`.
fn is_comma(token: &Token<'_>) -> bool {
    token.kind == TokenKind::Punct && token.text == ","
}

/// The filter text, folded for case-insensitive comparison.
struct Needle {
    chars: Vec<char>,
    /// The lowercase bytes, where the filter is all ASCII.
    ascii: Option<Vec<u8>>,
}

impl Needle {
    fn new(typed: &str) -> Self {
        Needle {
            chars: typed.chars().map(fold).collect(),
            ascii: typed.is_ascii().then(|| {
                typed
                    .bytes()
                    .map(|byte| byte.to_ascii_lowercase())
                    .collect()
            }),
        }
    }
}

/// 0 when the filter is a case-insensitive prefix of `name`, 1 when it is a substring, none when neither.
fn match_class(name: &str, needle: &Needle) -> Option<u8> {
    if let Some(bytes) = needle.ascii.as_deref().filter(|_| name.is_ascii()) {
        return ascii_class(name.as_bytes(), bytes);
    }
    if needle.chars.is_empty() || matches_at(name, 0, &needle.chars) {
        return Some(0);
    }
    name.char_indices()
        .skip(1)
        .find(|(index, _)| matches_at(name, *index, &needle.chars))
        .map(|_| 1)
}

/// [`match_class`] over ASCII bytes, `needle` already lowercase.
fn ascii_class(name: &[u8], needle: &[u8]) -> Option<u8> {
    let Some((&first, rest)) = needle.split_first() else {
        return Some(0);
    };
    let last = name.len().checked_sub(needle.len())?;
    let at = |start: usize| {
        name[start].eq_ignore_ascii_case(&first)
            && name[start + 1..start + needle.len()]
                .iter()
                .zip(rest)
                .all(|(got, want)| got.to_ascii_lowercase() == *want)
    };
    if at(0) {
        return Some(0);
    }
    (1..=last).any(at).then_some(1)
}

/// Whether the characters of `needle` follow `name` from byte `index`, compared case-insensitively.
fn matches_at(name: &str, index: usize, needle: &[char]) -> bool {
    let mut chars = name[index..].chars();
    needle
        .iter()
        .all(|want| chars.next().is_some_and(|got| fold(got) == *want))
}

/// The character lowercased for case-insensitive comparison.
fn fold(ch: char) -> char {
    if ch.is_ascii() {
        return ch.to_ascii_lowercase();
    }
    ch.to_lowercase().next().unwrap_or(ch)
}

/// Whether `index` sits after a `--` whose line has not ended: the lexer hides those, it does not report them.
fn in_line_comment(text: &str, index: usize) -> bool {
    let Some(open) = text[..index].rfind("--") else {
        return false;
    };
    !text[open..index].contains(['\n', '\r']) && tokenize(&text[..open]).is_ok()
}

/// The byte index of `cursor`, a char index, clamped to the end of `text`.
fn byte_of(text: &str, cursor: usize) -> usize {
    text.char_indices()
        .nth(cursor)
        .map_or(text.len(), |(index, _)| index)
}

/// The word the cursor completes: the word run ending at `dot`, with the `[` or `"` that opens it.
fn word_before(text: &str, dot: usize) -> Range<usize> {
    let mut start = word_start(text, dot);
    if text[..start].ends_with(['[', '"']) {
        start -= 1;
    }
    start..dot
}

/// First character of a name: a letter, `_` or `#`.
fn is_word_char(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_' || ch == '#'
}

/// The byte index where the word run ending at `index` starts.
fn word_start(text: &str, index: usize) -> usize {
    let mut start = index;
    while let Some(ch) = text[..start].chars().next_back() {
        if !is_word_char(ch) {
            break;
        }
        start -= ch.len_utf8();
    }
    start
}

/// The name a token spells: `[x]` and `"x"` without their quotes, escaped closers folded.
fn unquote(text: &str) -> Cow<'_, str> {
    let escaped = match text.chars().next() {
        Some('[') => "]]",
        Some('"') => "\"\"",
        _ => return Cow::Borrowed(text),
    };
    let inner = &text[1..text.len().saturating_sub(1)];
    if !inner.contains(escaped) {
        return Cow::Borrowed(inner);
    }
    Cow::Owned(inner.replace(escaped, &escaped[..1]))
}

/// The identifier part the cursor sits on: a quoted run, or the word at or before the cursor.
fn part_at(text: &str, dot: usize) -> Option<(usize, usize)> {
    if let Some(open) = open_before(text, dot) {
        return quoted_after(text, open);
    }
    match text.get(dot..).and_then(|rest| rest.chars().next()) {
        Some('[' | '"') => quoted_after(text, dot),
        Some(ch) if is_word_char(ch) => Some(word_around(text, dot)),
        _ => part_before(text, dot),
    }
}

/// The `[` or `"` whose quoted run reaches `index` without closing before it, escaped closers stepped over.
fn open_before(text: &str, index: usize) -> Option<usize> {
    let mut at = index;
    while let Some(ch) = text[..at].chars().next_back() {
        let from = at - ch.len_utf8();
        if !matches!(ch, '[' | '"' | ']' | '\'') {
            at = from;
            continue;
        }
        if !text[..from].ends_with(ch) {
            return (ch == '[' || ch == '"').then_some(from);
        }
        at = from - ch.len_utf8();
    }
    None
}

/// The identifier part ending exactly at `index`.
fn part_before(text: &str, index: usize) -> Option<(usize, usize)> {
    let last = text[..index].chars().next_back()?;
    if is_word_char(last) {
        return Some((word_start(text, index), index));
    }
    quoted_before(text, index)
}

/// The identifier part starting exactly at `index`.
fn part_after(text: &str, index: usize) -> Option<(usize, usize)> {
    let ch = text.get(index..)?.chars().next()?;
    if matches!(ch, '[' | '"') {
        return quoted_after(text, index);
    }
    is_word_char(ch).then(|| word_after(text, index))
}

/// The word run containing `index`.
fn word_around(text: &str, index: usize) -> (usize, usize) {
    (word_start(text, index), word_after(text, index).1)
}

/// The word starting at `index`.
fn word_after(text: &str, index: usize) -> (usize, usize) {
    let mut end = index;
    while let Some(ch) = text[end..].chars().next() {
        if !is_word_char(ch) {
            break;
        }
        end += ch.len_utf8();
    }
    (index, end)
}

/// The quoted identifier whose closing quote sits at or before `index`, escaped closers folded.
fn quoted_before(text: &str, index: usize) -> Option<(usize, usize)> {
    let close = text[..index].chars().next_back()?;
    let open = match close {
        ']' => '[',
        '"' => '"',
        _ => return None,
    };
    let mut at = index - close.len_utf8();
    loop {
        let ch = text[..at].chars().next_back()?;
        at -= ch.len_utf8();
        if ch == open && !text[..at].ends_with(open) {
            return quoted_after(text, at);
        }
    }
}

/// The quoted identifier starting exactly at `index`, escaped closers folded.
fn quoted_after(text: &str, index: usize) -> Option<(usize, usize)> {
    let open = text[index..].chars().next()?;
    let close = match open {
        '[' => ']',
        '"' => '"',
        _ => return None,
    };
    let mut at = index + open.len_utf8();
    while let Some(ch) = text[at..].chars().next() {
        let next = at + ch.len_utf8();
        if ch != close {
            at = next;
            continue;
        }
        if !text[next..].starts_with(close) {
            return Some((index, next));
        }
        at = next + close.len_utf8();
    }
    None
}

/// Words that open a table reference.
const TABLE_WORDS: &[&str] = &["FROM", "JOIN", "UPDATE", "INTO"];

/// Words that end a FROM list and never start a name.
const CLAUSE_WORDS: &[&str] = &[
    "AND",
    "BY",
    "EXCEPT",
    "FOR",
    "FROM",
    "GROUP",
    "HAVING",
    "INTERSECT",
    "INTO",
    "JOIN",
    "ON",
    "OPTION",
    "OR",
    "ORDER",
    "SELECT",
    "SET",
    "UNION",
    "USING",
    "VALUES",
    "WHERE",
    "WITH",
];

/// T-SQL keywords offered wherever a word may start.
const KEYWORDS: &[&str] = &[
    "ADD",
    "ALTER",
    "AND",
    "AS",
    "BEGIN",
    "BETWEEN",
    "BY",
    "CASE",
    "CAST",
    "COMMIT",
    "CONVERT",
    "CREATE",
    "CROSS",
    "CURRENT_TIMESTAMP",
    "DECLARE",
    "DEFAULT",
    "DELETE",
    "DESC",
    "DISTINCT",
    "DROP",
    "ELSE",
    "END",
    "EXCEPT",
    "EXEC",
    "EXISTS",
    "FOR",
    "FROM",
    "FUNCTION",
    "GROUP",
    "HAVING",
    "IN",
    "INDEX",
    "INNER",
    "INSERT",
    "INTO",
    "IS",
    "JOIN",
    "LEFT",
    "LIKE",
    "MERGE",
    "NOT",
    "NULL",
    "ON",
    "OPEN",
    "OR",
    "ORDER",
    "OVER",
    "PRIMARY",
    "PRINT",
    "PROCEDURE",
    "ROLLBACK",
    "SELECT",
    "SET",
    "TABLE",
    "TOP",
    "TRANSACTION",
    "UNION",
    "UNIQUE",
    "UPDATE",
    "USE",
    "VALUES",
    "VIEW",
    "WHERE",
    "WHILE",
    "WITH",
];

#[cfg(test)]
mod tests {
    use super::{Candidate, complete, identifier_at};
    use crate::db::catalog::{CatalogObject, Item, ObjectKind};
    use std::time::{Duration, Instant};

    fn object(
        schema: &str,
        name: &str,
        kind: ObjectKind,
        columns: &[(&str, &str)],
    ) -> CatalogObject {
        CatalogObject {
            schema: schema.into(),
            name: name.into(),
            kind,
            columns: columns
                .iter()
                .map(|(name, detail)| Item {
                    name: (*name).into(),
                    detail: (*detail).into(),
                })
                .collect(),
        }
    }

    fn catalog() -> Vec<CatalogObject> {
        vec![
            object(
                "dbo",
                "orders",
                ObjectKind::Table,
                &[
                    ("recorded", "datetime2"),
                    ("order_id", "int"),
                    ("customer_id", "int"),
                    ("note", "nvarchar(200)"),
                ],
            ),
            object("sales", "lines", ObjectKind::Table, &[("line_id", "int")]),
            object("sales", "recent", ObjectKind::View, &[("order_id", "int")]),
            object("reporting", "total_orders", ObjectKind::Procedure, &[]),
        ]
    }

    fn inserts(text: &str, catalog: &[CatalogObject]) -> Vec<String> {
        let (_, candidates) = complete(text, text.chars().count(), catalog, 500);
        candidates.into_iter().map(|c| c.insert).collect()
    }

    // A table typed after FROM, JOIN, UPDATE or INTO, and after a `,` of a FROM list, is completed from
    // the catalog: a procedure is not, and a `,` inside a column list is not a FROM list.
    #[test]
    fn object_words_and_a_from_list_comma_offer_tables_and_views() {
        let catalog = catalog();
        let tables = ["[orders]", "[sales].[lines]", "[sales].[recent]"];
        for sql in [
            "SELECT * FROM ",
            "SELECT * FROM orders JOIN ",
            "SELECT * FROM orders, ",
            "UPDATE ",
            "INSERT INTO ",
        ] {
            assert_eq!(inserts(sql, &catalog), tables, "{sql}");
        }
        assert_eq!(
            inserts("INSERT INTO orders (", &catalog)[..4],
            ["recorded", "order_id", "customer_id", "note"]
        );
        assert!(
            !inserts("SELECT * FROM ", &catalog)
                .iter()
                .any(|i| i.contains("total_orders"))
        );
    }

    // A `,` only continues a FROM list at the depth of that FROM: a column list, a value list and a select
    // list keep the plain list of columns, tables and keywords.
    #[test]
    fn a_comma_outside_a_from_list_does_not_switch_to_tables() {
        let catalog = catalog();
        for sql in [
            "INSERT INTO orders (recorded, ",
            "SELECT * FROM orders WHERE x IN (1, ",
            "SELECT a, ",
        ] {
            let got = inserts(sql, &catalog);
            assert!(got.contains(&"NOT".to_string()), "{sql} -> {got:?}");
        }
        assert_eq!(
            inserts("INSERT INTO orders (recorded, ", &catalog)[0],
            "recorded"
        );
    }

    // A non-dbo schema belongs in the inserted text; dbo is implied and never repeated.
    #[test]
    fn a_non_dbo_schema_is_inserted_qualified_and_dbo_bare() {
        let sql = "SELECT * FROM ";
        let (_, got) = complete(sql, sql.chars().count(), &catalog(), 50);
        assert_eq!(
            got[0],
            Candidate {
                label: "dbo.orders".into(),
                insert: "[orders]".into(),
                detail: "table".into(),
            }
        );
        assert_eq!(
            got[1],
            Candidate {
                label: "sales.lines".into(),
                insert: "[sales].[lines]".into(),
                detail: "table".into(),
            }
        );
    }

    // The word before the cursor filters the list: prefixes before substrings, and the returned range is
    // that word, so accepting replaces it.
    #[test]
    fn the_word_before_the_cursor_filters_prefixes_before_substrings() {
        let sql = "SELECT * FROM orders WHERE ord";
        let (range, got) = complete(sql, sql.chars().count(), &catalog(), 50);
        assert_eq!(&sql[range], "ord");
        assert_eq!(
            got.iter().map(|c| c.insert.as_str()).collect::<Vec<_>>(),
            ["order_id", "[orders]", "ORDER", "recorded"]
        );
    }

    // The range is in char indices and ends at the cursor, whatever sits in front of it and behind it.
    #[test]
    fn the_range_counts_chars_and_ends_at_the_cursor() {
        let catalog = catalog();
        let head = "SELECT N'café' FROM orders WHERE ord";
        let sql = format!("{head} AND note = 1");
        let cursor = head.chars().count();
        let (range, got) = complete(&sql, cursor, &catalog, 50);
        assert_eq!(range, cursor - 3..cursor);
        assert_eq!(
            sql.chars()
                .skip(range.start)
                .take(range.len())
                .collect::<String>(),
            "ord"
        );
        assert_eq!(
            got.iter().map(|c| c.insert.as_str()).collect::<Vec<_>>(),
            ["order_id", "[orders]", "ORDER", "recorded"]
        );
    }

    // A word that opens with `[` or `"` still filters and is replaced whole: the quote is not part of the
    // name being matched, and the unfinished identifier does not hide the FROM in front of it.
    #[test]
    fn a_word_opening_with_a_bracket_still_filters() {
        let catalog = catalog();
        for (sql, expected) in [
            (
                "SELECT * FROM [sal",
                &["[sales].[lines]", "[sales].[recent]"][..],
            ),
            (
                "SELECT * FROM [",
                &["[orders]", "[sales].[lines]", "[sales].[recent]"],
            ),
            (
                "SELECT * FROM \"sal",
                &["[sales].[lines]", "[sales].[recent]"],
            ),
            ("SELECT * FROM [ord", &["[orders]"]),
        ] {
            let (range, got) = complete(sql, sql.chars().count(), &catalog, 50);
            assert_eq!(&sql[range], &sql[14..], "{sql}");
            assert_eq!(
                got.iter().map(|c| c.insert.as_str()).collect::<Vec<_>>(),
                expected,
                "{sql}"
            );
        }
    }

    // After `x.` the columns of the table aliased with or without AS, named itself or named under its
    // schema, in column order and with the column type as detail.
    #[test]
    fn after_a_dot_the_columns_of_the_aliased_or_named_table() {
        let catalog = catalog();
        let columns = ["recorded", "order_id", "customer_id", "note"];
        for sql in [
            "SELECT * FROM orders AS o WHERE o.",
            "SELECT * FROM orders o WHERE o.",
            "SELECT * FROM orders WHERE orders.",
            "SELECT * FROM dbo.orders WHERE dbo.orders.",
        ] {
            assert_eq!(inserts(sql, &catalog), columns, "{sql}");
        }
        assert_eq!(
            inserts("SELECT * FROM [sales].[lines] l WHERE l.", &catalog),
            ["line_id"]
        );
        let sql = "SELECT * FROM orders o WHERE o.";
        let (_, got) = complete(sql, sql.chars().count(), &catalog, 50);
        assert_eq!(got[0].detail, "datetime2");
    }

    // A table after a `,` of a FROM list is as much a reference as one after FROM or JOIN: its alias
    // resolves to its own columns, and its columns join the "elsewhere" list.
    #[test]
    fn a_comma_joined_table_is_a_reference_too() {
        let catalog = catalog();
        for sql in [
            "SELECT * FROM orders o JOIN sales.lines l WHERE l.",
            "SELECT * FROM orders o, sales.lines l WHERE l.",
        ] {
            assert_eq!(inserts(sql, &catalog), ["line_id"], "{sql}");
        }
        assert_eq!(
            inserts("SELECT * FROM orders o, sales.lines l WHERE ", &catalog)[..5],
            ["recorded", "order_id", "customer_id", "note", "line_id"]
        );
    }

    // A schema before the dot lists the objects of that schema, without repeating the schema in the insert.
    #[test]
    fn after_a_schema_dot_the_objects_of_that_schema() {
        let catalog = catalog();
        for sql in ["SELECT * FROM sales.", "SELECT * FROM [sales]."] {
            assert_eq!(inserts(sql, &catalog), ["[lines]", "[recent]"], "{sql}");
        }
    }

    // Anywhere else the columns of the tables in the statement come first, then the objects, then keywords.
    #[test]
    fn elsewhere_columns_then_tables_then_keywords() {
        let catalog = catalog();
        assert_eq!(
            inserts("SELECT ", &catalog)[..3],
            ["[orders]", "[sales].[lines]", "[sales].[recent]"]
        );
        assert!(inserts("SELECT ", &catalog).iter().any(|i| i == "NOT"));
        assert_eq!(
            inserts("SELECT * FROM orders WHERE ", &catalog)[..5],
            ["recorded", "order_id", "customer_id", "note", "[orders]"]
        );
    }

    // Keywords and the names they introduce are compared without case: a lowercase `from` opens a table
    // list, an alias written in another case than its use still resolves.
    #[test]
    fn keywords_and_aliases_are_matched_without_case() {
        let catalog = catalog();
        assert_eq!(
            inserts("select * from orders o, sales.lines L WHERE l.", &catalog),
            ["line_id"]
        );
        assert_eq!(
            inserts("select * from ", &catalog),
            ["[orders]", "[sales].[lines]", "[sales].[recent]"]
        );
    }

    // A string or a comment swallows the cursor: nothing is completed inside it.
    #[test]
    fn inside_a_string_or_comment_there_is_nothing_to_complete() {
        let catalog = catalog();
        for sql in [
            "SELECT 'orders",
            "SELECT * FROM orders WHERE note = 'ord",
            "-- ord",
            "SELECT * FROM orders /* ord",
        ] {
            assert!(inserts(sql, &catalog).is_empty(), "{sql}");
        }
    }

    // A line comment ends where its line does: the statement on the next line is completed again.
    #[test]
    fn completion_resumes_after_a_line_comment() {
        let catalog = catalog();
        assert_eq!(
            inserts("-- ord\nSELECT * FROM ", &catalog),
            ["[orders]", "[sales].[lines]", "[sales].[recent]"]
        );
    }

    // Only the current statement counts: an alias of an earlier one qualifies nothing here.
    #[test]
    fn a_semicolon_starts_a_new_statement() {
        let catalog = catalog();
        let got = inserts("SELECT * FROM orders o; SELECT o.", &catalog);
        assert!(!got.contains(&"order_id".to_string()));
        assert!(got.contains(&"[orders]".to_string()));
    }

    // Go-to-definition splits schema and name, quoted or not, wherever the cursor sits in the name, and
    // stops where a string or a comment starts.
    #[test]
    fn identifier_at_splits_schema_and_name() {
        for sql in ["[s].[t]", "s.t"] {
            for cursor in 0..=sql.chars().count() {
                assert_eq!(
                    identifier_at(sql, cursor),
                    Some((Some("s".into()), "t".into())),
                    "{sql} @{cursor}"
                );
            }
        }
        for cursor in 0..="t".chars().count() {
            assert_eq!(
                identifier_at("t", cursor),
                Some((None, "t".into())),
                "t @{cursor}"
            );
        }
        assert_eq!(
            identifier_at("SELECT * FROM [dbo].[orders] x", 18),
            Some((Some("dbo".into()), "orders".into()))
        );
        assert_eq!(
            identifier_at("SELECT * FROM orders", 15),
            Some((None, "orders".into()))
        );
        assert_eq!(identifier_at("SELECT ", 7), None);
        assert_eq!(identifier_at("SELECT 's.t'", 9), None);
        assert_eq!(identifier_at("SELECT * FROM orders -- s.t", 25), None);
        assert_eq!(identifier_at("SELECT /* s.t */ x", 10), None);
    }

    // A `]` escaped as `]]` is part of the name, not the end of the quoted run, wherever the cursor sits.
    #[test]
    fn identifier_at_folds_an_escaped_closer() {
        for cursor in 0..="[a]]b].[c]".chars().count() {
            assert_eq!(
                identifier_at("[a]]b].[c]", cursor),
                Some((Some("a]b".into()), "c".into())),
                "[a]]b].[c] @{cursor}"
            );
        }
    }

    // stopping the scan at `limit` prefix matches must keep the scan order of the prefixes, and where fewer
    // prefixes exist the substring and `schema.name` matches must still follow them.
    #[test]
    fn the_limit_keeps_prefixes_in_scan_order_and_still_reaches_later_matches() {
        let tables: Vec<CatalogObject> = ["Ab_1", "x_ab", "ab_2", "ab_3"]
            .iter()
            .map(|name| object("dbo", name, ObjectKind::Table, &[]))
            .collect();
        let sql = "SELECT * FROM ab";
        let labels = |limit| -> Vec<String> {
            complete(sql, sql.chars().count(), &tables, limit)
                .1
                .into_iter()
                .map(|c| c.label)
                .collect()
        };
        assert_eq!(labels(2), ["dbo.Ab_1", "dbo.ab_2"]);
        assert_eq!(labels(4), ["dbo.Ab_1", "dbo.ab_2", "dbo.ab_3", "dbo.x_ab"]);
    }

    // the schema-qualified label counts as a prefix toward `limit`, a skipped schema does not, and class-0
    // columns already matched are counted before the objects are scanned.
    #[test]
    fn the_limit_counts_label_prefixes_and_earlier_column_prefixes() {
        let tables = vec![
            object("hr", "x_sales", ObjectKind::Table, &[]),
            object("sales", "lines", ObjectKind::Table, &[]),
            object("sales", "sal_b", ObjectKind::Table, &[]),
        ];
        let labels = |sql: &str, limit| -> Vec<String> {
            complete(sql, sql.chars().count(), &tables, limit)
                .1
                .into_iter()
                .map(|c| c.label)
                .collect()
        };
        assert_eq!(
            labels("SELECT * FROM sal", 2),
            ["sales.lines", "sales.sal_b"]
        );
        assert_eq!(
            labels("SELECT * FROM sales.", 3),
            ["sales.lines", "sales.sal_b"]
        );
        let with_column = vec![
            object("dbo", "t", ObjectKind::Table, &[("sal_c", "int")]),
            object("dbo", "sal_t", ObjectKind::Table, &[]),
        ];
        let sql = "SELECT * FROM t WHERE sal";
        let got = complete(sql, sql.chars().count(), &with_column, 1).1;
        assert_eq!(got[0].label, "sal_c");
    }

    // an upper-case filter against a lower-case name, a filter longer than the name, and non-ASCII names or
    // filters (which take the char path) all match as before.
    #[test]
    fn ascii_and_non_ascii_names_and_filters_match_without_case() {
        let tables: Vec<CatalogObject> = ["ab_2", "Ünder_ab", "café", "ÉCOLE"]
            .iter()
            .map(|name| object("dbo", name, ObjectKind::Table, &[]))
            .collect();
        let labels = |filter: &str| -> Vec<String> {
            let sql = format!("SELECT * FROM {filter}");
            complete(&sql, sql.chars().count(), &tables, 10)
                .1
                .into_iter()
                .filter(|c| c.detail == "table")
                .map(|c| c.label)
                .collect()
        };
        assert_eq!(labels("AB"), ["dbo.ab_2", "dbo.Ünder_ab"]);
        assert_eq!(labels("caf"), ["dbo.café"]);
        assert_eq!(labels("é"), ["dbo.ÉCOLE", "dbo.café"]);
        assert_eq!(labels("ab_2x"), Vec::<String>::new());
    }

    // 1 000 objects of 20 columns each stay under 2 ms, also where the columns of the statement and the
    // substring scan are the work (cargo test --release -- --ignored).
    #[test]
    #[ignore]
    fn a_thousand_objects_complete_in_under_two_milliseconds() {
        let columns: Vec<Item> = (0..20)
            .map(|i| Item {
                name: format!("column_{i}"),
                detail: "int".into(),
            })
            .collect();
        let big: Vec<CatalogObject> = (0..1_000)
            .map(|i| CatalogObject {
                schema: "dbo".into(),
                name: format!("table_{i}"),
                kind: ObjectKind::Table,
                columns: columns.clone(),
            })
            .collect();
        for sql in [
            "SELECT * FROM ",
            "SELECT * FROM table_1 a, table_2 b WHERE umn_1",
            "SELECT * FROM table_1 c WHERE c.",
        ] {
            let started = Instant::now();
            let (_, got) = complete(sql, sql.chars().count(), &big, 20);
            let elapsed = started.elapsed();
            assert_eq!(got.len(), 20, "{sql}");
            assert!(
                elapsed < Duration::from_millis(2),
                "completion of {sql} took {elapsed:?}"
            );
        }
    }
}
