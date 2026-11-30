use crate::settings::Settings;
use ignore::WalkBuilder;
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

fn link_like(path: &Path) -> io::Result<bool> {
    let meta = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        Ok(meta.file_attributes() & 0x400 != 0)
    }
    #[cfg(not(windows))]
    {
        Ok(meta.is_symlink())
    }
}

pub struct Report {
    pub output: PathBuf,
    pub files: u64,
    pub bytes: u64,
}

pub fn run(source: &Path, destination: &Path, config: &Settings) -> io::Result<Report> {
    if link_like(source)? {
        return Err(io::Error::other("Select a real source folder."));
    }
    let source = source.canonicalize()?;
    let destination = destination.canonicalize()?;
    if !source.is_dir() || !destination.is_dir() {
        return Err(io::Error::other("Source and destination must be folders."));
    }
    if destination.starts_with(&source) {
        return Err(io::Error::other(
            "Choose a destination outside the source folder.",
        ));
    }
    let name = source
        .file_name()
        .ok_or_else(|| io::Error::other("Select a folder below the drive root."))?;
    let mut walk = WalkBuilder::new(&source);
    walk.standard_filters(false)
        .git_ignore(config.gitignore)
        .require_git(false)
        .parents(false)
        .follow_links(false);
    let names = config.names();
    let excluded: std::collections::HashSet<OsString> =
        names.into_iter().map(OsString::from).collect();
    walk.filter_entry(move |entry| {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if entry
                .metadata()
                .is_ok_and(|m| m.file_attributes() & 0x400 != 0)
            {
                return false;
            }
        }
        entry.depth() == 0
            || !(excluded.contains(entry.file_name())
                && (entry.file_type().is_some_and(|t| t.is_dir()) || entry.file_name() == ".git"))
    });

    // Reserving with mkdir also prevents two copies from choosing the same name.
    let mut index = 1u64;
    let output = loop {
        let mut candidate = name.to_owned();
        if index > 1 {
            candidate.push(format!(" ({index})"));
        }
        let path = destination.join(candidate);
        match fs::create_dir(&path) {
            Ok(()) => break path,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => index += 1,
            Err(e) => return Err(e),
        }
    };
    let mut report = Report {
        output: output.clone(),
        files: 0,
        bytes: 0,
    };
    let mut transfer = || -> io::Result<()> {
        for entry in walk.build() {
            let entry = entry.map_err(io::Error::other)?;
            if let Some(e) = entry.error() {
                return Err(io::Error::other(e.to_string()));
            }
            if entry.depth() == 0 {
                continue;
            }
            let path = entry.path();
            let target = output.join(path.strip_prefix(&source).unwrap());
            let kind = entry
                .file_type()
                .ok_or_else(|| io::Error::other("Unknown file type"))?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                fs::create_dir(target)?;
            } else if kind.is_file() {
                report.bytes += fs::copy(path, target)
                    .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
                report.files += 1;
            }
        }
        Ok(())
    };
    transfer().map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("Copy incomplete at {}.\n{e}", output.display()),
        )
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests;
