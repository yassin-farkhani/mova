//! Watches the Mova folder while the app is open, so a change shows up without a
//! rescan of everything.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use notify_debouncer_full::notify::event::ModifyKind;
use notify_debouncer_full::notify::{self, EventKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{Config, DebounceEventResult, Debouncer, NoCache, new_debouncer_opt};

use super::walk::is_subtitle;
use super::worker::Job;
use crate::error::Result;
use crate::settings::{MOVIES, SHOWS};

/// How long things have to be quiet: copying a season touches many files.
const QUIET: Duration = Duration::from_secs(2);

pub struct FolderWatcher {
    pub root: PathBuf,
    /// Stops watching when dropped.
    _debouncer: Debouncer<RecommendedWatcher, NoCache>,
}

impl FolderWatcher {
    pub fn start(root: &Path, send: impl Fn(Job) + Send + 'static) -> Result<Self> {
        let base = root.to_owned();
        let handler = move |result: DebounceEventResult| {
            let events = result.unwrap_or_else(|_| {
                // Some changes were lost: look at everything.
                send(Job::ScanAll);
                vec![]
            });
            for job in jobs(&base, events.iter().map(|e| &e.event)) {
                send(job);
            }
        };
        let mut debouncer = new_debouncer_opt(
            Config::default().with_timeout(QUIET),
            handler,
            NoCache::new(),
        )?;
        debouncer.watch(root, RecursiveMode::Recursive)?;
        Ok(Self {
            root: root.to_owned(),
            _debouncer: debouncer,
        })
    }
}

/// What to read again after some events.
fn jobs<'a>(root: &Path, events: impl Iterator<Item = &'a notify::Event>) -> Vec<Job> {
    let mut entries = BTreeSet::new();
    for event in events {
        if event.need_rescan() {
            return vec![Job::ScanAll];
        }
        if matches!(event.kind, EventKind::Access(_)) {
            continue;
        }
        for path in &event.paths {
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            let parts: Vec<&str> = relative
                .components()
                .filter_map(|part| match part {
                    Component::Normal(name) => name.to_str(),
                    _ => None,
                })
                .collect();
            match parts.as_slice() {
                [MOVIES | SHOWS] => {
                    // A folder is also "modified" when something inside it is,
                    // and that has an event of its own.
                    let itself = !matches!(event.kind, EventKind::Modify(kind)
                        if !matches!(kind, ModifyKind::Name(_)));
                    if itself {
                        return vec![Job::ScanAll];
                    }
                }
                // It belongs to a movie with a similar name.
                [MOVIES, name] if is_subtitle(name) => return vec![Job::ScanAll],
                [section @ (MOVIES | SHOWS), name, ..] => {
                    entries.insert(format!("{section}/{name}"));
                }
                _ => {}
            }
        }
    }
    entries.into_iter().map(Job::ScanEntry).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use notify::event::{CreateKind, DataChange, RemoveKind, RenameMode};

    use super::*;
    use crate::testing::TempDir;

    fn after(events: &[(EventKind, &[&str])]) -> Vec<Job> {
        let root = Path::new("C:\\Mova");
        let events: Vec<notify::Event> = events
            .iter()
            .map(|(kind, paths)| notify::Event {
                paths: paths.iter().map(|p| root.join(p)).collect(),
                ..notify::Event::new(*kind)
            })
            .collect();
        jobs(root, events.iter())
    }

    const CREATED: EventKind = EventKind::Create(CreateKind::Any);
    const REMOVED: EventKind = EventKind::Remove(RemoveKind::Any);
    const MODIFIED: EventKind = EventKind::Modify(ModifyKind::Data(DataChange::Any));
    const RENAMED: EventKind = EventKind::Modify(ModifyKind::Name(RenameMode::Both));

    fn entries(jobs: &[Job]) -> Vec<&str> {
        jobs.iter()
            .map(|job| match job {
                Job::ScanEntry(key) => key.as_str(),
                _ => "everything",
            })
            .collect()
    }

    #[test]
    fn reads_again_only_what_changed() {
        let changes = after(&[
            (CREATED, &["Shows\\A\\S1\\1.mkv"]),
            (MODIFIED, &["Shows\\A\\S1"]),
            (MODIFIED, &["Shows"]),
            (RENAMED, &["Movies\\Old", "Movies\\New"]),
            (REMOVED, &["Movies\\B.mkv"]),
            (CREATED, &["Other\\C.mkv"]),
        ]);
        assert_eq!(
            entries(&changes),
            ["Movies/B.mkv", "Movies/New", "Movies/Old", "Shows/A"]
        );
    }

    #[test]
    fn reads_everything_when_it_cannot_tell() {
        assert_eq!(entries(&after(&[(REMOVED, &["Movies"])])), ["everything"]);
        let subtitle: (EventKind, &[&str]) = (CREATED, &["Movies\\A.en.srt"]);
        assert_eq!(entries(&after(&[subtitle])), ["everything"]);
        assert!(after(&[(MODIFIED, &["Movies"])]).is_empty());
    }

    #[test]
    fn notices_a_new_file() {
        let dir = TempDir::new();
        dir.file("Shows/A/S1/1.mkv");
        let (sender, jobs) = mpsc::channel();
        let watcher = FolderWatcher::start(dir.path(), move |job| {
            let _ = sender.send(job);
        });
        dir.file("Shows/A/S1/2.mkv");
        let job = jobs.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(entries(&[job]), ["Shows/A"]);
        drop(watcher);
    }
}
