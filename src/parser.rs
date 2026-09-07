//! Parser for the small TOML subset used by archive manifests.
//!
//! Supported: comments, bare and quoted keys, dotted keys, table headers,
//! strings, integers, floats, booleans and single line arrays.

use std::collections::BTreeMap;
use std::fmt;

/// A parsed TOML value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    /// Short label used by the CLI when reporting a key type.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Str(_) => "string",
            Value::Int(_) => "integer",
            Value::Float(_) => "float",
            Value::Bool(_) => "boolean",
            Value::Array(_) => "array",
            Value::Table(_) => "table",
        }
    }

    /// Render the value roughly the way it appeared in the source file.
    pub fn render(&self) -> String {
        match self {
            Value::Str(s) => format!("\"{}\"", s),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Array(items) => {
                let parts: Vec<String> = items.iter().map(Value::render).collect();
                format!("[{}]", parts.join(", "))
            }
            Value::Table(_) => "{table}".to_string(),
        }
    }
}

/// Parse error carrying the 1-based line that failed.
#[derive(Debug, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub detail: String,
}

impl ParseError {
    fn new(line: usize, detail: impl Into<String>) -> Self {
        ParseError { line, detail: detail.into() }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.detail)
    }
}

/// Parse a document into a root table.
pub fn parse(input: &str) -> Result<Value, ParseError> {
    let mut root = BTreeMap::new();
    let mut table: Vec<String> = Vec::new();

    for (idx, raw) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            if line.starts_with("[[") {
                return Err(ParseError::new(line_no, "arrays of tables are not supported"));
            }
            let inner = line
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .ok_or_else(|| ParseError::new(line_no, "unterminated table header"))?;
            table = split_key(inner.trim(), line_no)?;
            continue;
        }
        let (key, rest) = split_assignment(line, line_no)?;
        let mut path = table.clone();
        path.extend(split_key(&key, line_no)?);
        let value = parse_value(rest.trim(), line_no)?;
        insert(&mut root, &path, value, line_no)?;
    }

    Ok(Value::Table(root))
}

fn strip_comment(raw: &str) -> &str {
    let mut quoted = false;
    for (i, ch) in raw.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '#' if !quoted => return &raw[..i],
            _ => {}
        }
    }
    raw
}

fn split_assignment(line: &str, line_no: usize) -> Result<(String, String), ParseError> {
    let mut quoted = false;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '=' if !quoted => {
                return Ok((line[..i].trim().to_string(), line[i + 1..].to_string()));
            }
            _ => {}
        }
    }
    Err(ParseError::new(line_no, "expected `key = value`"))
}

fn split_key(text: &str, line_no: usize) -> Result<Vec<String>, ParseError> {
    let mut parts = Vec::new();
    for piece in text.split('.') {
        let piece = piece.trim().trim_matches('"');
        if piece.is_empty() {
            return Err(ParseError::new(line_no, "empty key segment"));
        }
        parts.push(piece.to_string());
    }
    Ok(parts)
}

fn insert(
    root: &mut BTreeMap<String, Value>,
    path: &[String],
    value: Value,
    line_no: usize,
) -> Result<(), ParseError> {
    let (last, parents) = path
        .split_last()
        .ok_or_else(|| ParseError::new(line_no, "empty key"))?;
    let mut cursor = root;
    for segment in parents {
        let entry = cursor
            .entry(segment.clone())
            .or_insert_with(|| Value::Table(BTreeMap::new()));
        cursor = match entry {
            Value::Table(map) => map,
            _ => {
                return Err(ParseError::new(
                    line_no,
                    format!("key `{}` already holds a value", segment),
                ))
            }
        };
    }
    if cursor.contains_key(last) {
        return Err(ParseError::new(line_no, format!("duplicate key `{}`", last)));
    }
    cursor.insert(last.clone(), value);
    Ok(())
}

fn parse_value(text: &str, line_no: usize) -> Result<Value, ParseError> {
    if text.is_empty() {
        return Err(ParseError::new(line_no, "missing value"));
    }
    if let Some(rest) = text.strip_prefix('"') {
        let body = rest
            .strip_suffix('"')
            .ok_or_else(|| ParseError::new(line_no, "unterminated string"))?;
        return Ok(Value::Str(unescape(body)));
    }
    if let Some(body) = text.strip_prefix('[') {
        let body = body
            .strip_suffix(']')
            .ok_or_else(|| ParseError::new(line_no, "unterminated array"))?;
        let mut items = Vec::new();
        for piece in split_items(body) {
            if piece.trim().is_empty() {
                continue;
            }
            items.push(parse_value(piece.trim(), line_no)?);
        }
        return Ok(Value::Array(items));
    }
    match text {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        _ => {}
    }
    if let Ok(int) = text.parse::<i64>() {
        return Ok(Value::Int(int));
    }
    if let Ok(float) = text.parse::<f64>() {
        return Ok(Value::Float(float));
    }
    Err(ParseError::new(line_no, format!("unsupported value `{}`", text)))
}

fn unescape(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

fn split_items(body: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    let mut depth = 0usize;
    for (i, ch) in body.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '[' if !quoted => depth += 1,
            ']' if !quoted => depth = depth.saturating_sub(1),
            ',' if !quoted && depth == 0 => {
                items.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    items.push(&body[start..]);
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(value: &Value) -> &BTreeMap<String, Value> {
        match value {
            Value::Table(map) => map,
            other => panic!("expected table, got {}", other.type_name()),
        }
    }

    #[test]
    fn reads_table_entries() {
        let doc = parse("[package]\nname = \"archive\"\nversion = 3\n").unwrap();
        let package = table(&doc).get("package").unwrap();
        assert_eq!(package.type_name(), "table");
        assert_eq!(table(package).get("name"), Some(&Value::Str("archive".into())));
    }

    #[test]
    fn reads_dotted_keys_and_arrays() {
        let doc = parse("archive.parts = [\"a\", \"b\"]\n").unwrap();
        let archive = table(&doc).get("archive").unwrap();
        match table(archive).get("parts").unwrap() {
            Value::Array(items) => assert_eq!(items.len(), 2),
            other => panic!("expected array, got {}", other.type_name()),
        }
    }

    #[test]
    fn rejects_duplicate_keys() {
        let err = parse("name = \"a\"\nname = \"b\"\n").unwrap_err();
        assert_eq!(err.line, 2);
        assert!(err.detail.contains("duplicate"));
    }

    #[test]
    fn reports_unterminated_string() {
        let err = parse("name = \"broken\n").unwrap_err();
        assert_eq!(err.line, 1);
    }
}
