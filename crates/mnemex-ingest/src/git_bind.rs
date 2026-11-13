//! Bind document sections to HEAD when working-tree bytes match the blob.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use mnemex_core::ids::CommitSha;

use crate::error::IngestError;
use crate::scan::TextScan;

/// Fills `commit` on each section when the working-tree file matches HEAD.
///
/// No `.git` above `root` leaves every commit empty and succeeds. A `.git`
/// entry that cannot yield HEAD fails the whole bind.
pub fn bind_text_commits(root: &Path, scan: &mut TextScan) -> Result<(), IngestError> {
    let Some(git_entry) = find_git_entry(root)? else {
        for section in &mut scan.sections {
            section.commit = None;
        }
        return Ok(());
    };
    let worktree = git_entry
        .parent()
        .ok_or_else(|| git_failed(root, "git entry has no parent"))?
        .to_path_buf();
    let head_hex = git_stdout(root, &["rev-parse", "HEAD"])?;
    let head = decode_commit(&head_hex, root)?;
    let prefix = path_prefix(&worktree, root)?;
    let blobs = head_blobs(root)?;

    let mut paths = HashSet::new();
    for section in &scan.sections {
        paths.insert(section.relative_path.clone());
    }
    let mut path_list: Vec<String> = paths.into_iter().collect();
    path_list.sort();
    let hashes = working_tree_blobs(root, &path_list)?;

    for section in &mut scan.sections {
        let tree_path = join_prefix(&prefix, &section.relative_path);
        let Some(work_blob) = hashes.get(&section.relative_path) else {
            section.commit = None;
            continue;
        };
        section.commit = match blobs.get(&tree_path) {
            Some(head_blob) if head_blob == work_blob => Some(head.clone()),
            _ => None,
        };
    }
    Ok(())
}

fn find_git_entry(root: &Path) -> Result<Option<PathBuf>, IngestError> {
    let mut current = root
        .canonicalize()
        .map_err(|source| IngestError::RootUnavailable {
            path: root.to_path_buf(),
            source,
        })?;
    loop {
        let candidate = current.join(".git");
        if candidate.exists() {
            return Ok(Some(candidate));
        }
        if !current.pop() {
            return Ok(None);
        }
    }
}

fn path_prefix(worktree: &Path, root: &Path) -> Result<String, IngestError> {
    let worktree = worktree
        .canonicalize()
        .map_err(|source| IngestError::Unreadable {
            path: worktree.to_path_buf(),
            source,
        })?;
    let root = root
        .canonicalize()
        .map_err(|source| IngestError::RootUnavailable {
            path: root.to_path_buf(),
            source,
        })?;
    let relative = root
        .strip_prefix(&worktree)
        .map_err(|_| git_failed(&root, "scan root is outside the git worktree"))?;
    Ok(portable(relative))
}

fn portable(path: &Path) -> String {
    let mut out = String::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                if !out.is_empty() {
                    out.push('/');
                }
                out.push_str(&part.to_string_lossy());
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    out
}

fn join_prefix(prefix: &str, relative: &str) -> String {
    if prefix.is_empty() {
        relative.to_string()
    } else {
        format!("{prefix}/{relative}")
    }
}

fn head_blobs(root: &Path) -> Result<HashMap<String, String>, IngestError> {
    // `--full-name` keeps paths relative to the worktree root even when `-C`
    // points at a scan subdirectory.
    let stdout = git_stdout(root, &["ls-tree", "-r", "-z", "--full-name", "HEAD"])?;
    let mut out = HashMap::new();
    for entry in stdout.split('\0') {
        if entry.is_empty() {
            continue;
        }
        let Some((meta, path)) = entry.split_once('\t') else {
            return Err(git_failed(root, "ls-tree entry missing tab"));
        };
        let mut parts = meta.split_whitespace();
        let _mode = parts.next();
        let kind = parts.next();
        let blob = parts.next();
        if kind != Some("blob") {
            continue;
        }
        let Some(blob) = blob else {
            return Err(git_failed(root, "ls-tree entry missing object id"));
        };
        out.insert(path.to_string(), blob.to_ascii_lowercase());
    }
    Ok(out)
}

fn working_tree_blobs(
    root: &Path,
    paths: &[String],
) -> Result<HashMap<String, String>, IngestError> {
    if paths.is_empty() {
        return Ok(HashMap::new());
    }
    // Host git on Windows rejects `hash-object -z`; scan paths never contain
    // newlines, so the default line-separated `--stdin-paths` form is enough.
    // Absolute paths keep subdirectory scan roots working on Windows.
    let mut input = Vec::new();
    for path in paths {
        let absolute = root.join(path);
        input.extend_from_slice(absolute.to_string_lossy().as_bytes());
        input.push(b'\n');
    }
    let stdout = git_stdin(root, &["hash-object", "--stdin-paths", "--no-filters"], &input)?;
    let hashes: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if hashes.len() != paths.len() {
        return Err(git_failed(
            root,
            "hash-object returned a different number of digests",
        ));
    }
    let mut out = HashMap::with_capacity(paths.len());
    for (path, hash) in paths.iter().zip(hashes) {
        out.insert(path.clone(), hash.to_ascii_lowercase());
    }
    Ok(out)
}

fn git_stdout(root: &Path, args: &[&str]) -> Result<String, IngestError> {
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(args);
    let output = command.output().map_err(|source| IngestError::Git {
        path: root.to_path_buf(),
        detail: format!("failed to start git: {source}"),
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(IngestError::Git {
            path: root.to_path_buf(),
            detail: format!("git {} failed: {}", args.join(" "), stderr.trim()),
        });
    }
    String::from_utf8(output.stdout).map_err(|_| git_failed(root, "git output was not UTF-8"))
}

fn git_stdin(root: &Path, args: &[&str], stdin: &[u8]) -> Result<String, IngestError> {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| IngestError::Git {
            path: root.to_path_buf(),
            detail: format!("failed to start git: {source}"),
        })?;
    {
        let Some(pipe) = child.stdin.as_mut() else {
            return Err(git_failed(root, "git stdin was not available"));
        };
        pipe.write_all(stdin)
            .map_err(|source| IngestError::Git {
                path: root.to_path_buf(),
                detail: format!("failed to write git stdin: {source}"),
            })?;
    }
    let output = child.wait_with_output().map_err(|source| IngestError::Git {
        path: root.to_path_buf(),
        detail: format!("failed to wait for git: {source}"),
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(IngestError::Git {
            path: root.to_path_buf(),
            detail: format!("git {} failed: {}", args.join(" "), stderr.trim()),
        });
    }
    String::from_utf8(output.stdout).map_err(|_| git_failed(root, "git output was not UTF-8"))
}

fn decode_commit(hex: &str, root: &Path) -> Result<CommitSha, IngestError> {
    let hex = hex.trim();
    if hex.len() != 40 && hex.len() != 64 {
        return Err(git_failed(root, "HEAD is not a 40- or 64-digit hex id"));
    }
    if !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(git_failed(root, "HEAD is not hexadecimal"));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let chars: Vec<char> = hex.chars().collect();
    for pair in chars.chunks(2) {
        let text: String = pair.iter().collect();
        let value = u8::from_str_radix(&text, 16)
            .map_err(|_| git_failed(root, "HEAD contains an invalid hex pair"))?;
        bytes.push(value);
    }
    CommitSha::new(bytes).map_err(|_| git_failed(root, "decoded HEAD was empty"))
}

fn git_failed(path: &Path, detail: &str) -> IngestError {
    IngestError::Git {
        path: path.to_path_buf(),
        detail: detail.to_string(),
    }
}
