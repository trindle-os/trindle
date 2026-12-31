//! The links a package's install step would make with `update-alternatives`, which no package holds.

use std::path::{Path, PathBuf};

use super::walls::real_dir;

const LIBRARIES: [&str; 2] = ["libblas.so.3", "liblapack.so.3"];

fn folders(dir: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| real_dir(p)).collect();
    all.sort();
    all
}

fn real_way(files: &Path, sub: &str) -> bool {
    let mut at = files.to_path_buf();
    sub.split('/').all(|part| { at.push(part); real_dir(&at) })
}

fn link(to: &str, at: &Path) -> std::io::Result<()> {
    match std::os::unix::fs::symlink(to, at) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => Err(e),
        _ => Ok(()),
    }
}

pub fn link_in(files: &Path) -> std::io::Result<()> {
    if real_way(files, "usr/lib/jvm") {
        let bin = files.join("usr/bin");
        std::fs::create_dir_all(&bin)?;
        for java in folders(&files.join("usr/lib/jvm")).into_iter().rev().filter(|j| real_dir(&j.join("bin")) && real_way(files, "usr/bin")) {
            for tool in std::fs::read_dir(java.join("bin"))?.flatten() {
                let (home, name) = (java.file_name().unwrap_or_default().to_string_lossy().into_owned(), tool.file_name());
                link(&format!("../lib/jvm/{home}/bin/{}", name.to_string_lossy()), &bin.join(&name))?;
            }
        }
    }
    let libraries = format!("usr/lib/{}", crate::store::parts::triplet());
    if real_way(files, &libraries) {
        let at = files.join(&libraries);
        for maker in folders(&at) {
            for name in LIBRARIES.iter().filter(|n| maker.join(n).symlink_metadata().is_ok()) {
                link(&format!("{}/{name}", maker.file_name().unwrap_or_default().to_string_lossy()), &at.join(name))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(what: &str, files: &[&str]) -> PathBuf {
        let at = crate::common::files::private_temp(&format!("trindle-chosen-{what}")).unwrap();
        for f in files {
            std::fs::create_dir_all(at.join(f).parent().unwrap()).unwrap();
            std::fs::write(at.join(f), *f).unwrap();
        }
        at
    }

    #[test]
    fn a_carried_java_and_blas_are_found_by_their_names() {
        let lib = format!("usr/lib/{}", crate::store::parts::triplet());
        let at = tree("found", &["usr/lib/jvm/java-17-openjdk-amd64/bin/java", "usr/lib/jvm/java-21-openjdk-amd64/bin/java",
            "usr/lib/jvm/java-21-openjdk-amd64/bin/jar", "usr/bin/jar", &format!("{lib}/blas/libblas.so.3"), &format!("{lib}/lapack/liblapack.so.3")]);
        link_in(&at).unwrap();
        link_in(&at).unwrap();
        let read = |f: &str| std::fs::read_to_string(at.join(f)).unwrap();
        assert_eq!(read("usr/bin/java"), "usr/lib/jvm/java-21-openjdk-amd64/bin/java");
        assert_eq!(read("usr/bin/jar"), "usr/bin/jar", "a package's own file stays");
        assert_eq!((read(&format!("{lib}/libblas.so.3")), read(&format!("{lib}/liblapack.so.3"))),
                   (format!("{lib}/blas/libblas.so.3"), format!("{lib}/lapack/liblapack.so.3")));
        std::fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn nothing_is_written_through_a_packages_link() {
        let at = tree("link", &["files/usr/lib/jvm/java-21/bin/java", "home/kept"]);
        let files = at.join("files");
        std::os::unix::fs::symlink(at.join("home"), files.join("usr/bin")).unwrap();
        let _ = link_in(&files);
        assert_eq!(std::fs::read_dir(at.join("home")).unwrap().count(), 1);
        std::fs::remove_dir_all(at).unwrap();
    }
}
