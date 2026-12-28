use crate::query::Query;
use std::collections::HashSet;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const MAGIC: &[u8; 8] = b"STRATAI1";

#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub mtime: i64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Index {
    pub root: PathBuf,
    pub records: Vec<Record>,
}

fn take<'a>(data: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    if data.len() < n {
        return None;
    }
    let (head, tail) = data.split_at(n);
    *data = tail;
    Some(head)
}

fn path_from(data: &mut &[u8]) -> Option<PathBuf> {
    let len = u32::from_le_bytes(take(data, 4)?.try_into().ok()?) as usize;
    Some(PathBuf::from(std::ffi::OsString::from_vec(take(data, len)?.to_vec())))
}

fn put_path(out: &mut impl Write, path: &Path) -> std::io::Result<()> {
    let bytes = path.as_os_str().as_bytes();
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(bytes)
}

impl Index {
    pub fn build(root: &Path, cancelled: &AtomicBool) -> Option<Self> {
        let query = Query::default();
        let mut records = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            if cancelled.load(Ordering::Relaxed) {
                return None;
            }
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                if query.skips(&entry.file_name().to_string_lossy()) {
                    continue;
                }
                let Ok(meta) = entry.metadata() else { continue };
                let path = entry.path();
                if meta.is_dir() {
                    stack.push(path.clone());
                }
                records.push(Record { path, is_dir: meta.is_dir(), size: meta.len(), mtime: meta.mtime() });
            }
        }
        Some(Self { root: root.to_path_buf(), records })
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = file.with_extension("tmp");
        let mut out = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        out.write_all(MAGIC)?;
        put_path(&mut out, &self.root)?;
        for r in &self.records {
            put_path(&mut out, &r.path)?;
            out.write_all(&[r.is_dir as u8])?;
            out.write_all(&r.size.to_le_bytes())?;
            out.write_all(&r.mtime.to_le_bytes())?;
        }
        out.flush()?;
        std::fs::rename(tmp, file)
    }

    pub fn load(file: &Path) -> Option<Self> {
        let bytes = std::fs::read(file).ok()?;
        let mut data = bytes.as_slice();
        if take(&mut data, MAGIC.len())? != MAGIC {
            return None;
        }
        let root = path_from(&mut data)?;
        let mut records = Vec::new();
        while !data.is_empty() {
            let path = path_from(&mut data)?;
            let is_dir = take(&mut data, 1)?[0] != 0;
            let size = u64::from_le_bytes(take(&mut data, 8)?.try_into().ok()?);
            let mtime = i64::from_le_bytes(take(&mut data, 8)?.try_into().ok()?);
            records.push(Record { path, is_dir, size, mtime });
        }
        Some(Self { root, records })
    }

    pub fn search(&self, query: &Query, limit: usize) -> Vec<PathBuf> {
        let mut found: Vec<(u8, usize, &Path)> = self
            .records
            .iter()
            .filter_map(|r| query.matches(&r.path, r.is_dir, r.size, r.mtime).map(|rank| (rank, r.path.components().count(), r.path.as_path())))
            .collect();
        found.sort();
        found.truncate(limit);
        found.into_iter().map(|(_, _, p)| p.to_path_buf()).collect()
    }

    pub fn indexable(&self, path: &Path) -> bool {
        let query = Query::default();
        path.strip_prefix(&self.root)
            .is_ok_and(|rest| rest.components().count() > 0 && !rest.components().any(|c| query.skips(&c.as_os_str().to_string_lossy())))
    }

    pub fn directories(&self) -> impl Iterator<Item = &Path> {
        std::iter::once(self.root.as_path()).chain(self.records.iter().filter(|r| r.is_dir).map(|r| r.path.as_path()))
    }

    pub fn apply(&mut self, changed: &HashSet<PathBuf>) -> Vec<PathBuf> {
        let known: HashSet<PathBuf> = self.records.iter().filter(|r| r.is_dir && changed.contains(&r.path)).map(|r| r.path.clone()).collect();
        let gone: Vec<&PathBuf> = changed.iter().filter(|p| p.symlink_metadata().is_err()).collect();
        self.records.retain(|r| !changed.contains(&r.path) && !gone.iter().any(|g| r.path.starts_with(g)));
        let mut added_directories = Vec::new();
        let mut present: HashSet<PathBuf> = HashSet::new();
        for path in changed {
            let Ok(meta) = path.symlink_metadata() else { continue };
            if !self.indexable(path) {
                continue;
            }
            present.insert(path.clone());
            self.records.push(Record { path: path.clone(), is_dir: meta.is_dir(), size: meta.len(), mtime: meta.mtime() });
            if meta.is_dir() && !known.contains(path) {
                added_directories.push(path.clone());
                if let Some(tree) = Self::build(path, &AtomicBool::new(false)) {
                    added_directories.extend(tree.records.iter().filter(|r| r.is_dir).map(|r| r.path.clone()));
                    self.records.retain(|r| !r.path.starts_with(path) || r.path == *path);
                    self.records.extend(tree.records);
                }
            }
        }
        added_directories
    }

    pub fn covers(&self, query: &Query) -> bool {
        !query.include_hidden && !query.include_noise && query.scope_path.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("strata-index-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root/sub")).unwrap();
        std::fs::write(dir.join("root/sub/report.pdf"), "x").unwrap();
        std::fs::write(dir.join("root/.secret"), "x").unwrap();
        dir
    }

    #[test]
    fn survives_a_round_trip_and_finds_files() {
        let d = scratch("round");
        let index = Index::build(&d.join("root"), &AtomicBool::new(false)).unwrap();
        index.save(&d.join("index")).unwrap();
        assert_eq!(Index::load(&d.join("index")).unwrap(), index);
        assert_eq!(index.search(&Query::parse("ext:pdf"), 10), vec![d.join("root/sub/report.pdf")]);
        assert!(index.search(&Query::parse("secret"), 10).is_empty());
    }

    #[test]
    fn follows_creations_moves_and_deletions() {
        let d = scratch("apply");
        let root = d.join("root");
        let mut index = Index::build(&root, &AtomicBool::new(false)).unwrap();
        std::fs::create_dir(root.join("new")).unwrap();
        std::fs::write(root.join("new/inside.txt"), "x").unwrap();
        let watched = index.apply(&HashSet::from([root.join("new")]));
        assert_eq!(watched, vec![root.join("new")]);
        assert_eq!(index.search(&Query::parse("inside"), 10), vec![root.join("new/inside.txt")]);
        std::fs::rename(root.join("sub"), root.join("renamed")).unwrap();
        index.apply(&HashSet::from([root.join("sub"), root.join("renamed")]));
        assert_eq!(index.search(&Query::parse("report"), 10), vec![root.join("renamed/report.pdf")]);
        std::fs::remove_dir_all(root.join("new")).unwrap();
        index.apply(&HashSet::from([root.join("new")]));
        assert!(index.search(&Query::parse("inside"), 10).is_empty());
    }

    #[test]
    fn rejects_truncated_files() {
        let d = scratch("broken");
        let index = Index::build(&d.join("root"), &AtomicBool::new(false)).unwrap();
        index.save(&d.join("index")).unwrap();
        let mut bytes = std::fs::read(d.join("index")).unwrap();
        bytes.truncate(bytes.len() - 3);
        std::fs::write(d.join("index"), bytes).unwrap();
        assert_eq!(Index::load(&d.join("index")), None);
    }
}
