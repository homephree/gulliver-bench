//! What the tests of the bench's core share: Corner Clinic, and copies of it to change.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const PERSON: &str = "tester";

pub fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/corner-clinic")
}

/// A copy of Corner Clinic that a test may do anything to. It is put two folders below the
/// repository, as the original is, so that its library still finds PHASe beside the repository.
/// Whatever a person has changed or shared in the example while trying the bench on it is theirs
/// and no part of it, so `changes/` and `variants/` are not copied.
pub fn copy(name: &str) -> PathBuf {
    fn all(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            let (path, target) = (entry.path(), to.join(entry.file_name()));
            let someones = from == demo()
                && ["changes", "variants"]
                    .map(Path::new)
                    .contains(&Path::new(&entry.file_name()));
            if someones {
                continue;
            }
            if path.is_dir() {
                all(&path, &target)
            } else {
                std::fs::copy(&path, &target).map(|_| ()).unwrap()
            }
        }
    }
    let to = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .unwrap()
        .join(format!("corner-clinic-{name}"));
    let _ = std::fs::remove_dir_all(&to);
    all(&demo(), &to);
    to
}

/// Every file under a folder with what is in it.
pub fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, at: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out)
            } else {
                out.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    std::fs::read(&path).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}
