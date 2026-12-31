//! Where the programs that hold a wall, ask for a password or work as root are kept.

pub const BWRAP: &str = "/usr/bin/bwrap";
pub const PKEXEC: &str = "/usr/bin/pkexec";
pub const SUDO: &str = "/usr/bin/sudo";
pub const PKCHECK: &str = "/usr/bin/pkcheck";
pub const SSH: &str = "/usr/bin/ssh";
pub const SSH_KEYGEN: &str = "/usr/bin/ssh-keygen";
pub const PATH: &str = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";
pub const DBUS_PROXY: &str = "/usr/bin/xdg-dbus-proxy";
pub const SYSTEMD_RUN: &str = "/usr/bin/systemd-run";
pub const UNSHARE: &str = "/usr/bin/unshare";
pub const PASTA: &str = "/usr/bin/pasta";
pub const NFT: &str = "/usr/sbin/nft";
pub const BUSCTL: &str = "/usr/bin/busctl";
pub const FLATPAK: &str = "/usr/bin/flatpak";
pub const LP: &str = "/usr/bin/lp";
pub const LPSTAT: &str = "/usr/bin/lpstat";
pub const LPADMIN: &str = "/usr/sbin/lpadmin";

#[cfg(test)]
mod tests {
    const THEIRS: [&str; 13] = ["pkexec", "sudo", "bwrap", "xdg-dbus-proxy", "systemd-run", "unshare", "pasta", "nft", "ssh", "ssh-keygen", "lp",
        "lpstat", "lpadmin"];
    const STARTS: [&str; 6] = ["Command::new(", "[", "find(", "program(", "run(", "spawn("];

    fn bare(text: &str) -> Vec<String> {
        let text = text.split("#[cfg(test)]\nmod tests {").next().unwrap_or_default();
        text.lines().map(str::trim_start).filter(|l| !l.starts_with("//") && !l.contains("const "))
            .filter(|l| THEIRS.iter().any(|p| STARTS.iter().any(|s| l.contains(&format!("{s}\"{p}\"")))))
            .map(str::to_string).collect()
    }

    #[test]
    fn a_program_that_holds_a_wall_or_works_as_root_is_started_from_the_systems_own_path() {
        assert_eq!(bare("    let c = Command::new(\"bwrap\");\n    vec![\"pkexec\".into()];\n    // [\"sudo\"]").len(), 2);
        assert!(bare("Command::new(BWRAP)").is_empty());
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        crate::common::words_tests::rust_files(&src, &mut files);
        assert!(files.len() > 100);
        let own_path = |f: &std::path::Path| ["admin", "installer"].iter().any(|d| f.starts_with(src.join(d)));
        let found: Vec<String> = files.iter().filter(|f| !own_path(f)).flat_map(|f| {
            let text = std::fs::read_to_string(f).unwrap_or_default();
            bare(&text).into_iter().map(|l| format!("{}: {l}", f.display())).collect::<Vec<_>>()
        }).collect();
        assert!(found.is_empty(), "started by a bare name:\n{}", found.join("\n"));
    }
}
