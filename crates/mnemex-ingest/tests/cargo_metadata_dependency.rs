#[test]
fn reads_workspace_members_and_unicode_target_paths() {
    let metadata = br#"{
        "workspace_members": ["path+file:///C:/fixture#fixture@0.1.0"],
        "packages": [{
            "id": "path+file:///C:/fixture#fixture@0.1.0",
            "targets": [{"src_path": "C:\\fixture\\src\\\u6a21\u5757.rs"}]
        }]
    }"#;
    let metadata: serde_json::Value = serde_json::from_slice(metadata).unwrap();
    assert_eq!(
        metadata["workspace_members"][0],
        metadata["packages"][0]["id"]
    );
    assert_eq!(
        metadata["packages"][0]["targets"][0]["src_path"].as_str(),
        Some("C:\\fixture\\src\\模块.rs")
    );
}
