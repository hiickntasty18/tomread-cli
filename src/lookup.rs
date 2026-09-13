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
