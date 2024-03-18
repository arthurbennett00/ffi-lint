//! Scan a Rust file for the C ABI surface.
//!
//! 2024: line-based, not syn. The surface we care
//! about has a fixed shape (`#[no_mangle]` on the
//! line before `pub extern "C" fn`), and pulling
//! syn into a lint tool is the wrong tradeoff.
use std::fs;

pub struct Export {
    /// Function name.
    pub name: String,
    /// Whether the preceding lines had a doc comment.
    pub documented: bool,
    /// Line number (1-indexed) for the report.
    pub line: usize,
}

pub struct Surface {
    pub exports: Vec<Export>,
    /// RC_* i32 constants: name -> value.
    pub codes: Vec<(String, i64)>,
}

pub fn scan(path: &str) -> std::io::Result<Surface> {
    let src = fs::read_to_string(path)?;
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Surface {
        exports: vec![],
        codes: vec![],
    };
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if l.contains("#[no_mangle]") {
            // find the fn line within the next 3
            for j in (i + 1)..(i + 4).min(lines.len()) {
                if let Some(name) = fn_name(lines[j]) {
                    out.exports.push(Export {
                        name,
                        documented: has_doc_before(&lines, i),
                        line: j + 1,
                    });
                    break;
                }
            }
        }
        if let Some(code) = code_const(l) {
            out.codes.push(code);
        }
        i += 1;
    }
    Ok(out)
}

fn fn_name(line: &str) -> Option<String> {
    let t = line.trim();
    if !t.starts_with("pub") || !t.contains("extern \"C\"") {
        return None;
    }
    let after = t.split_whitespace().nth(4)?;
    Some(after.trim_end_matches('(').to_string())
}

fn has_doc_before(lines: &[&str], upto: usize) -> bool {
    for l in lines[..upto].iter().rev() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        return t.starts_with("///") || t.starts_with("//!");
    }
    false
}

fn code_const(line: &str) -> Option<(String, i64)> {
    let t = line.trim();
    let start = t.find("pub const RC_")?;
    let rest = &t[start + "pub const ".len()..];
    let (name, val) = rest.split_once("=")?;
    let name = name.trim().to_string();
    let val: i64 = val.trim().parse().ok()?;
    Some((name, val))
}
