//! Resolve extracted candidates against a complete in-memory workspace snapshot.
//! No filesystem probes, network requests, or inference from document text.

use crate::{
    config::ParsedConfigurationDocument,
    discovery::{DiscoveryResult, configured_target},
    identity::{DocumentId, DocumentIdentity, GovernedIdentifier, SourceId, derive_source_id},
    markdown::{ParsedMarkdownDocument, SourceSpan},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub struct Target {
    pub source_id: SourceId,
    /// Discovered sources without a parser have only a source identity.
    pub document_id: Option<DocumentId>,
    pub canonical_path: String,
}

impl From<&DocumentIdentity> for Target {
    fn from(doc: &DocumentIdentity) -> Self {
        Self {
            source_id: doc.source.source_id.clone(),
            document_id: Some(doc.document_id.clone()),
            canonical_path: doc.source.canonical_path.clone(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    Resolved(Target),
    Unresolved,
    Ambiguous(Vec<Target>),
    External,
    Noncanonical,
    RejectedRootEscape,
    InvalidPath,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationRule {
    GovernedIdentifier,
    FileLink,
    SameDocumentAnchor,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub struct RelationCandidate {
    pub source_id: SourceId,
    pub document_id: DocumentId,
    pub source_range: SourceSpan,
    pub rule: RelationRule,
    pub normalized_key: String,
    pub raw_reference: String,
    pub resolution: Resolution,
}

type Matches = BTreeSet<Target>;

#[derive(Default)]
struct Index {
    identifiers: BTreeMap<GovernedIdentifier, Matches>,
    paths: BTreeMap<String, Matches>,
}

impl Index {
    fn insert(&mut self, target: Target) {
        self.paths
            .entry(target.canonical_path.to_lowercase())
            .or_default()
            .insert(target);
    }

    fn link(
        &self,
        config: &ParsedConfigurationDocument,
        from: &DocumentIdentity,
        raw: &str,
    ) -> (String, Resolution) {
        let external = raw.starts_with("//")
            || raw.split_once(':').is_some_and(|(scheme, _)| {
                scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                    && scheme
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
            });
        if external {
            return (raw.into(), Resolution::External);
        }
        // Fragments qualify the candidate; resolution establishes document identity only.
        let (path, fragment) = raw.split_at(raw.find('#').unwrap_or(raw.len()));
        if path.is_empty() && !fragment.is_empty() {
            return (
                format!("{}{fragment}", from.source.canonical_path),
                Resolution::Resolved(from.into()),
            );
        }
        if path.starts_with('/') {
            return (raw.into(), Resolution::RejectedRootEscape);
        }
        if path.is_empty() || path.contains(['\\', '\0']) || path.ends_with('/') {
            return (raw.into(), Resolution::InvalidPath);
        }
        let mut components: Vec<_> = from.source.canonical_path.split('/').collect();
        components.pop();
        for part in path.split('/') {
            match part {
                "" | "." => (),
                ".." => {
                    if components.pop().is_none() {
                        return (raw.into(), Resolution::RejectedRootEscape);
                    }
                }
                name => components.push(name),
            }
        }
        if matches!(path.rsplit('/').next(), Some("." | "..")) {
            return (raw.into(), Resolution::InvalidPath);
        }
        let canonical = components.join("/");
        let result = match self.paths.get(&canonical.to_lowercase()) {
            Some(group) if group.len() > 1 => classify(group),
            Some(group) if group.first().is_some_and(|t| t.canonical_path == canonical) => {
                classify(group)
            }
            _ if configured_target(&canonical, &config.effective_configuration) => {
                Resolution::Unresolved
            }
            _ => Resolution::Noncanonical,
        };
        (format!("{canonical}{fragment}"), result)
    }
}

fn classify(group: &Matches) -> Resolution {
    match group.len() {
        0 => Resolution::Unresolved,
        1 => Resolution::Resolved(group.first().unwrap().clone()),
        _ => Resolution::Ambiguous(group.iter().cloned().collect()),
    }
}

/// Supply discovery, configuration and all parsed Markdown from the same snapshot.
/// Only discovered sources and the canonical configuration can be targets.
pub fn resolve_references(
    discovery: &DiscoveryResult,
    config: &ParsedConfigurationDocument,
    documents: &[ParsedMarkdownDocument],
) -> Vec<RelationCandidate> {
    let mut index = Index::default();
    index.insert((&config.identity).into());
    let mut parsed = BTreeMap::<_, Matches>::new();
    for doc in documents {
        parsed
            .entry(&doc.identity.source.source_id)
            .or_default()
            .insert((&doc.identity).into());
    }
    let mut canonical_ids = BTreeSet::new();
    for source in &discovery.sources {
        let id = derive_source_id(&source.canonical_path, &source.source_kind);
        if let Some(group) = parsed.get(&id) {
            for target in group {
                index.insert(target.clone());
            }
        } else if id != config.identity.source.source_id {
            index.insert(Target {
                source_id: id.clone(),
                document_id: None,
                canonical_path: source.canonical_path.clone(),
            });
        }
        canonical_ids.insert(id);
    }
    let canonical = || {
        documents
            .iter()
            .filter(|doc| canonical_ids.contains(&doc.identity.source.source_id))
    };
    for doc in canonical() {
        if let Some(key) = &doc.identity.explicit_governed_identifier {
            index
                .identifiers
                .entry(key.clone())
                .or_default()
                .insert((&doc.identity).into());
        }
    }
    let mut output = Vec::new();
    for doc in canonical() {
        let from = &doc.identity;
        let mut emit = |span: &SourceSpan, rule, normalized_key, raw: &str, resolution| {
            output.push(RelationCandidate {
                source_id: from.source.source_id.clone(),
                document_id: from.document_id.clone(),
                source_range: span.clone(),
                rule,
                normalized_key,
                raw_reference: raw.into(),
                resolution,
            });
        };
        for reference in &doc.identifier_references {
            let key = &reference.identifier;
            emit(
                &reference.source_range,
                RelationRule::GovernedIdentifier,
                format!("{}:{}", key.namespace, key.value),
                &key.value,
                index
                    .identifiers
                    .get(key)
                    .map_or(Resolution::Unresolved, classify),
            );
        }
        for link in &doc.links {
            let raw = &link.destination;
            let rule = if raw.starts_with('#') {
                RelationRule::SameDocumentAnchor
            } else {
                RelationRule::FileLink
            };
            let (key, resolution) = index.link(config, from, raw);
            emit(&link.source_range, rule, key, raw, resolution);
        }
    }
    output.sort();
    output
}
