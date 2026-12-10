use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use mnemex_core::ids::{KoId, SourceRefs};
use mnemex_core::ko::{CodeSymbol, DocumentSection, KoCore, SymbolKind};
use mnemex_core::lifecycle::{Lifecycle, UnixMillis};
use mnemex_store::rust_structure::{CodeRange, StructureCall, StructureDefinition};
use mnemex_store::schema::StoredKo;
use mnemex_store::sqlite::SqliteStore;

fn id(number: u8) -> KoId {
    KoId::new([number; 16])
}

fn range(byte: i64) -> CodeRange {
    CodeRange {
        path: "src/lib.rs".into(),
        start_byte: byte,
        end_byte: byte + 5,
        start_line: 1,
        start_column: byte + 1,
        end_line: 1,
        end_column: byte + 6,
    }
}

fn definition(number: u8, name: &str) -> StructureDefinition {
    StructureDefinition {
        object: CodeSymbol {
            core: KoCore {
                id: id(number),
                refs: SourceRefs::default(),
                lifecycle: Lifecycle::default(),
                created_at: UnixMillis::new(1),
            },
            name: name.into(),
            symbol_kind: SymbolKind::Function,
            container: Some("sample".into()),
        },
        qualified_name: format!("sample::{name}"),
        range: range(number.into()),
    }
}

fn call(byte: i64, target: Option<KoId>) -> StructureCall {
    StructureCall {
        caller: id(1),
        target,
        range: range(byte),
        expression: "work()".into(),
        basis: "scope".into(),
    }
}

#[test]
fn replaces_call_evidence_atomically_and_supports_multiple_sites() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mnemex-sqlite-structure-{stamp}"));
    fs::create_dir(&dir).unwrap();
    let database = dir.join("index.sqlite");
    let store = SqliteStore::open(&database).unwrap();
    let document = StoredKo::DocumentSection(DocumentSection {
        core: KoCore {
            id: id(20),
            refs: SourceRefs::default(),
            lifecycle: Lifecycle::default(),
            created_at: UnixMillis::new(1),
        },
        title: "Decision".into(),
        heading_path: "Decision".into(),
    });
    store.insert_ko(&document).unwrap();
    drop(store);
    let v2 = rusqlite::Connection::open(&database).unwrap();
    v2.execute_batch("DROP TABLE rust_call; DROP TABLE rust_definition; PRAGMA user_version = 2;")
        .unwrap();
    drop(v2);
    let read_only = SqliteStore::open_read_only(&database).unwrap();
    assert_eq!(read_only.read_ko(&id(20)).unwrap(), Some(document.clone()));
    drop(read_only);
    let store = SqliteStore::open(&database).unwrap();
    assert_eq!(store.read_ko(&id(20)).unwrap(), Some(document));
    let definitions = [definition(1, "entry"), definition(2, "work")];
    let sites = [call(10, Some(id(2))), call(20, Some(id(2))), call(30, None)];
    store
        .replace_structure("repo", &definitions, &sites)
        .unwrap();
    store
        .replace_structure("repo", &definitions, &sites)
        .unwrap();
    assert_eq!(store.structure_calls("repo", "entry").unwrap().len(), 3);
    assert_eq!(
        store
            .query_scalar::<i64>("SELECT count(*) FROM knowledge_edge")
            .unwrap(),
        1
    );
    assert!(
        store
            .replace_structure("repo", &definitions[..1], &sites)
            .is_err()
    );
    assert_eq!(store.structure_calls("repo", "entry").unwrap().len(), 3);
    store
        .replace_structure("repo", &definitions[..1], &[call(30, None)])
        .unwrap();
    let calls = store.structure_calls("repo", "entry").unwrap();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].target.is_none());
    assert!(
        store
            .structure_definitions("repo", "work")
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store
            .query_scalar::<i64>("SELECT count(*) FROM knowledge_edge")
            .unwrap(),
        0
    );
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}
