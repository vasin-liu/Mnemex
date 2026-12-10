use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("mnemex-cli-rust-{}-{stamp}", std::process::id()));
        fs::create_dir_all(path.join("src")).unwrap();
        Self(path)
    }

    fn command(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_mnemex"))
            .args(arguments)
            .arg("--dir")
            .arg(&self.0)
            .arg("--db")
            .arg(self.0.join("index.sqlite"))
            .output()
            .unwrap()
    }

    fn checked(&self, arguments: &[&str]) -> String {
        let result = self.command(arguments);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn indexes_and_queries_rust_through_the_executable() {
    let fixture = Fixture::new();
    fs::write(
        fixture.0.join("Cargo.toml"),
        "[package]\nname = 'fixture'\nversion = '0.1.0'\nedition = '2024'",
    )
    .unwrap();
    fs::write(
        fixture.0.join("src/lib.rs"),
        "fn work() {}\nfn entry() { work(); missing(); }",
    )
    .unwrap();
    fs::write(
        fixture.0.join("note.md"),
        "# Decision\nText remains searchable.",
    )
    .unwrap();
    fixture.checked(&["index"]);
    let symbol = fixture.checked(&["structure", "--symbol", "work"]);
    assert!(symbol.contains("fixture::work"));
    assert!(symbol.contains("src/lib.rs"));
    let calls = fixture.checked(&["structure", "--caller", "entry"]);
    assert!(calls.contains("work()"));
    assert!(calls.contains("missing()"));
    assert!(calls.contains("no proven target"));
    let text = fixture.checked(&["recall", "--query", "searchable"]);
    assert!(text.contains("note.md"));
    fs::write(fixture.0.join("src/lib.rs"), "fn entry() {}").unwrap();
    fixture.checked(&["index"]);
    assert!(
        !fixture
            .checked(&["structure", "--symbol", "work"])
            .contains("fixture::work")
    );
}
