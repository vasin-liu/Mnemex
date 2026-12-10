//! Atomic local snapshots of Rust definition and call-site evidence.

use std::collections::BTreeSet;

use mnemex_core::event::{EventSource, KnowledgeEvent};
use mnemex_core::ids::KoId;
use mnemex_core::ko::CodeSymbol;
use rusqlite::{Row, Transaction, TransactionBehavior, params};

use crate::schema::{StoredKo, append_event_row, insert_object};
use crate::sqlite::{SqliteStore, StoreError};

const CALL_EDGE: i64 = 1;

pub(crate) const DDL: &str = "
CREATE TABLE rust_definition (
    repository TEXT NOT NULL,
    ko_id BLOB NOT NULL UNIQUE REFERENCES knowledge_objects (ko_id),
    qualified_name TEXT NOT NULL,
    path TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    start_column INTEGER NOT NULL,
    end_line INTEGER NOT NULL,
    end_column INTEGER NOT NULL,
    PRIMARY KEY (repository, ko_id)
);
CREATE INDEX rust_definition_name ON rust_definition (repository, qualified_name);

CREATE TABLE rust_call (
    repository TEXT NOT NULL,
    caller BLOB NOT NULL,
    target BLOB,
    path TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    start_column INTEGER NOT NULL,
    end_line INTEGER NOT NULL,
    end_column INTEGER NOT NULL,
    expression TEXT NOT NULL,
    basis TEXT NOT NULL,
    PRIMARY KEY (repository, caller, start_byte, end_byte),
    FOREIGN KEY (repository, caller) REFERENCES rust_definition (repository, ko_id),
    FOREIGN KEY (repository, target) REFERENCES rust_definition (repository, ko_id)
);
";

/// Source range stored for a Rust definition or call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeRange {
    pub path: String,
    pub start_byte: i64,
    pub end_byte: i64,
    pub start_line: i64,
    pub start_column: i64,
    pub end_line: i64,
    pub end_column: i64,
}

impl CodeRange {
    fn from_row(row: &Row<'_>, column: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            path: row.get(column)?,
            start_byte: row.get(column + 1)?,
            end_byte: row.get(column + 2)?,
            start_line: row.get(column + 3)?,
            start_column: row.get(column + 4)?,
            end_line: row.get(column + 5)?,
            end_column: row.get(column + 6)?,
        })
    }
}

/// A CodeSymbol together with its qualified name and definition range.
pub struct StructureDefinition {
    pub object: CodeSymbol,
    pub qualified_name: String,
    pub range: CodeRange,
}

/// Indexed call-site evidence. An absent target denotes an unresolved call.
pub struct StructureCall {
    pub caller: KoId,
    pub target: Option<KoId>,
    pub range: CodeRange,
    pub expression: String,
    pub basis: String,
}

/// Definition evidence returned by a structural query.
#[derive(Debug)]
pub struct DefinitionEvidence {
    pub name: String,
    pub qualified_name: String,
    pub range: CodeRange,
}

/// Call evidence returned by a structural query.
#[derive(Debug)]
pub struct CallEvidence {
    pub caller: String,
    pub target: Option<DefinitionEvidence>,
    pub range: CodeRange,
    pub expression: String,
    pub basis: String,
}

impl SqliteStore {
    /// Replace one repository's structural evidence in a single writer transaction.
    pub fn replace_structure(
        &self,
        repository: &str,
        definitions: &[StructureDefinition],
        calls: &[StructureCall],
    ) -> Result<(), StoreError> {
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let old: BTreeSet<Vec<u8>> = {
            let mut statement =
                tx.prepare("SELECT ko_id FROM rust_definition WHERE repository = ?1")?;
            statement
                .query_map([repository], |row| row.get(0))?
                .collect::<Result<_, _>>()?
        };
        let retained: BTreeSet<&[u8]> = definitions
            .iter()
            .map(|item| item.object.core.id.as_bytes())
            .collect();
        tx.execute(
            "DELETE FROM knowledge_edge WHERE edge_type = ?2 AND src_ko IN
            (SELECT ko_id FROM rust_definition WHERE repository = ?1)",
            params![repository, CALL_EDGE],
        )?;
        tx.execute("DELETE FROM rust_call WHERE repository = ?1", [repository])?;
        tx.execute(
            "DELETE FROM rust_definition WHERE repository = ?1",
            [repository],
        )?;
        for id in old.iter().filter(|id| !retained.contains(id.as_slice())) {
            tx.execute(
                "DELETE FROM knowledge_edge WHERE src_ko = ?1 OR dst_ko = ?1",
                [id],
            )?;
            tx.execute("DELETE FROM knowledge_events WHERE ko_id = ?1", [id])?;
            tx.execute("DELETE FROM chunks WHERE ko_id = ?1", [id])?;
            tx.execute("DELETE FROM knowledge_objects WHERE ko_id = ?1", [id])?;
        }
        for item in definitions {
            let core = &item.object.core;
            let id = core.id.as_bytes();
            if old.contains(id) {
                tx.execute(
                    "UPDATE knowledge_objects SET content_hash = ?2, path = ?3,
                    symbol_name = ?4, symbol_container = ?5 WHERE ko_id = ?1",
                    params![
                        id,
                        core.refs.content_hash.as_ref().map(|hash| hash.as_bytes()),
                        item.range.path,
                        item.object.name,
                        item.object.container
                    ],
                )?;
            } else {
                insert_object(&tx, &StoredKo::CodeSymbol(item.object.clone()))?;
                append_event_row(
                    &tx,
                    &KnowledgeEvent::created(core.id, core.created_at, EventSource::Rule),
                )?;
            }
            let range = &item.range;
            tx.execute(
                "INSERT INTO rust_definition VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    repository,
                    id,
                    item.qualified_name,
                    range.path,
                    range.start_byte,
                    range.end_byte,
                    range.start_line,
                    range.start_column,
                    range.end_line,
                    range.end_column
                ],
            )?;
        }
        for call in calls {
            let range = &call.range;
            tx.execute(
                "INSERT INTO rust_call VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    repository,
                    call.caller.as_bytes(),
                    call.target.as_ref().map(KoId::as_bytes),
                    range.path,
                    range.start_byte,
                    range.end_byte,
                    range.start_line,
                    range.start_column,
                    range.end_line,
                    range.end_column,
                    call.expression,
                    call.basis
                ],
            )?;
        }
        tx.execute("INSERT INTO knowledge_edge (src_ko, dst_ko, edge_type)
            SELECT DISTINCT caller, target, ?2 FROM rust_call WHERE repository = ?1 AND target IS NOT NULL",
            params![repository, CALL_EDGE])?;
        tx.commit()?;
        Ok(())
    }

    /// Find exact simple-name or qualified-name matches in a repository snapshot.
    pub fn structure_definitions(
        &self,
        repository: &str,
        name: &str,
    ) -> Result<Vec<DefinitionEvidence>, StoreError> {
        let mut statement = self.conn.prepare(
            "
            SELECT o.symbol_name, d.qualified_name, d.path, d.start_byte, d.end_byte,
                d.start_line, d.start_column, d.end_line, d.end_column
            FROM rust_definition d JOIN knowledge_objects o ON o.ko_id = d.ko_id
            WHERE d.repository = ?1 AND (o.symbol_name = ?2 OR d.qualified_name = ?2)
            ORDER BY d.path, d.start_byte, d.qualified_name",
        )?;
        let items = statement.query_map(params![repository, name], |row| {
            Ok(DefinitionEvidence {
                name: row.get(0)?,
                qualified_name: row.get(1)?,
                range: CodeRange::from_row(row, 2)?,
            })
        })?;
        Ok(items.collect::<Result<_, _>>()?)
    }

    /// Find call sites for a caller, including unresolved references.
    pub fn structure_calls(
        &self,
        repository: &str,
        caller: &str,
    ) -> Result<Vec<CallEvidence>, StoreError> {
        let mut statement = self.conn.prepare(
            "
            SELECT src.qualified_name, c.expression, c.basis, c.path, c.start_byte, c.end_byte,
                c.start_line, c.start_column, c.end_line, c.end_column, dst.qualified_name,
                target.symbol_name, dst.path, dst.start_byte, dst.end_byte, dst.start_line,
                dst.start_column, dst.end_line, dst.end_column
            FROM rust_call c JOIN rust_definition src ON src.ko_id = c.caller
                JOIN knowledge_objects source ON source.ko_id = c.caller
                LEFT JOIN rust_definition dst ON dst.ko_id = c.target
                LEFT JOIN knowledge_objects target ON target.ko_id = c.target
            WHERE c.repository = ?1 AND (source.symbol_name = ?2 OR src.qualified_name = ?2)
            ORDER BY c.path, c.start_byte, src.qualified_name",
        )?;
        let items = statement.query_map(params![repository, caller], |row| {
            let target = match row.get::<_, Option<String>>(10)? {
                Some(qualified_name) => Some(DefinitionEvidence {
                    qualified_name,
                    name: row.get(11)?,
                    range: CodeRange::from_row(row, 12)?,
                }),
                None => None,
            };
            Ok(CallEvidence {
                caller: row.get(0)?,
                expression: row.get(1)?,
                basis: row.get(2)?,
                range: CodeRange::from_row(row, 3)?,
                target,
            })
        })?;
        Ok(items.collect::<Result<_, _>>()?)
    }
}
