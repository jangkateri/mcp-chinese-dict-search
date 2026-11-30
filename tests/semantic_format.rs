//! Byte-level conformance tests for `SEMANTIC-INDEX-FORMAT.md` version 1.

#![cfg(feature = "semantic")]

use mcp_chinese_dict_search::dictionary::{LookupRef, Source};
use mcp_chinese_dict_search::semantic::{IndexMetadata, SemanticIndex, SemanticRecord};

const HEADER: &str = concat!(
    r#"{"package_version":"9.9.9","document_version":1,"#,
    r#""dictionary_fingerprint":"0123456789abcdef","model_name":"test-model","#,
    r#""model_digest":"sha256:0123456789abcdef","dimensions":2,"count":2,"#,
    r#""profile_hash":"fedcba9876543210"}"#
);

fn metadata() -> IndexMetadata {
    IndexMetadata {
        package_version: "9.9.9".to_owned(),
        document_version: 1,
        dictionary_fingerprint: "0123456789abcdef".to_owned(),
        model_name: "test-model".to_owned(),
        model_digest: "sha256:0123456789abcdef".to_owned(),
        dimensions: 2,
        profile_hash: "fedcba9876543210".to_owned(),
    }
}

fn sample_index() -> SemanticIndex {
    SemanticIndex::new(
        metadata(),
        vec![
            SemanticRecord {
                reference: LookupRef {
                    source: Source::Dictionary,
                    index: 0,
                },
                vector: vec![1.0, 0.0],
            },
            SemanticRecord {
                reference: LookupRef {
                    source: Source::Formulas,
                    index: 7,
                },
                vector: vec![0.0, 1.0],
            },
        ],
    )
    .expect("the invented conformance index is valid")
}

fn push_record(bytes: &mut Vec<u8>, source: u8, index: u32, vector: [f32; 2]) {
    bytes.push(source);
    bytes.extend_from_slice(&index.to_le_bytes());
    for value in vector {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
}

#[test]
fn the_writer_emits_the_specified_v1_layout_byte_for_byte() {
    let index = sample_index();
    let bytes = index.to_bytes().expect("the index serializes");

    let mut expected = Vec::new();
    expected.extend_from_slice(b"MCDSEM01");
    expected.extend_from_slice(&1u32.to_le_bytes());
    expected.extend_from_slice(&(HEADER.len() as u32).to_le_bytes());
    expected.extend_from_slice(HEADER.as_bytes());
    push_record(&mut expected, 0, 0, [1.0, 0.0]);
    push_record(&mut expected, 3, 7, [0.0, 1.0]);

    assert_eq!(bytes, expected, "the v1 layout is byte-for-byte stable");

    let header_len = u32::from_le_bytes(bytes[12..16].try_into().expect("four bytes")) as usize;
    assert_eq!(header_len, HEADER.len());
    assert_eq!(&bytes[16..16 + header_len], HEADER.as_bytes());
    assert_eq!(
        bytes.len(),
        16 + header_len + 2 * (1 + 4 + 2 * 4),
        "no padding and no trailing bytes"
    );

    let parsed = SemanticIndex::from_bytes(&bytes).expect("the index round-trips");
    assert_eq!(parsed, index);
}

#[test]
fn a_missing_document_version_is_read_as_one() {
    let header = HEADER.replace(r#""document_version":1,"#, "");
    assert!(!header.contains("document_version"), "{header}");

    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"MCDSEM01");
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&(header.len() as u32).to_le_bytes());
    bytes.extend_from_slice(header.as_bytes());
    push_record(&mut bytes, 0, 0, [1.0, 0.0]);
    push_record(&mut bytes, 3, 7, [0.0, 1.0]);

    let parsed = SemanticIndex::from_bytes(&bytes).expect("the older header is accepted");
    assert_eq!(parsed.metadata.document_version, 1);
    assert_eq!(parsed.records, sample_index().records);
}

#[test]
fn the_reader_rejects_a_bad_version_magic_source_and_trailing_bytes() {
    let bytes = sample_index().to_bytes().expect("the index serializes");
    let header_len = u32::from_le_bytes(bytes[12..16].try_into().expect("four bytes")) as usize;
    let record_start = 16 + header_len;

    let mut bad_version = bytes.clone();
    bad_version[8..12].copy_from_slice(&2u32.to_le_bytes());
    assert!(
        SemanticIndex::from_bytes(&bad_version)
            .expect_err("version 2 is not defined")
            .contains("unsupported index format version 2")
    );

    let mut bad_magic = bytes.clone();
    bad_magic[0] = b'X';
    assert!(
        SemanticIndex::from_bytes(&bad_magic)
            .expect_err("the magic must match")
            .contains("magic")
    );

    let mut bad_source = bytes.clone();
    bad_source[record_start] = 9;
    assert!(
        SemanticIndex::from_bytes(&bad_source)
            .expect_err("source 9 is not defined")
            .contains("unknown source byte 9")
    );

    let mut trailing = bytes;
    trailing.push(0);
    assert!(
        SemanticIndex::from_bytes(&trailing)
            .expect_err("trailing bytes are invalid")
            .contains("file length")
    );
}
