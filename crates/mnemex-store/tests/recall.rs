use mnemex_store::sqlite::SqliteStore;

#[test]
fn literal_recall_groups_chunks_and_limits_sections() {
    let path = std::env::temp_dir().join(format!("mnemex-recall-{}.db", std::process::id()));
    let db = SqliteStore::open(&path).unwrap();
    db.execute(
        "INSERT INTO knowledge_objects
        (ko_id, kind, created_at, freshness, path, heading_path, content_hash)
        VALUES (x'01', 4, 0, 0, 'a.md', 'Decision', x'01'),
               (x'02', 4, 0, 0, 'b.md', 'Other', x'02')",
    )
    .unwrap();
    db.execute(
        "INSERT INTO chunks (chunk_id, ko_id, content_hash, body)
        VALUES (x'01', x'01', x'01', '约束解码 L1.5'),
               (x'02', x'01', x'02', '约束解码 AND second'),
               (x'03', x'02', x'03', '约束解码')",
    )
    .unwrap();
    let hits = db.recall_sections("约束解码", 10).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(
        hits.iter()
            .find(|hit| hit.path == "a.md")
            .unwrap()
            .excerpts
            .len(),
        2
    );
    assert_eq!(db.recall_sections("约束", 1).unwrap().len(), 1);
    assert_eq!(db.recall_sections("L1.5", 10).unwrap().len(), 1);
    assert!(db.recall_sections("\" OR *", 10).unwrap().is_empty());
    drop(db);
    let _ = std::fs::remove_file(path);
}
