//! Read-only, disk-backed archive index. Full JSON records and image originals never live in
//! the index: a page is materialized on the archive worker and released when it is replaced.
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Span {
    pub offset: u64,
    pub bytes: u64,
}

pub(crate) struct Record<M> {
    pub source: Span,
    pub patch: Option<Span>,
    pub meta: M,
}

pub(crate) struct Store<M> {
    pub records: Vec<Record<M>>,
    pub epoch: u64,
    offset: u64,
    prefix: Vec<u8>,
    boundary: Vec<u8>,
    created: Option<std::time::SystemTime>,
    deleted: HashMap<String, Vec<usize>>,
    patches: HashMap<String, Span>,
}

impl<M> Default for Store<M> {
    fn default() -> Self {
        Self {
            records: Vec::new(),
            epoch: 0,
            offset: 0,
            prefix: Vec::new(),
            boundary: Vec::new(),
            created: None,
            deleted: HashMap::new(),
            patches: HashMap::new(),
        }
    }
}

fn apply_media(row: &mut Value, patch: &Value) {
    for field in ["attachments", "embeds"] {
        if patch[field].is_array() {
            row["message"][field] = patch[field].clone();
        }
    }
    if patch["archived_avatar"].is_string() {
        row["archived_avatar"] = patch["archived_avatar"].clone();
    }
}

fn id(row: &Value) -> Option<String> {
    row["id"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| row["id"].as_u64().map(|id| id.to_string()))
}

impl<M> Store<M> {
    pub fn invalidate(&mut self) {
        self.reset();
    }

    fn reset(&mut self) {
        let epoch = self.epoch.wrapping_add(1);
        *self = Self::default();
        self.epoch = epoch;
    }

    /// Index complete appended lines, keeping incomplete tails for the next poll. Rebuild on
    /// truncation/replacement; the source is opened read-only and never rewritten.
    pub fn refresh(
        &mut self,
        path: &Path,
        mut metadata: impl FnMut(&Value) -> M,
    ) -> Result<bool, String> {
        let mut file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let changed = !self.records.is_empty();
                if changed {
                    self.reset();
                }
                return Ok(changed);
            }
            Err(error) => return Err(error.to_string()),
        };
        let stat = file.metadata().map_err(|e| e.to_string())?;
        let end = stat.len();
        let created = stat.created().ok();
        let mut prefix = vec![0; end.min(64) as usize];
        file.read_exact(&mut prefix).map_err(|e| e.to_string())?;
        let mut boundary = vec![0; self.boundary.len()];
        let boundary_matches = end >= self.offset && {
            file.seek(SeekFrom::Start(
                self.offset.saturating_sub(boundary.len() as u64),
            ))
            .map_err(|e| e.to_string())?;
            file.read_exact(&mut boundary).map_err(|e| e.to_string())?;
            boundary == self.boundary
        };
        let reset = !boundary_matches
            || !prefix.starts_with(&self.prefix)
            || (self.created.is_some() && self.created != created);
        if reset {
            self.reset();
        }
        self.prefix = prefix;
        self.created = created;
        let old_offset = self.offset;
        let mut reader = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
        reader
            .seek(SeekFrom::Start(self.offset))
            .map_err(|e| e.to_string())?;
        let mut line = String::new();
        while self.offset < end {
            line.clear();
            let bytes = reader.read_line(&mut line).map_err(|e| e.to_string())?;
            if bytes == 0 || !line.ends_with('\n') {
                break;
            }
            let source = Span {
                offset: self.offset,
                bytes: bytes as u64,
            };
            self.offset += bytes as u64;
            let Ok(mut row) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let key = id(&row);
            if row["kind"] == "media-cache" {
                if let Some(key) = key {
                    self.patches.insert(key.clone(), source);
                    if let Some(indices) = self.deleted.get(&key) {
                        for &index in indices {
                            let record = &mut self.records[index];
                            let mut original = read(&mut file, record.source)?;
                            apply_media(&mut original, &row);
                            record.meta = metadata(&original);
                            record.patch = Some(source);
                        }
                    }
                }
                continue;
            }
            let mut patch = None;
            if matches!(row["kind"].as_str(), Some("deleted" | "edited"))
                && let Some(key) = key
            {
                if let Some(&saved) = self.patches.get(&key) {
                    let media = read(&mut file, saved)?;
                    apply_media(&mut row, &media);
                    patch = Some(saved);
                }
                self.deleted
                    .entry(key)
                    .or_default()
                    .push(self.records.len());
            }
            self.records.push(Record {
                source,
                patch,
                meta: metadata(&row),
            });
        }
        self.boundary.resize(self.offset.min(64) as usize, 0);
        file.seek(SeekFrom::Start(self.offset - self.boundary.len() as u64))
            .map_err(|e| e.to_string())?;
        file.read_exact(&mut self.boundary)
            .map_err(|e| e.to_string())?;
        Ok(reset || old_offset != self.offset)
    }

    pub fn row(&self, file: &mut File, index: usize) -> Result<(Value, Span, bool), String> {
        let record = self
            .records
            .get(index)
            .ok_or("archive record is unavailable")?;
        let mut row = read(file, record.source)?;
        if let Some(source) = record.patch {
            let patch = read(file, source)?;
            apply_media(&mut row, &patch);
            Ok((row, source, true))
        } else {
            Ok((row, record.source, false))
        }
    }
}

pub(crate) fn read(file: &mut File, span: Span) -> Result<Value, String> {
    if span.bytes > 128 * 1024 * 1024 || span.offset.checked_add(span.bytes).is_none() {
        return Err("archive record is too large".into());
    }
    file.seek(SeekFrom::Start(span.offset))
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(span.bytes)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn explicit_invalidation_discards_old_spans_and_reindexes_even_an_unchanged_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        std::fs::write(&path, b"{\"id\":\"1\"}\n").unwrap();
        let mut store = super::Store::default();
        store.refresh(&path, |_| ()).unwrap();
        let epoch = store.epoch;
        store.invalidate();
        assert!(store.records.is_empty());
        assert_ne!(store.epoch, epoch);
        assert!(store.refresh(&path, |_| ()).unwrap());
        assert_eq!(store.records.len(), 1);
        assert_eq!(store.records[0].source.offset, 0);
    }

    use super::*;
    use std::io::Write;

    #[test]
    fn incremental_index_handles_patches_partial_tails_and_truncation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        let first = "{\"id\":\"1\",\"kind\":\"deleted\",\"content\":\"first\"}\n";
        std::fs::write(&path, format!("{first}{{\"kind\":")).unwrap();
        let mut store = Store::default();
        let meta = |row: &Value| row["content"].as_str().unwrap_or("").to_owned();
        store.refresh(&path, meta).unwrap();
        assert_eq!(store.records.len(), 1);
        let mut append = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        writeln!(append, "\"edited\",\"content\":\"second\"}}").unwrap();
        writeln!(append, "{{\"id\":\"1\",\"kind\":\"media-cache\",\"attachments\":[{{\"archived_data\":\"data:image/png;base64,AQID\"}}]}}").unwrap();
        store.refresh(&path, meta).unwrap();
        assert_eq!(store.records.len(), 2);
        let (row, _, patched) = store.row(&mut File::open(&path).unwrap(), 0).unwrap();
        assert!(patched);
        assert_eq!(row["content"], "first");
        assert_eq!(
            row["message"]["attachments"][0]["archived_data"],
            "data:image/png;base64,AQID"
        );
        std::fs::write(
            &path,
            "{\"kind\":\"deleted\",\"content\":\"replacement\"}\n",
        )
        .unwrap();
        store.refresh(&path, meta).unwrap();
        assert_eq!(store.records.len(), 1);
        assert_eq!(store.records[0].meta, "replacement");
    }

    #[test]
    fn replacement_with_same_prefix_and_size_invalidates_the_page_epoch() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        let prefix = format!(
            "{{\"padding\":\"{}\",\"kind\":\"deleted\",\"content\":",
            "x".repeat(100)
        );
        std::fs::write(&path, format!("{prefix}\"old\"}}\n")).unwrap();
        let mut store = Store::default();
        let metadata = |row: &Value| row["content"].as_str().unwrap().to_owned();
        store.refresh(&path, metadata).unwrap();
        let epoch = store.epoch;
        std::fs::write(&path, format!("{prefix}\"new\"}}\n")).unwrap();
        assert!(store.refresh(&path, metadata).unwrap());
        assert_ne!(store.epoch, epoch);
        assert_eq!(store.records.len(), 1);
        assert_eq!(store.records[0].meta, "new");
    }
}
