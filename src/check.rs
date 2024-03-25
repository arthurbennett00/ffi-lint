//! The check pass: surface vs manifest + internal
//! consistency.
use crate::scan::{scan, Surface};

pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn run(src: &str, manifest: &str) -> Result<Report, String> {
    let s: Surface = scan(src).map_err(|e| e.to_string())?;
    let m = read_manifest(manifest).map_err(|e| e.to_string())?;
    let mut rep = Report {
        errors: vec![],
        warnings: vec![],
    };
    // 1. documented
    for e in &s.exports {
        if !e.documented {
            rep.errors.push(format!(
                "line {}: {} has no doc comment", e.line, e.name));
        }
    }
    // 2/3. manifest membership
    let manifest: std::collections::BTreeSet<String> =
        m.into_iter().collect();
    let exported: std::collections::BTreeSet<String> =
        s.exports.iter().map(|e| e.name.clone()).collect();
    for name in exported.difference(&manifest) {
        rep.errors.push(format!(
            "{} is exported but not in the manifest; \
             update the manifest in this commit", name));
    }
    for name in manifest.difference(&exported) {
        rep.warnings.push(format!(
            "{} is in the manifest but no longer exported \
             (consumers may still call it)", name));
    }
    // 4. unique codes
    let mut seen = std::collections::HashMap::new();
    for (name, val) in &s.codes {
        if let Some(prev) = seen.get(val) {
            rep.errors.push(format!(
                "code {} is shared by {} and {}",
                val, prev, name));
        }
        seen.insert(val, name);
    }
    Ok(rep)
}

fn read_manifest(path: &str) -> std::io::Result<Vec<String>> {
    use std::fs;
    let src = fs::read_to_string(path)?;
    Ok(src
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect())
}
