use crate::index::Index;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

const SETTLE: Duration = Duration::from_millis(400);
const SAVE_EVERY: Duration = Duration::from_secs(60);

enum Message {
    Look(PathBuf),
    Changed(PathBuf),
    Rebuilt(Index),
}

#[derive(Clone)]
pub struct Service {
    sender: Sender<Message>,
    pub index: Arc<RwLock<Option<Index>>>,
    pub touched: Arc<Mutex<HashSet<PathBuf>>>,
}

impl Service {
    pub fn start(root: PathBuf, file: PathBuf, wake: impl Fn() + Send + 'static) -> Self {
        let (sender, inbox) = channel::<Message>();
        let index: Arc<RwLock<Option<Index>>> = Arc::default();
        let touched: Arc<Mutex<HashSet<PathBuf>>> = Arc::default();
        let service = Self { sender: sender.clone(), index: index.clone(), touched: touched.clone() };
        let events = sender.clone();
        let build = sender;
        let (path, cache) = (root.clone(), file.clone());
        let stored = index.clone();
        std::thread::spawn(move || {
            if let Some(old) = Index::load(&cache)
                && old.root == path
                && let Ok(mut slot) = stored.write()
            {
                *slot = Some(old);
            }
            if let Some(fresh) = Index::build(&path, &AtomicBool::new(false)) {
                let _ = fresh.save(&cache);
                let _ = build.send(Message::Rebuilt(fresh));
            }
        });
        std::thread::spawn(move || {
            let handler = move |result: notify::Result<notify::Event>| {
                if let Ok(event) = result
                    && !matches!(event.kind, EventKind::Access(_))
                {
                    for p in event.paths {
                        let _ = events.send(Message::Changed(p));
                    }
                }
            };
            let mut watcher: Option<RecommendedWatcher> = notify::recommended_watcher(handler).ok();
            let mut watched: HashSet<PathBuf> = HashSet::new();
            let mut watch = |dir: PathBuf, watched: &mut HashSet<PathBuf>| {
                if let Some(w) = watcher.as_mut()
                    && !watched.contains(&dir)
                    && w.watch(&dir, RecursiveMode::NonRecursive).is_ok()
                {
                    watched.insert(dir);
                }
            };
            let mut pending: HashSet<PathBuf> = HashSet::new();
            let (mut first, mut saved, mut dirty) = (Instant::now(), Instant::now(), false);
            loop {
                match inbox.recv_timeout(SETTLE) {
                    Ok(Message::Look(dir)) => watch(dir, &mut watched),
                    Ok(Message::Changed(p)) => {
                        if pending.is_empty() {
                            first = Instant::now();
                        }
                        pending.insert(p);
                    }
                    Ok(Message::Rebuilt(fresh)) => {
                        for dir in fresh.directories() {
                            watch(dir.to_path_buf(), &mut watched);
                        }
                        if let Ok(mut slot) = index.write() {
                            *slot = Some(fresh);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                if !pending.is_empty() && first.elapsed() >= SETTLE {
                    let batch = std::mem::take(&mut pending);
                    watched.retain(|d| d.is_dir());
                    if let Ok(mut slot) = index.write()
                        && let Some(current) = slot.as_mut()
                    {
                        let relevant: HashSet<PathBuf> = batch.iter().filter(|p| current.indexable(p)).cloned().collect();
                        if !relevant.is_empty() {
                            for dir in current.apply(&relevant) {
                                watch(dir, &mut watched);
                            }
                            dirty = true;
                        }
                    }
                    if let Ok(mut dirs) = touched.lock() {
                        dirs.extend(batch.iter().filter_map(|p| p.parent().map(PathBuf::from)));
                    }
                    wake();
                }
                if dirty && saved.elapsed() >= SAVE_EVERY {
                    if let Ok(slot) = index.read()
                        && let Some(current) = slot.as_ref()
                    {
                        let _ = current.save(&file);
                    }
                    (saved, dirty) = (Instant::now(), false);
                }
            }
        });
        service
    }

    pub fn look(&self, dir: PathBuf) {
        let _ = self.sender.send(Message::Look(dir));
    }

    pub fn take_touched(&self) -> HashSet<PathBuf> {
        self.touched.lock().map(|mut s| std::mem::take(&mut *s)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_files_reach_the_index() {
        let d = std::env::temp_dir().join(format!("strata-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("root")).unwrap();
        let service = Service::start(d.join("root"), d.join("index"), || {});
        let found = |wanted: bool| {
            (0..100).any(|_| {
                std::thread::sleep(Duration::from_millis(100));
                let has = service.index.read().unwrap().as_ref().map(|i| !i.search(&crate::query::Query::parse("later"), 5).is_empty());
                has == Some(wanted)
            })
        };
        assert!(found(false));
        std::thread::sleep(Duration::from_millis(500));
        std::fs::write(d.join("root/later.txt"), "x").unwrap();
        assert!(found(true));
        assert!(service.take_touched().contains(&d.join("root")));
    }
}
