//! Bind commits with the host `git` binary. Real temp repositories.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use mnemex_ingest::{bind_text_commits, scan_text};

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "mnemex-git-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(dir: &Path, rel: &str, bytes: &[u8]) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parents");
    }
    std::fs::write(path, bytes).expect("write");
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.autocrlf=false"])
        .args(args)
        .status()
        .expect("start git");
    assert!(status.success(), "git {args:?} failed");
}

fn git_stdout(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.autocrlf=false"])
        .args(args)
        .output()
        .expect("start git");
    assert!(output.status.success(), "git {args:?} failed");
    String::from_utf8(output.stdout).expect("utf-8").trim().to_string()
}

fn init_repo(dir: &Path) {
    git(dir, &["init"]);
    git(dir, &["config", "user.email", "test@example.com"]);
    git(dir, &["config", "user.name", "Test"]);
}

fn commit_all(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-m", message]);
}

fn head_bytes(dir: &Path) -> Vec<u8> {
    let hex = git_stdout(dir, &["rev-parse", "HEAD"]);
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks(2) {
        let text = std::str::from_utf8(pair).expect("hex");
        bytes.push(u8::from_str_radix(text, 16).expect("pair"));
    }
    bytes
}

#[test]
fn no_git_leaves_commits_empty() {
    let dir = TempDir::new("none");
    write(dir.path(), "note.txt", b"hello\n");
    let mut scan = scan_text(dir.path()).expect("scan");
    bind_text_commits(dir.path(), &mut scan).expect("bind");
    assert!(scan.sections.iter().all(|section| section.commit.is_none()));
}

#[test]
fn committed_unchanged_file_binds_head() {
    let dir = TempDir::new("clean");
    init_repo(dir.path());
    write(dir.path(), "note.txt", b"hello\n");
    commit_all(dir.path(), "add note");
    let head = head_bytes(dir.path());

    let mut scan = scan_text(dir.path()).expect("scan");
    bind_text_commits(dir.path(), &mut scan).expect("bind");
    assert_eq!(scan.sections.len(), 1);
    assert_eq!(
        scan.sections[0].commit.as_ref().map(|c| c.as_bytes()),
        Some(head.as_slice())
    );
}

#[test]
fn untracked_and_dirty_files_have_empty_commits() {
    let dir = TempDir::new("dirty");
    init_repo(dir.path());
    write(dir.path(), "tracked.txt", b"tracked\n");
    commit_all(dir.path(), "add tracked");
    write(dir.path(), "tracked.txt", b"changed\n");
    write(dir.path(), "loose.txt", b"loose\n");

    let mut scan = scan_text(dir.path()).expect("scan");
    bind_text_commits(dir.path(), &mut scan).expect("bind");
    let by_path: std::collections::HashMap<_, _> = scan
        .sections
        .iter()
        .map(|section| (section.relative_path.as_str(), section.commit.as_ref()))
        .collect();
    assert!(by_path["tracked.txt"].is_none());
    assert!(by_path["loose.txt"].is_none());
}

#[test]
fn two_sections_in_one_file_share_the_same_commit() {
    let dir = TempDir::new("two");
    init_repo(dir.path());
    write(dir.path(), "doc.md", b"# One\nalpha\n\n# Two\nbravo\n");
    commit_all(dir.path(), "add doc");
    let head = head_bytes(dir.path());

    let mut scan = scan_text(dir.path()).expect("scan");
    bind_text_commits(dir.path(), &mut scan).expect("bind");
    assert_eq!(scan.sections.len(), 2);
    for section in &scan.sections {
        assert_eq!(
            section.commit.as_ref().map(|c| c.as_bytes()),
            Some(head.as_slice())
        );
    }
}

#[test]
fn scan_subdir_still_matches_worktree_blobs() {
    let dir = TempDir::new("sub");
    init_repo(dir.path());
    write(dir.path(), "docs/note.txt", b"nested\n");
    commit_all(dir.path(), "add nested");
    let head = head_bytes(dir.path());
    let docs = dir.path().join("docs");

    let mut scan = scan_text(&docs).expect("scan");
    bind_text_commits(&docs, &mut scan).expect("bind");
    assert_eq!(scan.sections.len(), 1);
    assert_eq!(scan.sections[0].relative_path, "note.txt");
    assert_eq!(
        scan.sections[0].commit.as_ref().map(|c| c.as_bytes()),
        Some(head.as_slice())
    );
}

#[test]
fn broken_git_dir_fails_the_bind() {
    let dir = TempDir::new("broken");
    write(dir.path(), "note.txt", b"hello\n");
    std::fs::create_dir_all(dir.path().join(".git")).expect("git dir");
    let mut scan = scan_text(dir.path()).expect("scan");
    let err = bind_text_commits(dir.path(), &mut scan).expect_err("bind");
    let message = err.to_string();
    assert!(message.contains("cannot bind commits"), "{message}");
}
