use crate::Preferences;
use std::{fs, io, path::{Path, PathBuf}};

pub struct SettingsStore {
    directory: PathBuf,
    pub notice: Option<String>,
}

impl SettingsStore {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self { directory: directory.into(), notice: None }
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join("settings.json")
    }

    pub fn load(&mut self) -> Preferences {
        let path = self.path();
        match read(&path) {
            Ok(p) => p,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Preferences::create_default(),
            Err(_) => {
                self.notice = Some("Your saved preferences could not be read. Defaults are active.".into());
                let _ = fs::copy(&path, self.directory.join("settings.json.damaged"));
                Preferences::create_default()
            }
        }
    }

    pub fn save(&mut self, p: &Preferences) -> bool {
        let write = || -> io::Result<()> {
            fs::create_dir_all(&self.directory)?;
            let temporary = self.directory.join("settings.json.tmp");
            fs::write(&temporary, serde_json::to_string_pretty(p)?)?;
            fs::rename(&temporary, self.path())
        };
        let ok = write().is_ok();
        self.notice = (!ok).then(|| "Changes work for this session, but could not be saved. Check access to your app-data folder.".into());
        ok
    }
}

fn read(path: &Path) -> io::Result<Preferences> {
    if fs::metadata(path)?.len() > 64 * 1024 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Settings too large."));
    }
    let text = fs::read_to_string(path)?;
    let mut p: Preferences = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    p.normalize();
    Ok(p)
}
