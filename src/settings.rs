use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io, path::PathBuf};

pub const PRESETS: &[(&str, &[&str])] = &[
    ("Version control", &[".git", ".hg", ".svn"]),
    ("JavaScript dependencies", &["node_modules"]),
    (
        "Python environments and caches",
        &[
            ".venv",
            "__pycache__",
            ".pytest_cache",
            ".mypy_cache",
            ".ruff_cache",
        ],
    ),
    (
        "Build output",
        &["target", "dist", "build", ".next", ".nuxt"],
    ),
];

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub gitignore: bool,
    pub presets: Vec<bool>,
    pub custom: BTreeSet<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            gitignore: true,
            presets: vec![true, true, true, false],
            custom: Default::default(),
        }
    }
}
fn path() -> io::Result<PathBuf> {
    Ok(dirs::config_dir()
        .ok_or_else(|| io::Error::other("Cannot locate settings folder"))?
        .join("CleanCopy")
        .join("settings.json"))
}
impl Settings {
    pub fn load() -> io::Result<Self> {
        match fs::read(path()?) {
            Ok(data) => {
                let mut config: Self = serde_json::from_slice(&data)?;
                config.presets.resize(PRESETS.len(), false);
                Ok(config)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self) -> io::Result<()> {
        let path = path()?;
        let parent = path.parent().unwrap();
        fs::create_dir_all(parent)?;
        let file = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(file.as_file(), self)?;
        file.persist(path)?;
        Ok(())
    }
    pub fn names(&self) -> BTreeSet<&str> {
        PRESETS
            .iter()
            .zip(&self.presets)
            .filter(|(_, enabled)| **enabled)
            .flat_map(|((_, names), _)| names.iter().copied())
            .chain(self.custom.iter().map(String::as_str))
            .collect()
    }
}
