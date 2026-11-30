use super::*;
use tempfile::tempdir;

fn file(root: &Path, relative: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, relative.as_bytes()).unwrap();
}

#[test]
fn presets_custom_and_nested_gitignore() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("project");
    let out = tmp.path().join("out");
    fs::create_dir(&out).unwrap();
    for name in [
        "lib/.git/HEAD",
        "node_modules/mod/index.js",
        ".hidden",
        "pkg/junk.log",
        "pkg/important.log",
        "pkg/scratch/data",
        "pkg/build/code",
    ] {
        file(&root, name);
    }
    fs::write(root.join(".gitignore"), "*.log\n!node_modules/\n").unwrap();
    fs::write(root.join("pkg/.gitignore"), "!important.log\n").unwrap();
    fs::create_dir(root.join("empty")).unwrap();
    let mut cfg = Settings::default();
    cfg.custom.insert("scratch".into());
    let result = run(&root, &out, &cfg).unwrap().output;
    for kept in [
        ".gitignore",
        ".hidden",
        "pkg/important.log",
        "pkg/build/code",
        "empty",
    ] {
        assert!(result.join(kept).exists(), "missing {kept}");
    }
    for skipped in ["lib/.git", "node_modules", "pkg/junk.log", "pkg/scratch"] {
        assert!(!result.join(skipped).exists(), "included {skipped}");
    }
    cfg.gitignore = false;
    cfg.presets[3] = true;
    let result = run(&root, &out, &cfg).unwrap().output;
    assert!(result.join("pkg/junk.log").is_file());
    assert!(!result.join("pkg/build").exists());
}

#[test]
fn collisions_never_merge_and_child_destinations_fail() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("project");
    file(&root, "child/code.rs");
    assert!(run(&root, &root.join("child"), &Settings::default()).is_err());
    assert!(run(&root, &root, &Settings::default()).is_err());
    let result = run(&root, tmp.path(), &Settings::default()).unwrap();
    assert_eq!(result.output.file_name().unwrap(), "project (2)");
    assert_eq!(result.files, 1);
    assert_eq!(result.bytes, 13);
    assert_eq!(
        fs::read(result.output.join("child/code.rs")).unwrap(),
        b"child/code.rs"
    );
}

#[cfg(unix)]
#[test]
fn skips_links_to_external_folders_and_cycles() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("project");
    file(&root, "src/code");
    std::os::unix::fs::symlink(tmp.path(), root.join("back")).unwrap();
    let result = run(&root, tmp.path(), &Settings::default()).unwrap();
    assert!(!result.output.join("back").exists());
}
