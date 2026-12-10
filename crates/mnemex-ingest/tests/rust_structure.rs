use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use mnemex_ingest::rust_index::scan_rust;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("mnemex-rust-{}-{stamp}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, source: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn resolves_only_proven_direct_calls() {
    let fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        "[package]\nname = 'sample'\nversion = '0.1.0'\nedition = '2024'",
    );
    fixture.write(
        "src/lib.rs",
        r#"mod tools { pub fn target() {} pub fn other() {} }
use crate::tools::target as alias;
#[cfg(feature = "optional")]
fn maybe() {}
fn run() {
    alias();
    crate::tools::target();
    {
        let alias = || {};
        alias();
    }
    maybe();
    external::unknown();
    competing();
    if let Some(alias) = alias() { alias(); } else { alias(); }
}
#[cfg(feature = "optional")]
use crate::tools::target as competing;
#[cfg(not(feature = "optional"))]
use crate::tools::other as competing;
"#,
    );
    let index = scan_rust(&fixture.0).unwrap();
    let calls: Vec<_> = index
        .calls
        .iter()
        .filter(|call| call.caller == "sample::run")
        .collect();
    assert_eq!(calls.len(), 9);
    assert_eq!(calls[0].target.as_deref(), Some("sample::tools::target"));
    assert_eq!(calls[0].location.start_line, 6);
    assert_eq!(calls[1].target.as_deref(), Some("sample::tools::target"));
    assert!(calls[0].basis.contains("alias"));
    assert!(calls[2..6].iter().all(|call| call.target.is_none()));
    assert_eq!(calls[6].target.as_deref(), Some("sample::tools::target"));
    assert!(calls[7].target.is_none());
    assert_eq!(calls[8].target.as_deref(), Some("sample::tools::target"));
}

#[test]
fn discovers_only_reachable_modules_and_functions() {
    let fixture = Fixture::new();
    fixture.write("outside.rs", "fn escaped() {}");
    fixture.write(
        "repo/Cargo.toml",
        "[workspace]\nmembers = ['member']\nresolver = '3'",
    );
    fixture.write(
        "repo/member/Cargo.toml",
        "[package]\nname = 'sample'\nversion = '0.1.0'\nedition = '2024'",
    );
    fixture.write(
        "repo/member/src/lib.rs",
        r#"
mod external;
mod inline { fn same() {} }
#[path = "renamed.rs"]
mod custom;
#[path = "../../../outside.rs"]
mod escaped;
fn root() { fn nested() {} }
"#,
    );
    fixture.write("repo/member/src/external.rs", "fn same() {}");
    fixture.write("repo/member/src/renamed.rs", "fn custom() {}");
    fixture.write("repo/member/src/orphan.rs", "fn orphan() {}");

    let index = scan_rust(&fixture.0.join("repo")).unwrap();
    let mut names: Vec<_> = index
        .symbols
        .iter()
        .map(|symbol| symbol.qualified_name.as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "sample::custom::custom",
            "sample::external::same",
            "sample::inline::same",
            "sample::root"
        ]
    );
    let external = index
        .symbols
        .iter()
        .find(|symbol| symbol.qualified_name == "sample::external::same")
        .unwrap();
    assert_eq!(external.location.path, Path::new("member/src/external.rs"));
    assert_eq!(external.location.start_line, 1);
    assert_eq!(external.location.start_byte, 0);
}
