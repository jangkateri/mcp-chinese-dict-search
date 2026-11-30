//! Deterministic term-to-anchor export for another server.
//!
//! The export is a derived view of the loaded dictionary: one JSON object per
//! normalized key and target, sorted so two runs over the same data produce
//! byte-identical output. It contains no dictionary body text. The output is
//! still derived from user-supplied copyrighted data, so it must stay out of
//! git and `dist/`, like the lookup cache.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::dictionary::Dictionary;
use crate::dictionary::model::{AppendixRef, EntryRequest, Scope, Source};
use crate::dictionary::normalize::normalize;
use crate::dictionary::pinyin;

/// One normalized key mapped to one entry.
///
/// A key that resolves to several entries produces one record per entry. The
/// array is sorted by `key_tone`, then source, then `anchor`, then
/// `key_toneless`. `anchor` is the value to pass to `get_entry`: a citation
/// anchor when the entry has one, otherwise its headword, appendix id/term, or
/// weights-section number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TermIndexRecord {
    pub key_tone: String,
    pub key_toneless: String,
    pub han_simplified: Vec<String>,
    pub han_traditional: Vec<String>,
    pub headword: String,
    pub anchor: String,
    pub source: Source,
}

/// Counts reported after an export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermIndexReport {
    pub records: usize,
    /// One `(source, record count)` pair per source, including zero counts.
    pub by_source: Vec<(Source, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct RecordKey {
    key_tone: String,
    source_rank: u8,
    anchor: String,
    key_toneless: String,
}

#[derive(Debug)]
struct PendingRecord {
    source: Source,
    headword: String,
    han_simplified: BTreeSet<String>,
    han_traditional: BTreeSet<String>,
}

/// Write a deterministic term index to `destination`.
pub fn export_term_index(
    dictionary: &Dictionary,
    destination: &Path,
) -> Result<TermIndexReport, String> {
    let mut rows: BTreeMap<RecordKey, PendingRecord> = BTreeMap::new();

    for entry in &dictionary.entries {
        let anchor = entry
            .anchor
            .clone()
            .unwrap_or_else(|| entry.headword.clone());
        let mut represented = false;
        for alias in &entry.aliases {
            let (key_tone, key_toneless) = alias_keys(&alias.pinyin_toned, &alias.pinyin_ascii);
            if key_tone.is_empty() && key_toneless.is_empty() {
                continue;
            }
            represented = true;
            let simplified = [alias.simplified.clone()];
            let traditional = [alias.traditional.clone()];
            insert(
                &mut rows,
                key_tone,
                key_toneless,
                Source::Dictionary,
                anchor.clone(),
                entry.headword.clone(),
                &simplified,
                &traditional,
            );
        }
        // A few headwords are themselves pinyin (`wei2`); mirror the lookup
        // index and include those even when the entry has no alias line.
        if let Some(key_tone) = pinyin::toned_key(&entry.headword) {
            represented = true;
            insert(
                &mut rows,
                key_tone,
                pinyin::toneless_key(&entry.headword),
                Source::Dictionary,
                anchor.clone(),
                entry.headword.clone(),
                &[],
                &[],
            );
        }
        if !represented {
            // Two entries have no alias line. Keep them addressable by their
            // normalized English headword rather than dropping them.
            let key_toneless = normalize(&entry.headword);
            if !key_toneless.is_empty() {
                let mut simplified = Vec::new();
                let mut traditional = Vec::new();
                for alias in &entry.aliases {
                    if !alias.simplified.is_empty() {
                        simplified.push(alias.simplified.clone());
                    }
                    if !alias.traditional.is_empty() {
                        traditional.push(alias.traditional.clone());
                    }
                }
                insert(
                    &mut rows,
                    String::new(),
                    key_toneless,
                    Source::Dictionary,
                    anchor,
                    entry.headword.clone(),
                    &simplified,
                    &traditional,
                );
            }
        }
    }

    for (source, entries) in [
        (Source::Meridian, &dictionary.meridians),
        (Source::Medicinal, &dictionary.medicinals),
        (Source::Formulas, &dictionary.formulas),
    ] {
        for (index, entry) in entries.iter().enumerate() {
            let anchor = appendix_anchor(dictionary, source, index, entry);
            let (key_tone, key_toneless) = alias_keys(&entry.pinyin_toned, &entry.pinyin_ascii);
            let mut simplified = vec![entry.simplified.clone()];
            let mut traditional = vec![entry.traditional.clone()];
            // Appendix aliases are alternate Han names without script
            // metadata. Add each run to both arrays so a consumer can match
            // either form; duplicates are removed by the sets.
            for alias in &entry.aliases {
                for run in pinyin::han_runs(alias) {
                    simplified.push(run.clone());
                    traditional.push(run);
                }
            }
            if !key_tone.is_empty() || !key_toneless.is_empty() {
                insert(
                    &mut rows,
                    key_tone,
                    key_toneless,
                    source,
                    anchor,
                    entry.term.clone(),
                    &simplified,
                    &traditional,
                );
                continue;
            }
            // A handful of point or appendix records carry no pinyin. Keep
            // them addressable by their normalized term or identifier.
            let fallback = if entry.term.trim().is_empty() {
                entry.id.as_deref().map(normalize).unwrap_or_default()
            } else {
                normalize(&entry.term)
            };
            if !fallback.is_empty() {
                insert(
                    &mut rows,
                    String::new(),
                    fallback,
                    source,
                    anchor,
                    entry.term.clone(),
                    &simplified,
                    &traditional,
                );
            }
        }
    }

    // Weights/measures sections have no pinyin or Han fields. Use the
    // normalized title as the toneless key and the section number (or title)
    // as the locator that `get_entry` resolves.
    for section in &dictionary.weights {
        let key_toneless = normalize(&section.title);
        if key_toneless.is_empty() {
            continue;
        }
        let anchor = if section.number.is_empty() {
            section.title.clone()
        } else {
            section.number.clone()
        };
        insert(
            &mut rows,
            String::new(),
            key_toneless,
            Source::Weights,
            anchor,
            section.title.clone(),
            &[],
            &[],
        );
    }

    let records: Vec<TermIndexRecord> = rows
        .into_iter()
        .map(|(key, pending)| TermIndexRecord {
            key_tone: key.key_tone,
            key_toneless: key.key_toneless,
            han_simplified: pending.han_simplified.into_iter().collect(),
            han_traditional: pending.han_traditional.into_iter().collect(),
            headword: pending.headword,
            anchor: key.anchor,
            source: pending.source,
        })
        .collect();

    let by_source = [
        Source::Dictionary,
        Source::Meridian,
        Source::Medicinal,
        Source::Formulas,
        Source::Weights,
    ]
    .into_iter()
    .map(|source| {
        let count = records
            .iter()
            .filter(|record| record.source == source)
            .count();
        (source, count)
    })
    .collect();

    // The export promises that every `anchor` is a value `get_entry` resolves.
    // Checking here also catches a duplicate appendix id that would otherwise
    // silently point at the wrong source.
    for record in &records {
        let response = dictionary
            .entry(&EntryRequest {
                term: record.anchor.clone(),
                source: scope_for(record.source),
                max_chars: 1,
            })
            .map_err(|error| {
                format!(
                    "the term index target {:?} ({}) does not resolve: {error}",
                    record.anchor,
                    record.source.as_str()
                )
            })?;
        if response.source != record.source {
            return Err(format!(
                "the term index target {:?} resolves to {}, not {}; rebuild the dictionary data",
                record.anchor,
                response.source.as_str(),
                record.source.as_str()
            ));
        }
    }

    let mut bytes = serde_json::to_vec_pretty(&records)
        .map_err(|error| format!("cannot serialize the term index: {error}"))?;
    bytes.push(b'\n');
    write_atomically(destination, &bytes)?;

    Ok(TermIndexReport {
        records: records.len(),
        by_source,
    })
}

/// Pick a locator that `get_entry` resolves to this appendix entry.
///
/// Appendix 2 and appendix 3 reuse the same `[01.01.01]`-style numbering, and
/// `appendix_by_id` keeps only the first occurrence. Prefer the id when it
/// maps back to this exact entry; otherwise use the term, which is resolved
/// through the source-specific term map.
fn appendix_anchor(
    dictionary: &Dictionary,
    source: Source,
    index: usize,
    entry: &crate::dictionary::AppendixEntry,
) -> String {
    let reference = AppendixRef { source, index };
    if let Some(id) = &entry.id {
        let key = normalize(id);
        if dictionary
            .appendix_by_id
            .get(&key)
            .is_some_and(|mapped| *mapped == reference)
        {
            return id.clone();
        }
    }
    let term = normalize(&entry.term);
    if dictionary
        .appendix_by_term
        .get(&term)
        .is_some_and(|references| references.contains(&reference))
    {
        return entry.term.clone();
    }
    entry.id.clone().unwrap_or_else(|| entry.term.clone())
}

fn alias_keys(toned: &str, ascii: &str) -> (String, String) {
    let key_tone = pinyin::toned_key(toned)
        .or_else(|| pinyin::toned_key(ascii))
        .unwrap_or_default();
    let from_ascii = pinyin::toneless_key(ascii);
    let key_toneless = if from_ascii.is_empty() {
        pinyin::toneless_key(toned)
    } else {
        from_ascii
    };
    (key_tone, key_toneless)
}

#[allow(clippy::too_many_arguments)]
fn insert(
    rows: &mut BTreeMap<RecordKey, PendingRecord>,
    key_tone: String,
    key_toneless: String,
    source: Source,
    anchor: String,
    headword: String,
    han_simplified: &[String],
    han_traditional: &[String],
) {
    let key = RecordKey {
        key_tone,
        source_rank: source_rank(source),
        anchor,
        key_toneless,
    };
    let row = rows.entry(key).or_insert_with(|| PendingRecord {
        source,
        headword,
        han_simplified: BTreeSet::new(),
        han_traditional: BTreeSet::new(),
    });
    for value in han_simplified {
        if !value.is_empty() {
            row.han_simplified.insert((*value).to_owned());
        }
    }
    for value in han_traditional {
        if !value.is_empty() {
            row.han_traditional.insert((*value).to_owned());
        }
    }
}

fn source_rank(source: Source) -> u8 {
    match source {
        Source::Dictionary => 0,
        Source::Meridian => 1,
        Source::Medicinal => 2,
        Source::Formulas => 3,
        Source::Weights => 4,
    }
}

fn scope_for(source: Source) -> Scope {
    match source {
        Source::Dictionary => Scope::Dictionary,
        Source::Meridian => Scope::Meridian,
        Source::Medicinal => Scope::Medicinal,
        Source::Formulas => Scope::Formulas,
        Source::Weights => Scope::Weights,
    }
}

fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, bytes)
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))?;
    if path.exists() {
        fs::remove_file(path)
            .map_err(|error| format!("cannot replace {}: {error}", path.display()))?;
    }
    match fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            Err(format!("cannot install {}: {error}", path.display()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictionary::{Alias, Entry};

    fn entry(headword: &str, anchor: Option<&str>, aliases: Vec<Alias>) -> Entry {
        Entry {
            headword: headword.to_owned(),
            norm_headword: normalize(headword),
            file: "test.md".to_owned(),
            line: 1,
            anchor: anchor.map(str::to_owned),
            aliases,
            body: String::new(),
            norm_body: String::new(),
            links: Vec::new(),
        }
    }

    fn alias(simplified: &str, traditional: &str, toned: &str, ascii: &str) -> Alias {
        Alias {
            simplified: simplified.to_owned(),
            traditional: traditional.to_owned(),
            pinyin_toned: toned.to_owned(),
            pinyin_ascii: ascii.to_owned(),
        }
    }

    #[test]
    fn records_are_sorted_and_duplicate_keys_merge_han_forms() {
        let mut dictionary = Dictionary::empty();
        dictionary.entries.push(entry(
            "alpha",
            Some("a1ALP"),
            vec![
                alias("甲", "甲", "jiǎ", "jia3"),
                alias("甲别", "甲別", "jiǎ bié", "jia3 bie2"),
            ],
        ));
        dictionary.entries.push(entry(
            "alpha two",
            Some("a1ALT"),
            vec![alias("甲", "甲", "jiǎ", "jia3")],
        ));
        dictionary.build_indexes();

        let destination = std::env::temp_dir().join(format!(
            "mcp-chinese-dict-export-unit-{}.json",
            std::process::id()
        ));
        let report = export_term_index(&dictionary, &destination).expect("export succeeds");
        let bytes = fs::read(&destination).expect("export is readable");
        let records: Vec<TermIndexRecord> =
            serde_json::from_slice(&bytes).expect("export is valid JSON");
        let _ = fs::remove_file(&destination);

        assert_eq!(report.records, 3);
        assert_eq!(report.by_source[0], (Source::Dictionary, 3));
        assert_eq!(
            records
                .iter()
                .map(|record| (record.key_tone.as_str(), record.anchor.as_str()))
                .collect::<Vec<_>>(),
            [("jia3", "a1ALP"), ("jia3", "a1ALT"), ("jia3 bie2", "a1ALP")]
        );
        assert_eq!(records[0].han_simplified, ["甲"]);
        assert_eq!(records[0].han_traditional, ["甲"]);
        assert_eq!(records[2].han_simplified, ["甲别"]);
        assert_eq!(records[2].han_traditional, ["甲別"]);
    }
}
