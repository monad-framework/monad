use monad_core::{
    config::parse_monad_configuration,
    discovery::{DiscoveredSource, DiscoveryResult, SourceKindCandidate},
    identity::{DocumentIdentity, SourceRecord},
    markdown::{markdown_parser_contract, parse_markdown},
    ontology::{EdgeKind, Node, Relation, Violation},
    resolution::{RelationCandidate, Resolution, resolve_references},
    workspace::{CliOverrides, bootstrap},
};
use std::path::Path;

fn fixture() -> (DocumentIdentity, Vec<RelationCandidate>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = parse_monad_configuration(
        include_bytes!("../../../monad.toml"),
        &bootstrap(Some(&root), &CliOverrides::default())
            .unwrap()
            .configuration,
    )
    .unwrap();
    assert!(Relation::declaration(&config.identity).unwrap().is_none());
    let mut sources = Vec::new();
    let mut docs = Vec::new();
    for (path, text) in [
        (
            "from.md",
            "# ADR-0001: Subject\nADR-0002 ADR-0003 ADR-9999\n[self](#subject) [data](data.yaml) [web](https://example.invalid) [bad](../bad.md) [excluded](target/no.md) [invalid](path/)\n[local](peer.md)",
        ),
        ("peer.md", "# ADR-0002: Unique"),
        ("a.md", "# ADR-0003: One"),
        ("b.md", "# ADR-0003: Two"),
    ] {
        let source = DiscoveredSource {
            canonical_path: path.into(),
            source_kind: SourceKindCandidate::Markdown,
            provenance: vec![],
        };
        let bytes = text.as_bytes();
        docs.push(parse_markdown(
            SourceRecord::from_discovered(&source, bytes, markdown_parser_contract()),
            bytes,
        ));
        sources.push(source);
    }
    sources.push(DiscoveredSource {
        canonical_path: "data.yaml".into(),
        source_kind: SourceKindCandidate::Yaml,
        provenance: vec![],
    });
    let doc = docs[0].identity.clone();
    let refs = resolve_references(
        &DiscoveryResult {
            sources,
            diagnostics: vec![],
        },
        &config,
        &docs,
    )
    .into_iter()
    .filter(|r| r.source_id == doc.source.source_id)
    .collect();
    (doc, refs)
}

fn find(items: &[RelationCandidate], key: &str) -> RelationCandidate {
    items
        .iter()
        .find(|c| c.raw_reference == key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .clone()
}

#[test]
fn roles_and_identity_are_preserved() {
    let (doc, refs) = fixture();
    let node = Node::Document(doc.document_id.clone());
    let source = Node::Source(doc.source.source_id.clone());
    assert_eq!(
        Relation::definition(&doc).unwrap().edge(),
        Some((source, EdgeKind::Defines, node.clone()))
    );
    let declaration = Relation::declaration(&doc).unwrap().unwrap();
    assert_eq!(declaration.source_id(), &doc.source.source_id);
    assert_eq!(
        declaration.edge(),
        Some((
            node.clone(),
            EdgeKind::Declares,
            Node::Identifier(doc.explicit_governed_identifier.clone().unwrap())
        ))
    );
    let edge = |raw| {
        Relation::reference(&doc, find(&refs, raw))
            .unwrap()
            .edge()
            .unwrap()
    };
    assert_eq!(edge("#subject"), (node.clone(), EdgeKind::References, node));
    assert!(matches!(edge("data.yaml").2, Node::Source(_)));
    assert!(matches!(edge("peer.md").2, Node::Document(_)));
    assert_eq!(edge("ADR-0002"), edge("peer.md"));
    assert_eq!(
        find(&refs, "peer.md").source_range.byte_end,
        doc.source.byte_length
    );
}

#[test]
fn uncertain_and_rejected_mentions_keep_evidence_without_edges() {
    let (doc, refs) = fixture();
    for key in [
        "ADR-0003",
        "ADR-9999",
        "https://example.invalid",
        "../bad.md",
        "target/no.md",
        "path/",
    ] {
        let candidate = find(&refs, key);
        let fact = Relation::reference(&doc, candidate.clone()).unwrap();
        assert_eq!(fact.candidate(), Some(&candidate));
        assert_eq!(fact.edge(), None);
    }
}

#[test]
fn malformed_assertions_report_the_referring_location() {
    let (doc, refs) = fixture();
    let reject = |c: RelationCandidate, expected| {
        let span = c.source_range.clone();
        let err = Relation::reference(&doc, c).unwrap_err();
        assert_eq!(err.violation, expected);
        assert_eq!(err.source_id, doc.source.source_id);
        assert_eq!(err.range, Some(span));
    };
    let base = find(&refs, "peer.md");
    let mut c = base.clone();
    c.document_id.0.push('x');
    reject(c, Violation::IdentityMismatch);
    let mut c = base.clone();
    c.normalized_key.clear();
    reject(c, Violation::EmptyKey);
    let mut c = base.clone();
    c.source_range.byte_end += 1;
    reject(c, Violation::InvalidRange);
    let mut c = base.clone();
    c.source_range.byte_end = c.source_range.byte_start;
    reject(c, Violation::InvalidRange);
    let mut c = base.clone();
    c.source_range.line_start = 0;
    reject(c, Violation::InvalidRange);
    let mut c = find(&refs, "#subject");
    c.resolution = base.resolution.clone();
    reject(c, Violation::InvalidAnchor);
    let mut c = find(&refs, "ADR-0002");
    c.resolution = Resolution::External;
    reject(c, Violation::RuleMismatch);
    let mut c = base;
    c.normalized_key = "other.md".into();
    reject(c, Violation::InvalidTarget);
    let mut broken = doc.clone();
    broken.source.canonical_path = "../outside.md".into();
    assert_eq!(
        Relation::definition(&broken).unwrap_err().violation,
        Violation::IdentityMismatch
    );
    let mut broken = doc.clone();
    broken
        .explicit_governed_identifier
        .as_mut()
        .unwrap()
        .namespace
        .clear();
    assert_eq!(
        Relation::declaration(&broken).unwrap_err().violation,
        Violation::EmptyKey
    );
}

#[test]
fn ambiguity_requires_multiple_distinct_targets() {
    let (doc, refs) = fixture();
    let mut c = find(&refs, "ADR-0003");
    let Resolution::Ambiguous(group) = &mut c.resolution else {
        panic!()
    };
    group[1] = group[0].clone();
    assert_eq!(
        Relation::reference(&doc, c).unwrap_err().violation,
        Violation::InvalidAmbiguity
    );
}

#[test]
fn relation_order_and_ambiguity_are_permutation_stable() {
    let (doc, mut refs) = fixture();
    let ordered = |items: &[RelationCandidate]| {
        let mut facts: Vec<_> = items
            .iter()
            .cloned()
            .map(|c| Relation::reference(&doc, c).unwrap())
            .collect();
        facts.sort();
        facts
    };
    let expected = ordered(&refs);
    for _ in 0..refs.len() {
        refs.rotate_left(1);
        for c in &mut refs {
            if let Resolution::Ambiguous(group) = &mut c.resolution {
                group.reverse();
            }
        }
        assert_eq!(ordered(&refs), expected);
    }
}

#[test]
fn conflicting_source_claims_cannot_create_edges_or_ambiguity() {
    let (doc, refs) = fixture();
    let mut c = find(&refs, "peer.md");
    let Resolution::Resolved(target) = &mut c.resolution else {
        panic!()
    };
    target.source_id = doc.source.source_id.clone();
    assert_eq!(
        Relation::reference(&doc, c).unwrap_err().violation,
        Violation::InvalidTarget
    );
    let mut c = find(&refs, "ADR-0003");
    let Resolution::Ambiguous(group) = &mut c.resolution else {
        panic!()
    };
    group[1].source_id = group[0].source_id.clone();
    assert_eq!(
        Relation::reference(&doc, c).unwrap_err().violation,
        Violation::InvalidAmbiguity
    );
}
