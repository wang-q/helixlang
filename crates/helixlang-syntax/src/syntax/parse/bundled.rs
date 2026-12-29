use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[test]
fn embedded_files_match_the_library_directory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    assert_eq!(library_sources().len(), super::imports::LIBRARIES.len());
    for &(name, contents) in super::imports::LIBRARIES {
        assert_eq!(
            std::fs::read_to_string(root.join(name)).unwrap(),
            contents,
            "{name}"
        );
    }
}

fn library_sources() -> BTreeSet<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let mut dirs = vec![root.clone()];
    let mut files = BTreeSet::new();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|ext| ext == "hxs") {
                files.insert(path.strip_prefix(&root).unwrap().to_owned());
            }
        }
    }
    files
}
