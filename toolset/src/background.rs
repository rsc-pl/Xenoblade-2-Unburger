//! Xenoblade 2 background voice dialogue editor. This format is independent of BDAT.
use serde_json::{Map, Value};
use std::{collections::{BTreeMap, HashSet}, fs, io::{self, Write}, path::{Path, PathBuf}};

#[derive(Debug, Clone)]
pub struct Cue {
    pub id: String,
    pub speaker_id: String,
    pub speaker_name: String,
    pub tag: String,
    pub duration: Option<f64>,
    pub japanese: String,
    pub family: String,
    pub ira: bool,
}

#[derive(Debug, Clone)]
pub struct Document {
    pub cues: Vec<Cue>,
    pub speakers: Vec<(String, String)>,
    pub source: PathBuf,
    pub destination: PathBuf,
    saved: BTreeMap<String, String>,
    edited: BTreeMap<String, String>,
    source_at_load: Option<Vec<u8>>,
    destination_at_load: Option<Vec<u8>>,
    overlay: Value,
}

fn family_and_variant(id: &str) -> (String, bool) {
    let body = id.strip_prefix("voice_").and_then(|s| s.strip_suffix("_Play"));
    let Some(body) = body else { return (id.to_owned(), false) };
    let (number, ira) = match body.strip_suffix("_ira") {
        Some(stem) => (stem, true),
        None => (body, false),
    };
    let stem = number.trim_end_matches(|c: char| c == 'a' || c == 'b');
    let prefix = stem.get(..stem.len().saturating_sub(2));
    match prefix {
        Some(prefix) if stem.len() >= 3 && stem.chars().all(|c| c.is_ascii_digit()) =>
            (format!("{prefix}{}", if ira { "/ira" } else { "" }), ira),
        _ => (id.to_owned(), ira),
    }
}

impl Document {
    pub fn load(source: &Path, destination: &Path) -> Result<Self, String> {
        if !source.is_absolute() || !destination.is_absolute() {
            return Err("Japanese and translation paths must be absolute".into());
        }
        if source == destination {
            return Err("Japanese reference and English translation must be different files".into());
        }
        if destination.exists() {
            if let (Ok(a), Ok(b)) = (fs::canonicalize(source), fs::canonicalize(destination)) {
                if a == b { return Err("Japanese reference and English output resolve to the same file".into()); }
            }
        }
        let source_bytes = fs::read(source).map_err(|e| format!("Cannot read Japanese reference: {e}"))?;
        let source_json: Value = serde_json::from_slice(&source_bytes).map_err(|e| format!("Invalid Japanese JSON: {e}"))?;
        let speakers_json = source_json.get("speakers").and_then(Value::as_object).ok_or("Missing speakers object")?;
        let cues_json = source_json.get("cues").and_then(Value::as_object).ok_or("Missing cues object")?;
        if cues_json.is_empty() { return Err("Japanese cue list is empty".into()); }
        let mut speakers = Vec::with_capacity(speakers_json.len());
        let mut names = BTreeMap::new();
        for (id, info) in speakers_json {
            let name = info.get("name").and_then(Value::as_str).ok_or_else(|| format!("Missing name for speaker {id}"))?;
            speakers.push((id.clone(), name.to_owned()));
            names.insert(id.clone(), name.to_owned());
        }
        let mut cues = Vec::with_capacity(cues_json.len());
        for (id, data) in cues_json {
            let speaker = data.get("speaker_id").ok_or_else(|| format!("Missing speaker ID for {id}"))?;
            let speaker_id = if let Some(id) = speaker.as_u64() { id.to_string() }
                else if let Some(id) = speaker.as_str() { id.to_owned() }
                else { return Err(format!("Invalid speaker ID for {id}")); };
            let speaker_name = names.get(&speaker_id).ok_or_else(|| format!("Unknown speaker {speaker_id} for {id}"))?.clone();
            let japanese = data.get("text_full").and_then(Value::as_str).ok_or_else(|| format!("Missing text_full for {id}"))?.to_owned();
            let tag = data.get("tag").and_then(Value::as_str).unwrap_or("None").to_owned();
            let duration = data.get("duration_sec").and_then(Value::as_f64);
            let (family, ira) = family_and_variant(id);
            cues.push(Cue { id: id.clone(), speaker_id, speaker_name, tag, duration, japanese, family, ira });
        }
        let destination_at_load = match fs::read(destination) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("Cannot read English translation: {e}")),
        };
        let overlay = match &destination_at_load {
            Some(bytes) => serde_json::from_slice::<Value>(bytes).map_err(|e| format!("Invalid English JSON: {e}"))?,
            None => serde_json::json!({"schema_version": 1, "translations": {}}),
        };
        let items = overlay.get("translations").and_then(Value::as_object).ok_or("English JSON must contain a translations object")?;
        if overlay.get("schema_version").and_then(Value::as_u64) != Some(1) { return Err("Unsupported English translation schema_version".into()); }
        let known: HashSet<&str> = cues.iter().map(|c| c.id.as_str()).collect();
        let mut saved = BTreeMap::new();
        for (id, entry) in items {
            if !known.contains(id.as_str()) { return Err(format!("Translation references unknown cue {id}")); }
            let value = entry.as_str().ok_or_else(|| format!("Translation for {id} is not a string"))?;
            if !value.is_empty() { saved.insert(id.clone(), value.to_owned()); }
        }
        let edited = saved.clone();
        Ok(Self { cues, speakers, source: source.to_path_buf(), destination: destination.to_path_buf(), saved, edited, source_at_load: Some(source_bytes), destination_at_load, overlay })
    }

    pub fn translated(&self) -> usize { self.edited.values().filter(|v| !v.is_empty()).count() }
    pub fn text(&self, id: &str) -> &str { self.edited.get(id).map(|s| s.as_str()).unwrap_or("") }
    pub fn dirty(&self) -> bool { self.edited != self.saved }
    pub fn stage(&mut self, id: &str, value: String) {
        if value.is_empty() { self.edited.remove(id); }
        else { self.edited.insert(id.to_owned(), value); }
    }
    pub fn discard(&mut self) { self.edited.clone_from(&self.saved); }
    pub fn related(&self, index: usize) -> Vec<usize> {
        let Some(selected) = self.cues.get(index) else { return Vec::new() };
        self.cues.iter().enumerate()
            .filter_map(|(i, cue)| (cue.family == selected.family && i != index).then_some(i))
            .collect()
    }
    pub fn save(&mut self) -> Result<usize, String> {
        if !self.dirty() { return Ok(0); }
        let current_source = fs::read(&self.source).map_err(|e| format!("Cannot recheck Japanese reference: {e}"))?;
        if self.source_at_load.as_deref() != Some(current_source.as_slice()) {
            return Err("Japanese reference changed externally; reload before saving".into());
        }
        let current_destination = match fs::read(&self.destination) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("Cannot recheck English translation: {e}")),
        };
        if current_destination != self.destination_at_load {
            return Err("English translation changed externally; reload before saving".into());
        }
        if self.destination.is_symlink() { return Err("Refusing to overwrite an output symlink".into()); }
        let parent = self.destination.parent().ok_or("English translation path has no parent")?;
        if !parent.is_dir() { return Err("English translation destination directory does not exist".into()); }
        let mut new_value = self.overlay.clone();
        let Some(root) = new_value.as_object_mut() else { return Err("Invalid English overlay root".into()); };
        let mut entries = Map::new();
        for cue in &self.cues {
            if let Some(value) = self.edited.get(&cue.id) { entries.insert(cue.id.clone(), Value::String(value.clone())); }
        }
        root.insert("translations".into(), Value::Object(entries));
        let bytes = serde_json::to_vec_pretty(&new_value).map_err(|e| format!("Cannot encode translation: {e}"))?;
        let mut staged = tempfile::NamedTempFile::new_in(parent).map_err(|e| format!("Cannot stage translation: {e}"))?;
        staged.write_all(&bytes).and_then(|_| staged.as_file_mut().sync_all())
            .map_err(|e| format!("Cannot write translation: {e}"))?;
        if self.destination_at_load.is_none() {
            staged.persist_noclobber(&self.destination).map_err(|e| format!("Cannot create translation: {}", e.error))?;
        } else if cfg!(windows) {
            let backup = self.destination.with_extension("json.bak");
            if backup.exists() { return Err("Cannot replace translation: backup path already exists".into()); }
            fs::rename(&self.destination, &backup).map_err(|e| format!("Cannot back up English translation: {e}"))?;
            match staged.persist(&self.destination) {
                Ok(_) => { if let Err(e) = fs::remove_file(&backup) { return Err(format!("Saved translation, but backup could not be removed: {e}")); } }
                Err(e) => {
                    let restore = fs::rename(&backup, &self.destination);
                    return Err(format!("Cannot replace translation: {}; restore: {restore:?}", e.error));
                }
            }
        } else {
            staged.persist(&self.destination).map_err(|e| format!("Cannot replace translation: {}", e.error))?;
        }
        let changed = self.edited.iter().filter(|(id, v)| self.saved.get(*id) != Some(*v)).count()
            + self.saved.keys().filter(|id| !self.edited.contains_key(*id)).count();
        self.saved.clone_from(&self.edited);
        self.overlay = new_value;
        self.destination_at_load = Some(bytes);
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let ja = dir.path().join("ja.json");
        let en = dir.path().join("en.json");
        fs::write(&ja, r#"{"speakers":{"1":{"name":"Speaker A"},"2":{"name":"Speaker B"}},"cues":{"voice_10123401_Play":{"speaker_id":1,"text_full":"first","tag":"Banter"},"voice_10123402_Play":{"speaker_id":2,"text_full":"second"},"voice_10123401_ira_Play":{"speaker_id":1,"text_full":"other"}}}"#).unwrap();
        (dir, ja, en)
    }
    #[test]
    fn preserve_order_and_variant_identity() {
        let (_dir, ja, en) = fixture();
        let mut d = Document::load(&ja, &en).unwrap();
        assert_eq!(d.cues.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), vec!["voice_10123401_Play", "voice_10123402_Play", "voice_10123401_ira_Play"]);
        assert_eq!(d.related(0), vec![1]);
        assert!(d.related(2).is_empty());
        d.stage("voice_10123401_Play", "first EN".into());
        assert_eq!(d.save().unwrap(), 1);
        assert_eq!(Document::load(&ja, &en).unwrap().translated(), 1);
    }
    #[test]
    fn never_overwrite_external_edits_or_japanese() {
        let (_dir, ja, en) = fixture();
        let original = fs::read(&ja).unwrap();
        let mut d = Document::load(&ja, &en).unwrap();
        d.stage("voice_10123401_Play", "EN".into());
        fs::write(&en, "other file").unwrap();
        assert!(d.save().is_err());
        assert_eq!(fs::read(&en).unwrap(), b"other file");
        assert_eq!(fs::read(&ja).unwrap(), original);
    }
    #[test]
    fn reject_unknown_overlay_ids() {
        let (_dir, ja, en) = fixture();
        fs::write(&en, r#"{"schema_version":1,"translations":{"missing":"text"}}"#).unwrap();
        assert!(Document::load(&ja, &en).is_err());
    }
}
