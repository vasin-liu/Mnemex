use std::{fs, process::Command};

#[test]
fn recalls_current_and_superseded_decisions_without_reindexing() {
    let root = std::env::temp_dir().join(format!("mnemex-cli-recall-{}", std::process::id()));
    fs::create_dir_all(root.join("docs/adr")).unwrap();
    let old = root.join("docs/adr/ADR-001.md");
    let current = root.join("docs/adr/ADR-002.md");
    fs::write(&old, "# ADR-001：ArchivedTitle\n\n## 状态\n\nSuperseded by [ADR-002](ADR-002.md)\n\n## 决策\n\n解码约束使用旧规则。\n").unwrap();
    fs::write(
        &current,
        "# ADR-002：TitleOnly / 解码约束\n\n## 状态\n\nAccepted\n\n## 决策\n\n解码约束使用现行规则。\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("openspec/changes/archive")).unwrap();
    fs::write(
        root.join("openspec/changes/archive/verification.md"),
        "# Recall verification\n\n为什么使用 DecisionToken？\n",
    )
    .unwrap();
    fs::write(
        root.join("docs/adr/ADR-003.md"),
        "# ADR-003\n\n## 状态\n\nAccepted\n\n## 备选方案\n\nDecisionToken\n\n## 决策\n\n保留 DecisionToken 作为本地决策证据。\n",
    )
    .unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "docs/adr/ADR-002.md"],
        &[
            "-c",
            "user.name=Recall Test",
            "-c",
            "user.email=recall@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Add current decision",
        ],
    ] {
        assert!(
            Command::new("git")
                .current_dir(&root)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    let db = root.join("index.db");
    let run = |verb, args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_mnemex"))
            .arg(verb)
            .arg("--dir")
            .arg(&root)
            .arg("--db")
            .arg(&db)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    };
    run("index", &[]);
    let mixed_hits = run("recall", &["--query", "为什么使用 DecisionToken？"]);
    let term_hits = run("recall", &["--query", "DecisionToken"]);
    let decision = "docs/adr/ADR-003.md · ADR-003/决策";
    let alternative = "docs/adr/ADR-003.md · ADR-003/备选方案";
    let history = "openspec/changes/archive/verification.md · Recall verification";
    assert!(
        mixed_hits.contains("按技术术语匹配：DecisionToken")
            && mixed_hits.matches(history).count() == 1
            && matches!((mixed_hits.find(decision), mixed_hits.find(history)), (Some(a), Some(b)) if a < b)
            && matches!((term_hits.find(decision), term_hits.find(alternative)), (Some(a), Some(b)) if a < b),
        "Mixed query:\n{mixed_hits}\nTerm query:\n{term_hits}"
    );
    let hits = run("recall", &["--query", "解码约束"]);
    assert!(hits.find("ADR-002.md").unwrap() < hits.find("ADR-001.md").unwrap());
    assert!(hits.contains("已被取代"));
    assert!(hits.contains("未绑定提交"));
    assert!(hits.contains("索引提交"));
    assert!(hits.contains("使用现行规则"));
    assert!(run("recall", &["--query", "为什么使用 Accepted？"]).contains("按技术术语匹配"));
    let title_only = run("recall", &["--query", "TitleOnly"]);
    assert!(
        title_only.contains("按 ADR 标题匹配") && title_only.contains("使用现行规则"),
        "{title_only}"
    );
    assert!(title_only.contains("索引提交") && title_only.contains("章节与索引一致"));
    assert!(run("recall", &["--query", "ArchivedTitle"]).contains("没有匹配证据"));
    assert_eq!(
        hits.matches("[已接受 ADR] docs/adr/ADR-002.md · ADR-002：TitleOnly / 解码约束/决策\n")
            .count(),
        1
    );
    fs::write(
        &current,
        "# ADR-002：TitleOnly / 解码约束\n\n## 状态\n\nAccepted\n\n## 决策\n\n内容变化。\n",
    )
    .unwrap();
    let stale_title = run("recall", &["--query", "TitleOnly"]);
    assert!(stale_title.contains("来源已变化，需复核") && stale_title.contains("索引提交"));
    assert!(run("recall", &["--query", "解码约束"]).contains("来源已变化"));
    fs::remove_file(&current).unwrap();
    assert!(run("recall", &["--query", "解码约束"]).contains("无法核验"));
    assert!(run("recall", &["--query", "不存在的材料"]).contains("没有匹配证据"));
    let store = mnemex_store::sqlite::SqliteStore::open(&db).unwrap();
    store.execute("UPDATE knowledge_objects SET path = '../outside.md' WHERE path = 'docs/adr/ADR-001.md'").unwrap();
    drop(store);
    let hits = run("recall", &["--query", "旧规则"]);
    assert!(hits.contains("../outside.md"));
    assert!(hits.contains("无法核验"));
    fs::remove_dir_all(root).unwrap();
}
