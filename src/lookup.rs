//! Dotted key resolution over a parsed document.

use crate::parser::Value;

/// Walk a dotted path such as `archive.owner.team` and return the value.
///
/// Numeric segments index into arrays, so `archive.parts.0` works too.
pub fn resolve<'a>(root: &'a Value, path: &str) -> Result<&'a Value, String> {
    let mut cursor = root;
    for segment in path.split('.') {
        if segment.is_empty() {
            return Err(format!("empty segment in `{}`", path));
        }
        cursor = match cursor {
            Value::Table(map) => map
                .get(segment)
                .ok_or_else(|| format!("no key `{}` in `{}`", segment, path))?,
            Value::Array(items) => {
                let index: usize = segment
                    .parse()
                    .map_err(|_| format!("`{}` is not an array index", segment))?;
                items
                    .get(index)
                    .ok_or_else(|| format!("index {} out of range in `{}`", index, path))?
            }
            other => {
                return Err(format!(
                    "cannot descend into {} at `{}`",
                    other.type_name(),
                    segment
                ))
            }
        };
    }
    Ok(cursor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn finds_nested_key() {
        let doc = parse("[archive.owner]\nteam = \"storage\"\n").unwrap();
        let value = resolve(&doc, "archive.owner.team").unwrap();
        assert_eq!(value.render(), "\"storage\"");
    }

    #[test]
    fn indexes_into_arrays() {
        let doc = parse("parts = [\"a\", \"b\"]\n").unwrap();
        assert_eq!(resolve(&doc, "parts.1").unwrap().render(), "\"b\"");
    }

    #[test]
    fn reports_missing_key() {
        let doc = parse("name = \"x\"\n").unwrap();
        assert!(resolve(&doc, "missing").is_err());
    }

    #[test]
    fn rejects_out_of_range_index() {
        let doc = parse("parts = [\"a\"]\n").unwrap();
        assert!(resolve(&doc, "parts.4").is_err());
    }

    #[test]
    fn rejects_scalar_descent() {
        let doc = parse("name = \"x\"\n").unwrap();
        assert!(resolve(&doc, "name.inner").is_err());
    }
}
