use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use serde::de::IgnoredAny;
use uuid::Uuid;

use crate::app_directories::AppDirectories;
use crate::cache_directives::CacheDirectives;
use crate::cache_entry::CacheEntry;
use crate::cached_answer_file::CachedAnswerFile;
use crate::catalog_manifest::CatalogManifest;

#[derive(Clone)]
pub(crate) struct CatalogCache {
    origin: Uuid,
    origin_folder: Option<PathBuf>,
    answer_bytes: Arc<Mutex<Option<u64>>>,
}

impl CatalogCache {
    const CATALOG_FOLDER: &str = "catalog";
    const MANIFEST_FILE: &str = "current.json";
    const DOCUMENTS_FOLDER: &str = "documents";
    const RELEASES_FOLDER: &str = "releases";
    const ENTRY_EXTENSION: &str = "json";
    const ANSWER_BUDGET_BYTES: u64 = 64 * 1024 * 1024;
    const ANSWER_FLOOR_BYTES: u64 = 48 * 1024 * 1024;
    const TOUCH_AFTER: Duration = Duration::from_secs(60 * 60);

    pub(crate) fn open(base_url: &str) -> Self {
        let origin = Uuid::new_v5(&Uuid::NAMESPACE_URL, base_url.as_bytes());

        Self {
            origin,
            origin_folder: AppDirectories::cache()
                .map(|cache| cache.join(Self::CATALOG_FOLDER).join(origin.to_string())),
            answer_bytes: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn read(&self, entry: &CacheEntry) -> Option<String> {
        let path = self.path_of(entry)?;
        let mut file = File::open(&path).ok()?;
        let modified = file.metadata().and_then(|metadata| metadata.modified()).ok();
        let mut body = String::new();
        let readable = file.read_to_string(&mut body).is_ok() && serde_json::from_str::<IgnoredAny>(&body).is_ok();

        drop(file);

        if !readable {
            drop(fs::remove_file(&path));

            return None;
        }

        if matches!(entry, CacheEntry::Answer { .. })
            && modified.and_then(|modified| modified.elapsed().ok()).is_some_and(|age| age > Self::TOUCH_AFTER)
        {
            Self::touch(&path);
        }

        Some(body)
    }

    pub(crate) fn store(&self, entry: &CacheEntry, body: &str, directives: CacheDirectives) {
        if directives.no_store {
            return;
        }

        match entry {
            CacheEntry::Manifest => self.store_manifest(body),
            CacheEntry::Document { .. } | CacheEntry::Answer { .. } if directives.immutable => {
                self.write(entry, body);
            }
            CacheEntry::Document { .. } | CacheEntry::Answer { .. } => {}
        }
    }

    fn store_manifest(&self, body: &str) {
        let Ok(manifest) = serde_json::from_str::<CatalogManifest>(body) else {
            return;
        };

        if self.read(&CacheEntry::Manifest).as_deref() == Some(body) || self.write(&CacheEntry::Manifest, body) {
            self.prune(&manifest);
        }
    }

    fn write(&self, entry: &CacheEntry, body: &str) -> bool {
        if serde_json::from_str::<IgnoredAny>(body).is_err() {
            return false;
        }

        let Some(path) = self.path_of(entry) else {
            return false;
        };

        if !Self::replace(&path, body) {
            return false;
        }

        if matches!(entry, CacheEntry::Answer { .. }) {
            self.account(body.len() as u64);
        }

        true
    }

    fn prune(&self, manifest: &CatalogManifest) {
        let Some(folder) = &self.origin_folder else {
            return;
        };
        let kept_release = Uuid::parse_str(&manifest.release).ok().map(|release| release.to_string());
        let kept_documents: HashSet<String> = manifest
            .documents
            .elements
            .values()
            .chain([&manifest.documents.reference])
            .map(|name| self.file_name_of(name))
            .collect();

        for (path, name) in Self::children_of(&folder.join(Self::RELEASES_FOLDER)) {
            if !path.is_dir() {
                drop(fs::remove_file(&path));
            } else if kept_release.as_deref().is_none_or(|kept| name.as_str() < kept) {
                drop(fs::remove_dir_all(&path));
            }
        }

        for (path, name) in Self::children_of(&folder.join(Self::DOCUMENTS_FOLDER)) {
            if !kept_documents.contains(&name) {
                drop(fs::remove_file(&path));
            }
        }

        if let Ok(mut total) = self.answer_bytes.lock() {
            *total = None;
        }
    }

    fn account(&self, added_bytes: u64) {
        let Ok(mut total) = self.answer_bytes.lock() else {
            return;
        };
        let bytes = match *total {
            Some(bytes) => bytes + added_bytes,
            None => self.answer_files().iter().map(|file| file.bytes).sum(),
        };

        *total = Some(if bytes > Self::ANSWER_BUDGET_BYTES { self.evict_answers() } else { bytes });
    }

    fn evict_answers(&self) -> u64 {
        let mut files = self.answer_files();
        let mut bytes: u64 = files.iter().map(|file| file.bytes).sum();

        files.sort_by_key(|file| file.modified);

        for file in files {
            if bytes <= Self::ANSWER_FLOOR_BYTES {
                break;
            }

            if fs::remove_file(&file.path).is_ok() {
                bytes = bytes.saturating_sub(file.bytes);
            }
        }

        bytes
    }

    fn answer_files(&self) -> Vec<CachedAnswerFile> {
        let Some(folder) = &self.origin_folder else {
            return Vec::new();
        };
        let mut files = Vec::new();

        for (release_folder, _) in Self::children_of(&folder.join(Self::RELEASES_FOLDER)) {
            let Ok(entries) = fs::read_dir(&release_folder) else {
                continue;
            };

            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();

                if path.extension().is_some_and(|extension| extension == Self::ENTRY_EXTENSION)
                    && let Ok(metadata) = entry.metadata()
                    && let Ok(modified) = metadata.modified()
                {
                    files.push(CachedAnswerFile { path, bytes: metadata.len(), modified });
                }
            }
        }

        files
    }

    fn path_of(&self, entry: &CacheEntry) -> Option<PathBuf> {
        let folder = self.origin_folder.as_ref()?;

        match entry {
            CacheEntry::Manifest => Some(folder.join(Self::MANIFEST_FILE)),
            CacheEntry::Document { name } => Some(folder.join(Self::DOCUMENTS_FOLDER).join(self.file_name_of(name))),
            CacheEntry::Answer { release, path } => {
                let release = Uuid::parse_str(release).ok()?;

                Some(folder.join(Self::RELEASES_FOLDER).join(release.to_string()).join(self.file_name_of(path)))
            }
        }
    }

    fn file_name_of(&self, key: &str) -> String {
        format!("{}.{}", Uuid::new_v5(&self.origin, key.as_bytes()), Self::ENTRY_EXTENSION)
    }

    fn children_of(folder: &Path) -> Vec<(PathBuf, String)> {
        fs::read_dir(folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter_map(|entry| entry.file_name().into_string().ok().map(|name| (entry.path(), name)))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn replace(path: &Path, body: &str) -> bool {
        let Some(folder) = path.parent() else {
            return false;
        };

        if fs::create_dir_all(folder).is_err() {
            return false;
        }

        let temporary = folder.join(format!("{}.tmp", Uuid::new_v4()));
        let written = File::create(&temporary).and_then(|mut file| file.write_all(body.as_bytes()));

        if written.is_ok() && fs::rename(&temporary, path).is_ok() {
            return true;
        }

        drop(fs::remove_file(&temporary));

        false
    }

    fn touch(path: &Path) {
        if let Ok(file) = OpenOptions::new().write(true).open(path) {
            drop(file.set_modified(SystemTime::now()));
        }
    }
}
