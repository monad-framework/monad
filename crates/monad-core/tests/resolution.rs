use monad_core::{
    config::{ParsedConfigurationDocument, parse_monad_configuration},
    discovery::{DiscoveryResult, SourceKindCandidate, discover_workspace},
    identity::SourceRecord,
    markdown::{ParsedMarkdownDocument, markdown_parser_contract, parse_markdown},
    resolution::{RelationRule, Resolution, resolve_references},
    workspace::{CliOverrides, bootstrap},
};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

const INPUT: &str = "ADR-0001 ADR-0002 ADR-9999
[relative](./peer.md#detail) [other](../other/peer.md) [anchor](#here)
[bad](../../outside.md) [absolute](/peer.md) [excluded](private/peer.md)
[missing](absent.md) [wrong](PEER.md) [other](notes.txt)
[web](https://example.invalid/x) [mail](mailto:user@example.invalid) [net](//example.invalid)
[case](A.md) [config](../monad.toml) [yaml](data.yaml)
[default](../machine/fake.md) [windows](..\\..\\escape.md)
";

fn snapshot() -> (
    DiscoveryResult,
    ParsedConfigurationDocument,
    Vec<ParsedMarkdownDocument>,
) {
    let root = std::env::temp_dir().join(format!(
        "monad-resolution-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    for (path, body) in [
        (
            "monad.toml",
            "schema_version = 1\n[project]\nid = \"demo\"\nname = \"Demo\"\n[artifacts]\ndocs = [\"**/*.md\", \"**/*.yaml\"]\n[exclude]\npaths = [\"docs/private/**\"]\n",
        ),
        ("docs/from.md", INPUT),
        ("docs/peer.md", "# ADR-0001: Unique\n## Detail"),
        ("other/peer.md", "# ADR-0002: Duplicate"),
        ("other/copy.md", "# ADR-0002: Duplicate"),
        ("docs/private/peer.md", "# ADR-9999: Excluded"),
        ("machine/fake.md", ""),
        ("docs/data.yaml", "value: 1"),
        ("docs/A.md", ""),
        ("docs/notes.txt", ""),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, body).unwrap();
    }
    let effective = bootstrap(Some(&root), &CliOverrides::default())
        .unwrap()
        .configuration;
    let config =
        parse_monad_configuration(&fs::read(root.join("monad.toml")).unwrap(), &effective).unwrap();
    let mut discovery = discover_workspace(&root, &effective).unwrap();
    let docs = discovery
        .sources
        .iter()
        .filter(|s| s.source_kind == SourceKindCandidate::Markdown)
        .map(|s| {
            let bytes = fs::read(root.join(&s.canonical_path)).unwrap();
            parse_markdown(
                SourceRecord::from_discovered(s, &bytes, markdown_parser_contract()),
                &bytes,
            )
        })
        .collect();
    // Represent a second spelling even on case-insensitive hosts.
    let mut alias = discovery
        .sources
        .iter()
        .find(|s| s.canonical_path == "docs/A.md")
        .unwrap()
        .clone();
    alias.canonical_path = "docs/a.md".into();
    discovery.sources.push(alias);
    // Resolution must use only the captured inputs.
    fs::remove_dir_all(root).unwrap();
    (discovery, config, docs)
}

#[test]
fn complete_snapshot_preserves_identity_rules_and_failures() {
    let (discovery, config, docs) = snapshot();
    let from = &docs
        .iter()
        .find(|d| d.identity.source.canonical_path == "docs/from.md")
        .unwrap()
        .identity;
    let output = resolve_references(&discovery, &config, &docs);
    let get = |raw: &str| {
        output
            .iter()
            .find(|r| r.source_id == from.source.source_id && r.raw_reference == raw)
            .unwrap_or_else(|| panic!("missing {raw}"))
    };
    let id = get("ADR-0001");
    assert_eq!(id.document_id, from.document_id);
    assert_eq!(id.source_range.byte_start, 0);
    assert_eq!(id.rule, RelationRule::GovernedIdentifier);
    assert_eq!(id.normalized_key, "adr:ADR-0001");
    let peer = get("./peer.md#detail");
    assert_eq!(peer.normalized_key, "docs/peer.md#detail");
    assert_eq!(peer.rule, RelationRule::FileLink);
    assert_eq!(id.resolution, peer.resolution);
    for (raw, path) in [
        ("ADR-0001", "docs/peer.md"),
        ("../other/peer.md", "other/peer.md"),
        ("#here", "docs/from.md"),
        ("../monad.toml", "monad.toml"),
        ("data.yaml", "docs/data.yaml"),
    ] {
        let Resolution::Resolved(target) = &get(raw).resolution else {
            panic!("{raw}")
        };
        assert_eq!(target.canonical_path, path);
        assert_eq!(target.document_id.is_some(), path != "docs/data.yaml");
    }
    assert_eq!(get("#here").rule, RelationRule::SameDocumentAnchor);
    for raw in ["ADR-0002", "A.md"] {
        assert!(
            matches!(&get(raw).resolution,Resolution::Ambiguous(v) if v.len()==2 && v[0].source_id!=v[1].source_id)
        );
    }
    for raw in ["ADR-9999", "absent.md", "PEER.md"] {
        assert_eq!(get(raw).resolution, Resolution::Unresolved);
    }
    for raw in ["private/peer.md", "../machine/fake.md", "notes.txt"] {
        assert_eq!(get(raw).resolution, Resolution::Noncanonical);
    }
    for raw in ["../../outside.md", "/peer.md"] {
        assert_eq!(get(raw).resolution, Resolution::RejectedRootEscape);
    }
    assert_eq!(get("..\\..\\escape.md").resolution, Resolution::InvalidPath);
    for raw in [
        "https://example.invalid/x",
        "mailto:user@example.invalid",
        "//example.invalid",
    ] {
        assert_eq!(get(raw).resolution, Resolution::External);
    }
}

#[test]
fn identifier_namespace_is_exact() {
    let (discovery, config, mut docs) = snapshot();
    let from = docs
        .iter_mut()
        .find(|d| d.identity.source.canonical_path == "docs/from.md")
        .unwrap();
    from.identifier_references[0].identifier.namespace = "other".into();
    let output = resolve_references(&discovery, &config, &docs);
    assert_eq!(
        output
            .iter()
            .find(|r| r.normalized_key == "other:ADR-0001")
            .unwrap()
            .resolution,
        Resolution::Unresolved
    );
}

fn shuffle<T>(items: &mut [T], seed: &mut u64) {
    for i in (1..items.len()).rev() {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        items.swap(i, (*seed >> 32) as usize % (i + 1));
    }
}

#[test]
fn shuffled_inputs_have_identical_serialized_output() {
    let (mut discovery, config, mut docs) = snapshot();
    let baseline = resolve_references(&discovery, &config, &docs);
    assert!(baseline.is_sorted());
    let bytes = serde_json::to_vec(&baseline).unwrap();
    let mut seed = 6;
    for _ in 0..128 {
        shuffle(&mut discovery.sources, &mut seed);
        shuffle(&mut docs, &mut seed);
        for doc in &mut docs {
            shuffle(&mut doc.links, &mut seed);
            shuffle(&mut doc.identifier_references, &mut seed);
        }
        assert_eq!(
            serde_json::to_vec(&resolve_references(&discovery, &config, &docs)).unwrap(),
            bytes
        );
    }
}
