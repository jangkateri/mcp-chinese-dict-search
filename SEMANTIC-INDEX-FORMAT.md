# Semantic index format — `MCDSEM01`, version 1

This document is the normative on-disk specification for the semantic index produced by
`mcp-chinese-dict-search`. It describes the bytes a compatible reader must accept and the identity
rules a compatible writer must record. It does not describe the MCP protocol or the dictionary
Markdown format.

The reference implementation is `src/semantic/index.rs`; the byte-level conformance test is
`tests/semantic_format.rs`.

## 1. Scope and stability

- **Format version:** `1`.
- **Magic:** the eight ASCII bytes `MCDSEM01`.
- All multi-byte integers and floating-point values are **little-endian**.
- Floating-point values are IEEE-754 binary32 (`f32`).
- The file contains no padding and no trailing bytes.
- A reader must reject a version it does not implement; version 1 readers accept only version 1.
- A writer must emit the layout below exactly. A reader must accept any JSON object member order in
  the header; the reference writer emits the order shown in §3.

Version 1 is the only defined format. A quantized vector type (`f16`, `int8`, or similar) would
require a new format version and is not part of this specification.

## 2. File layout

| Offset | Size | Field |
|---:|---:|---|
| `0` | 8 | Magic: `MCDSEM01` |
| `8` | 4 | Format version: `u32`, value `1` |
| `12` | 4 | Header length: `u32`, number of bytes in the JSON header |
| `16` | `header_length` | Header: UTF-8 JSON object, no BOM, no NUL terminator |
| `16 + header_length` | `record_size × count` | Records, concatenated in order |

`record_size` is:

```text
1 + 4 + (dimensions × 4)
```

A file is valid only when its length is exactly:

```text
16 + header_length + (count × record_size)
```

Limits:

| Limit | Value |
|---|---:|
| Header length | 65,536 bytes |
| Whole file | 268,435,456 bytes (256 MiB) |
| Dimensions | 1–4,096 |
| Records | 0–100,000 |
| Each header string | 4,096 bytes |

## 3. Header JSON

The header is a compact UTF-8 JSON object with these members:

| Member | JSON type | Meaning |
|---|---|---|
| `package_version` | string | Version of the program that wrote the file. **Informational only**; it is not part of index compatibility. |
| `document_version` | number (`u32`) | Version of the document text and record ordering. Current value: `1`. A missing member is read as `1` (files written before this field existed). |
| `dictionary_fingerprint` | string | 16 lowercase hexadecimal digits: the FNV-1a 64-bit fingerprint of the dictionary source content (§7). |
| `model_name` | string | Embedding model name exactly as configured, for example `qwen3-embedding:0.6b`. |
| `model_digest` | string | Model digest exactly as reported by the model server, for example `sha256:0123456789abcdef…`. |
| `dimensions` | number (`u32`) | Vector width, 1–4,096. |
| `count` | number (`u32`) | Number of records, 0–100,000. |
| `profile_hash` | string | 16 lowercase hexadecimal digits: the FNV-1a 64-bit hash of the embedding profile (§8). |

The reference writer serializes the object in the order above with compact separators. Readers
must accept any member order and may ignore unknown members, but must not use unknown members for
identity.

A missing `document_version` is the only member with a default. All other members are required.

## 4. Record layout

Each record is:

| Offset within record | Size | Field |
|---:|---:|---|
| `0` | 1 | Source byte |
| `1` | 4 | Source-local index: `u32` |
| `5` | `dimensions × 4` | Vector components as little-endian `f32` |

### Source byte

| Value | Source | Index meaning |
|---:|---|---|
| `0` | `dictionary` | Zero-based position in the main dictionary entry list |
| `1` | `meridian` | Zero-based position in the meridian/acupuncture-point appendix |
| `2` | `medicinal` | Zero-based position in the medicinal-agent appendix |
| `3` | `formulas` | Zero-based position in the herbal-formula appendix |
| `4` | `weights` | Zero-based position in the weights/measures sections |

Any other byte is invalid.

### Record order

Records are emitted in this order, and the order is part of `document_version`:

1. main dictionary entries;
2. meridian appendix entries;
3. medicinal appendix entries;
4. formula appendix entries;
5. weights/measures sections.

Within each source, records follow the source's parsed order. The source-local index in the record
is the position in that order, not an anchor or identifier. A reader must not infer dictionary
semantics from the index; it must map it back through the same dictionary load.

A valid index contains at most one record for each `(source, index)` pair. Duplicate references are
invalid.

## 5. Vector normalization

- Every component must be finite; NaN and infinity are invalid.
- Every stored vector must have an L2 norm within **0.02** of `1.0`:

```text
abs(sqrt(sum(component²)) - 1.0) <= 0.02
```

The reference search divides by the query vector's norm and treats stored vectors as unit length.
A writer that stores unnormalized vectors produces incorrect cosine scores and is not conformant.

The vector is the output of the configured embedding model. The format does not define a
model-independent vector; two indexes are interchangeable only when their model identity and
profile identity match.

## 6. Validation rules

A conformant reader must reject, with an actionable error, at least:

1. a file larger than 256 MiB;
2. a magic value other than `MCDSEM01`;
3. a format version other than `1`;
4. a header longer than 65,536 bytes;
5. a header that is not valid UTF-8 JSON, or lacks a required member;
6. a header string longer than 4,096 bytes;
7. dimensions outside `1..=4096`;
8. a record count above `100,000`;
9. a file length that does not exactly match `count` records with no trailing bytes;
10. an unknown source byte;
11. a non-finite vector component;
12. a vector whose norm is outside the tolerance in §5;
13. two records with the same `(source, index)`.

The reference reader reports these as load errors. It never silently truncates a record, guesses a
missing header field, or reuses a stale index.

## 7. Dictionary fingerprint

The semantic index uses the dictionary **content fingerprint**, not the lookup-cache fingerprint.
It is FNV-1a 64-bit with:

```text
offset basis = 0xcbf29ce484222325
prime        = 0x100000001b3
```

For each byte: `hash = (hash XOR byte) * prime`, with wrapping 64-bit arithmetic.

The input is built from the main dictionary files, the three parsed appendices, the weights file,
and the index file when present. Sort the documents by `(name, content)`, then feed each document
into one running hash in this order:

```text
name bytes || 0x00 || content bytes || 0x00
```

The result is formatted as exactly 16 lowercase hexadecimal digits. The same function is used by
the lookup cache and the semantic index, so a source-content change invalidates both.

## 8. Embedding profile hash

`profile_hash` identifies every embedding-affecting profile field. It is FNV-1a 64-bit using the
same basis and prime as §7, over these UTF-8 strings in order:

1. the literal `embedding-profile-v1`;
2. `query_prefix`;
3. `document_prefix`;
4. `query_instruction`, or the empty string when absent;
5. `num_ctx` in decimal;
6. `max_input_chars` in decimal.

Each string is hashed, then a NUL byte (`0x00`) is hashed. The result is 16 lowercase hexadecimal
digits.

`min_similarity` and the profile family name are **not** hashed: they affect ranking policy, not
the vectors. A change to any hashed field makes the index incompatible and requires a rebuild.

## 9. Document construction and embedding input

The index does not store document text, so a compatible writer must reproduce the same documents
before calling its model. The reference order is the record order in §4. The reference text for
each document is the non-empty, trimmed fields below joined with a single `\n`:

- **Main entry:** headword; each alias's simplified form, traditional form, tone-marked pinyin, and
  tone-numbered/ASCII pinyin; then the plain-text body. Repeated fields are emitted once.
- **Meridian, medicinal, or formula entry:** term; identifier when present; simplified form;
  traditional form; tone-marked pinyin; tone-numbered/ASCII pinyin; each alias; then the plain-text
  body. Repeated fields are emitted once.
- **Weights/measures section:** number; title; plain-text body.

`document::DocumentProfile` has a `document_prefix` field. The current builder uses its default,
which is the empty string. The embedding profile's `document_prefix` is applied by the embedder to
each document text before the request; its value is covered by `profile_hash`. Thus the actual
model input is:

```text
embedding_profile.document_prefix + document_text
```

The plain-text conversion of Markdown is part of the reference implementation and is not encoded in
the index. Two writers that produce different document text may still produce a structurally valid
index, but their vectors are not interchangeable.

## 10. Identity and reuse

An index is reusable only when all of these match the current dictionary and model:

- format version;
- `document_version`;
- `dictionary_fingerprint`;
- `model_name`;
- `model_digest`;
- `dimensions`;
- `profile_hash`.

`package_version` is **not** part of this list. A patch release or documentation-only rebuild does
not invalidate an index. A changed dictionary, model tag digest, profile, or document-construction
version does.

A writer must not silently overwrite the last known-good index for another digest. The reference
implementation writes a new digest-keyed file and retains the old one for rollback.

## 11. Cache path naming

The reference path is:

```text
<dictionary-stem>.semantic-cache-v1.<fingerprint>.<model>.<digest16>.bin
```

- `dictionary-stem` is the file stem of the configured data path, else its file name, else
  `dictionary`.
- `fingerprint` is the 16-hex content fingerprint from §7.
- `model` is the model name lowercased; each run of non-ASCII-alphanumeric characters becomes one
  `-`.
- `digest16` is the first 16 ASCII hexadecimal digits after the last `:` in `model_digest`; if none
  exist, the literal `nohash`.
- The file is placed in `--cache-dir` / `MCP_CHINESE_DICT_CACHE_DIR`, or beside the dictionary when
  no cache directory is configured.

The path is a cache convention, not part of the byte format. A reader must rely on the header
identity fields, not on the filename.

## 12. Conformance

`tests/semantic_format.rs` builds a two-record index from invented data and checks:

- every byte of the magic, version, header length, header JSON, and both records;
- the header field order emitted by the reference writer;
- the source-byte and `u32` index encoding;
- the `f32` vector encoding;
- `from_bytes` round-tripping;
- a missing `document_version` being read as `1`;
- rejection of an unknown source byte, a bad version, a bad magic value, and trailing bytes.

A reader that accepts the same bytes and applies §6 is compatible with version 1.
