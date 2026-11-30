//! End-to-end tests for the deterministic term-index export.

mod support;

use std::fs;
use std::path::Path;

use mcp_chinese_dict_search::dictionary::{Dictionary, EntryRequest, Scope, export_term_index};
use serde_json::Value;

fn destination(name: &str) -> std::path::PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "mcp-chinese-dict-term-export-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("term-export test directory is created");
    directory.join("term-index.json")
}

fn read_records(path: &Path) -> Vec<Value> {
    serde_json::from_slice(&fs::read(path).expect("term index is readable"))
        .expect("term index is valid JSON")
}

fn scope_for(source: &str) -> Scope {
    match source {
        "dictionary" => Scope::Dictionary,
        "meridian" => Scope::Meridian,
        "medicinal" => Scope::Medicinal,
        "formulas" => Scope::Formulas,
        "weights" => Scope::Weights,
        other => panic!("unexpected source {other:?}"),
    }
}

#[test]
fn export_is_deterministic_sorted_and_every_anchor_resolves() {
    let data = support::fixture_dir();
    let dictionary = Dictionary::load(&data).expect("fixture dictionary loads");

    let first_path = destination("first");
    let second_path = destination("second");
    let first = export_term_index(&dictionary, &first_path).expect("first export succeeds");
    let second = export_term_index(&dictionary, &second_path).expect("second export succeeds");

    let first_bytes = fs::read(&first_path).expect("first export is readable");
    let second_bytes = fs::read(&second_path).expect("second export is readable");
    assert_eq!(first_bytes, second_bytes, "two runs are byte-identical");
    assert_eq!(first.records, second.records);

    let records = read_records(&first_path);
    assert_eq!(records.len(), first.records);
    assert!(
        records
            .windows(2)
            .all(|pair| pair[0]["key_tone"].as_str() <= pair[1]["key_tone"].as_str()),
        "records are sorted by key_tone"
    );

    let find = |source: &str, key: &str, anchor: &str| {
        records
            .iter()
            .find(|record| {
                record["source"] == source
                    && record["key_tone"] == key
                    && record["anchor"] == anchor
            })
            .unwrap_or_else(|| panic!("missing {source} {key} -> {anchor} in {records:?}"))
    };

    let alpha = find("dictionary", "jia3", "a1ALP");
    assert_eq!(alpha["key_toneless"], "jia");
    assert_eq!(alpha["han_simplified"], serde_json::json!(["甲"]));
    assert_eq!(alpha["han_traditional"], serde_json::json!(["甲"]));
    find("dictionary", "jia3 zhong3", "a1ASW");
    find("medicinal", "jia3 gen1", "01.01.01");
    find("formulas", "jia3 gen1 tang1", "Jia Decoction");
    find("meridian", "jia3 san1 li3", "AA-1");

    for record in &records {
        let anchor = record["anchor"]
            .as_str()
            .expect("every record has an anchor");
        let source = record["source"]
            .as_str()
            .expect("every record has a source");
        let response = dictionary
            .entry(&EntryRequest {
                term: anchor.to_owned(),
                source: scope_for(source),
                max_chars: 200,
            })
            .unwrap_or_else(|error| panic!("{source} anchor {anchor:?} does not resolve: {error}"));
        assert_eq!(response.source.as_str(), source);
    }

    let by_source = first
        .by_source
        .iter()
        .map(|(source, count)| (source.as_str(), *count))
        .collect::<Vec<_>>();
    assert_eq!(
        by_source,
        [
            ("dictionary", 7),
            ("meridian", 1),
            ("medicinal", 1),
            ("formulas", 1),
            ("weights", 3),
        ]
    );
}

#[test]
fn the_cli_export_mode_writes_the_file_and_reports_source_counts() {
    let path = destination("cli");
    let mut command = support::server_command();
    command.arg("--export-term-index").arg(&path);
    let output = command.output().expect("export command runs");
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "export command failed: {stderr}\nstdout: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        output.stdout.is_empty(),
        "one-shot export writes no JSON-RPC: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        stderr.contains("exported 13 term records"),
        "source counts are logged: {stderr}"
    );
    assert!(stderr.contains("dictionary 7, meridian 1"), "{stderr}");
    assert!(path.exists(), "export file exists: {}", path.display());
}

#[test]
fn export_output_is_not_a_committed_artifact() {
    let ignored = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(".gitignore"))
        .expect(".gitignore is readable");
    assert!(
        ignored.contains("term-index*.json"),
        "the documented export filename is ignored"
    );
}
