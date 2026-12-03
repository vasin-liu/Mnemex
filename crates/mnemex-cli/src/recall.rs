#[cfg(test)]
mod tests {
    use super::*;

    fn hit(path: &str, heading: &str) -> RecallSection {
        RecallSection {
            path: path.into(),
            heading: heading.into(),
            hash: Vec::new(),
            commit: None,
            excerpts: vec!["literal evidence".into()],
        }
    }

    #[test]
    fn term_lookup_is_limited_to_mixed_queries_without_nonhistorical_hits() {
        let query = "为什么使用 DecisionToken？";
        let history = hit("openspec/changes/archive/verification.md", "Verification");
        let current = hit("docs/adr/ADR-010.md", "ADR-010/决策");
        assert_eq!(supplemental_term(query, &[]), Some("DecisionToken"));
        assert_eq!(supplemental_term(query, &[history]), Some("DecisionToken"));
        assert_eq!(supplemental_term(query, &[current]), None);
        assert_eq!(supplemental_term("DecisionToken", &[]), None);
    }

    #[test]
    fn merging_keeps_literal_evidence_and_adds_only_new_sections() {
        let mut literal = vec![hit("docs/a.md", "A")];
        let mut duplicate = hit("docs/a.md", "A");
        duplicate.excerpts = vec!["term evidence".into()];
        merge_hits(&mut literal, vec![duplicate, hit("docs/a.md", "B")]);
        assert_eq!(literal.len(), 2);
        assert_eq!(literal[0].excerpts, ["literal evidence"]);
        assert_eq!(literal[1].heading, "B");
    }

    #[test]
    fn competing_sections_reorder_in_their_own_slots_before_truncation() {
        let path = "docs/adr/ADR-010.md";
        let mut evidence: Vec<_> = (0..RESULT_LIMIT - 1)
            .map(|_| {
                (
                    hit("docs/adr/ADR-009.md", "ADR-009/决策"),
                    "Accepted".into(),
                    "",
                )
            })
            .collect();
        evidence.extend([
            (hit(path, "ADR-010/备选方案/决策"), "Accepted".into(), ""),
            (
                hit("docs/adr/ADR-011.md", "ADR-011/决策"),
                "Accepted".into(),
                "",
            ),
            (hit(path, "ADR-010/决策/约束"), "Accepted".into(), ""),
        ]);
        reorder_adr_sections(&mut evidence);
        assert_eq!(evidence[RESULT_LIMIT - 1].0.heading, "ADR-010/决策/约束");
        assert_eq!(evidence[RESULT_LIMIT].0.path, "docs/adr/ADR-011.md");
        assert_eq!(
            evidence[RESULT_LIMIT + 1].0.heading,
            "ADR-010/备选方案/决策"
        );
    }

    #[test]
    fn current_records_rank_ahead_of_historical_drafts() {
        assert!(
            source_rank("openspec/specs/example/spec.md", "")
                < source_rank("docs/adr/ADR-010.md", "Accepted")
        );
        assert!(
            source_rank("docs/adr/ADR-010.md", "Accepted")
                < source_rank("docs/brainstorming/draft.md", "")
        );
        assert!(
            source_rank("docs/adr/ADR-010.md", "Superseded")
                > source_rank("docs/adr/ADR-010.md", "Accepted")
        );
    }
}
use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Component, Path};

use mnemex_ingest::scan::section_matches;
use mnemex_store::schema::RecallSection;
use mnemex_store::sqlite::SqliteStore;

const RESULT_LIMIT: usize = 10;
const CANDIDATE_LIMIT: u32 = 100;

type Evidence = (RecallSection, String, &'static str);

pub(crate) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut index_args = Vec::new();
    let mut query = None;
    for pair in args.chunks(2) {
        let [flag, value] = pair else {
            return Err("recall arguments require values".into());
        };
        if flag == "--query" {
            if query.replace(value.trim()).is_some() {
                return Err("recall accepts one --query".into());
            }
        } else {
            index_args.extend_from_slice(pair);
        }
    }
    let query = query
        .filter(|value| !value.is_empty())
        .ok_or("recall requires --query")?;
    let (root, db) = super::parse_index(&index_args)?;
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err("recall requires a workspace directory".into());
    }
    let store = SqliteStore::open_read_only(&db)?;
    let mut hits = store.recall_sections(query, CANDIDATE_LIMIT)?;
    if let Some(term) = supplemental_term(query, &hits) {
        let literal_count = hits.len();
        merge_hits(&mut hits, store.recall_sections(term, CANDIDATE_LIMIT)?);
        if hits.len() > literal_count {
            println!("按技术术语匹配：{term}");
        }
    }
    let mut evidence: Vec<_> = hits.into_iter().map(|hit| verify_hit(&root, hit)).collect();
    let mut title_matches = BTreeMap::new();
    for hit in store.recall_adr_titles(query, CANDIDATE_LIMIT)? {
        if evidence
            .iter()
            .any(|(existing, _, _)| same_section(existing, &hit))
        {
            continue;
        }
        let candidate = verify_hit(&root, hit);
        if source_rank(&candidate.0.path, &candidate.1) == 1 {
            title_matches.insert(candidate.0.path.clone(), candidate.0.heading.clone());
            evidence.push(candidate);
        }
    }
    evidence.sort_by_key(|(hit, status, _)| source_rank(&hit.path, status));
    reorder_adr_sections(&mut evidence);
    evidence.truncate(RESULT_LIMIT);
    if evidence.is_empty() {
        println!("没有匹配证据");
    }
    for (hit, status, state) in &evidence {
        let role = match source_rank(&hit.path, status) {
            0 => "规范",
            1 => "已接受 ADR",
            3 => "历史材料",
            _ => "文档",
        };
        println!("[{role}] {} · {}", hit.path, hit.heading);
        match &hit.commit {
            Some(bytes) => {
                let commit: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
                println!("索引提交 {commit}");
            }
            None => println!("未绑定提交"),
        }
        println!("{state}");
        if title_matches.get(&hit.path) == Some(&hit.heading) {
            println!("按 ADR 标题匹配");
        }
        if let Some(target) = replacement_target(&hit.path, status)
            && *state == "章节与索引一致"
            && let Some((replacement, _, _)) = evidence.iter().find(|(other, status, state)| {
                other.path == target
                    && source_rank(&other.path, status) == 1
                    && *state == "章节与索引一致"
            })
        {
            println!(
                "已被取代 · {} → {} · {}",
                hit.path, replacement.path, replacement.heading
            );
        }
        for excerpt in &hit.excerpts {
            println!("{excerpt}");
        }
    }
    Ok(())
}

fn verify_hit(root: &Path, hit: RecallSection) -> Evidence {
    let source = read_source(root, Path::new(&hit.path));
    let state = evidence_state(&hit, source.as_deref());
    let status = source
        .as_deref()
        .and_then(adr_status)
        .unwrap_or("")
        .to_owned();
    (hit, status, state)
}

fn supplemental_term<'a>(query: &'a str, literal: &[RecallSection]) -> Option<&'a str> {
    if query.is_ascii() || literal.iter().any(|hit| !is_historical_source(&hit.path)) {
        return None;
    }
    query
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '.')
        .filter(|term| term.len() >= 3 && term.chars().any(|ch| ch.is_ascii_alphabetic()))
        .max_by_key(|term| term.len())
}

fn merge_hits(literal: &mut Vec<RecallSection>, supplemental: Vec<RecallSection>) {
    for hit in supplemental {
        if !literal.iter().any(|existing| same_section(existing, &hit)) {
            literal.push(hit);
        }
    }
}

fn same_section(left: &RecallSection, right: &RecallSection) -> bool {
    left.path == right.path && left.heading == right.heading
}

fn is_formal_decision(heading: &str) -> Option<bool> {
    heading.split('/').find_map(|part| match part {
        "决策" => Some(true),
        "备选方案" => Some(false),
        _ => None,
    })
}

fn reorder_adr_sections(evidence: &mut [Evidence]) {
    let mut adr_slots = BTreeMap::<String, Vec<usize>>::new();
    for (slot, (hit, status, _)) in evidence.iter().enumerate() {
        if source_rank(&hit.path, status) == 1 && is_formal_decision(&hit.heading).is_some() {
            adr_slots.entry(hit.path.clone()).or_default().push(slot);
        }
    }
    // Stably move decisions forward using only slots belonging to this ADR.
    for slots in adr_slots.values() {
        let mut decision_count = 0;
        for (index, &slot) in slots.iter().enumerate() {
            if is_formal_decision(&evidence[slot].0.heading) == Some(true) {
                for position in (decision_count..index).rev() {
                    evidence.swap(slots[position], slots[position + 1]);
                }
                decision_count += 1;
            }
        }
    }
}

fn adr_status(text: &str) -> Option<&str> {
    let mut lines = text.lines();
    lines.find(|line| matches!(line.trim(), "## 状态" | "## Status"))?;
    lines
        .map(str::trim)
        .take_while(|line| !line.starts_with('#'))
        .find(|line| !line.is_empty())
}

fn replacement_target(path: &str, status: &str) -> Option<String> {
    if !path.starts_with("docs/adr/") {
        return None;
    }
    let (_, target) = status.strip_prefix("Superseded by [")?.split_once("](")?;
    let target = target.strip_suffix(')')?;
    let target = target.strip_prefix("./").unwrap_or(target);
    if !target.starts_with("ADR-") || !target.ends_with(".md") || target.contains(['/', '\\']) {
        return None;
    }
    Some(format!("docs/adr/{target}"))
}

fn source_rank(path: &str, status: &str) -> u8 {
    if path.starts_with("openspec/specs/") {
        0
    } else if path.starts_with("docs/adr/") && status.eq_ignore_ascii_case("Accepted") {
        1
    } else if is_historical_source(path) {
        3
    } else {
        2
    }
}

fn is_historical_source(path: &str) -> bool {
    path.starts_with("docs/brainstorming/") || path.starts_with("openspec/changes/archive/")
}

fn read_source(root: &Path, relative: &Path) -> Option<String> {
    if !relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return None;
    }
    let path = root.join(relative).canonicalize().ok()?;
    if !path.starts_with(root) || !path.is_file() {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

fn evidence_state(section: &RecallSection, text: Option<&str>) -> &'static str {
    match text {
        None => "无法核验",
        Some(text)
            if section_matches(
                Path::new(&section.path),
                text,
                &section.heading,
                &section.hash,
            ) =>
        {
            "章节与索引一致"
        }
        Some(_) => "来源已变化，需复核",
    }
}
