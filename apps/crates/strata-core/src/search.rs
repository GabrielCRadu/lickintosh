use crate::query::Query;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

fn walk(root: &Path, cancelled: &AtomicBool, mut visit: impl FnMut(&std::fs::DirEntry, &std::fs::Metadata)) {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            visit(&entry, &meta);
            if meta.is_dir() {
                stack.push(entry.path());
            }
        }
    }
}

pub fn largest(root: &Path, count: usize, cancelled: &AtomicBool) -> Vec<PathBuf> {
    let mut files: Vec<(u64, PathBuf)> = Vec::new();
    walk(root, cancelled, |entry, meta| {
        if meta.is_file() {
            files.push((meta.len(), entry.path()));
            if files.len() >= count.saturating_mul(8) {
                files.sort_by(|a, b| b.0.cmp(&a.0));
                files.truncate(count);
            }
        }
    });
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.truncate(count);
    files.into_iter().map(|(_, p)| p).collect()
}

pub fn by_name(root: &Path, text: &str, limit: usize, cancelled: &AtomicBool) -> Vec<PathBuf> {
    let query = Query::parse(text);
    let root = query.scope_path.as_ref().map(PathBuf::from).unwrap_or_else(|| root.to_path_buf());
    let mut found: Vec<(u8, usize, PathBuf)> = Vec::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        if cancelled.load(Ordering::Relaxed) {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            if query.skips(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let Ok(kind) = entry.file_type() else { continue };
            let path = entry.path();
            let (size, mtime) = if query.needs_metadata() {
                let Ok(meta) = entry.metadata() else { continue };
                (meta.len(), meta.mtime())
            } else {
                (0, 0)
            };
            if let Some(rank) = query.matches(&path, kind.is_dir(), size, mtime) {
                found.push((rank, path.components().count(), path.clone()));
            }
            if kind.is_dir() {
                stack.push(path);
            }
        }
    }
    found.sort();
    found.truncate(limit);
    found.into_iter().map(|(_, _, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("strata-search-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        dir
    }

    #[test]
    fn largest_returns_biggest_first() {
        let d = scratch("large");
        std::fs::write(d.join("small"), "x").unwrap();
        std::fs::write(d.join("sub/big"), "xxxxxxxx").unwrap();
        std::fs::write(d.join("mid"), "xxxx").unwrap();
        assert_eq!(largest(&d, 2, &AtomicBool::new(false)), vec![d.join("sub/big"), d.join("mid")]);
    }

    #[test]
    fn exact_name_ranks_before_partial() {
        let d = scratch("name");
        std::fs::write(d.join("note-old"), "").unwrap();
        std::fs::write(d.join("sub/note"), "").unwrap();
        assert_eq!(by_name(&d, "Note", 10, &AtomicBool::new(false))[0], d.join("sub/note"));
    }
}
