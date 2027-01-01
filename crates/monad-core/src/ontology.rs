//! Local graph vocabulary. No collection, traversal, or interchange format.
//!
//! A definition links a source to its document. A declaration links that
//! document to a governed key. A reference has a destination only when the
//! resolver found one. An unresolved mention remains inspectable evidence.
//! Ordering here is for in-memory comparison, not a persistent encoding.

use crate::{
    identity::{
        DocumentId, DocumentIdentity, GovernedIdentifier, SourceId, derive_explicit_document_id,
        derive_path_document_id, derive_source_id,
    },
    markdown::SourceSpan,
    resolution::{RelationCandidate, RelationRule, Resolution, Target},
};

/// Node classes remain distinct even when their textual keys coincide.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Node {
    Source(SourceId),
    Document(DocumentId),
    Identifier(GovernedIdentifier),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum EdgeKind {
    Defines,
    Declares,
    References,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Violation {
    IdentityMismatch,
    EmptyKey,
    InvalidRange,
    InvalidTarget,
    InvalidAnchor,
    InvalidAmbiguity,
    RuleMismatch,
}

/// The location belongs to the referring document, even on identity failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub violation: Violation,
    pub source_id: SourceId,
    pub range: Option<SourceSpan>,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Fact {
    Definition,
    Declaration(GovernedIdentifier),
    Reference(Box<RelationCandidate>),
}

/// A validated local assertion. Constructors bind endpoint roles and retain
/// the defining source even for a document with a path-independent ID.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Relation {
    source: SourceId,
    document: DocumentId,
    fact: Fact,
}

fn canonical(path: &str) -> bool {
    !path.contains(['\\', '\0']) && !path.split('/').any(|part| matches!(part, "" | "." | ".."))
}

fn check_document(doc: &DocumentIdentity) -> Result<(), Violation> {
    let source = &doc.source;
    if doc.document_kind.trim().is_empty() || source.canonical_path.trim().is_empty() {
        return Err(Violation::EmptyKey);
    }
    let expected = match &doc.explicit_governed_identifier {
        Some(id) => {
            if id.namespace.trim().is_empty() || id.value.trim().is_empty() {
                return Err(Violation::EmptyKey);
            }
            derive_explicit_document_id(&doc.document_kind, id)
        }
        None => derive_path_document_id(&source.source_id, &doc.document_kind),
    };
    if !canonical(&source.canonical_path)
        || source.source_id != derive_source_id(&source.canonical_path, &source.source_kind)
        || doc.document_id != expected
    {
        return Err(Violation::IdentityMismatch);
    }
    Ok(())
}

fn check_target(
    doc: &DocumentIdentity,
    target: &Target,
    rule: &RelationRule,
) -> Result<(), Violation> {
    // A self-reference must agree with the known document. Other documents
    // require the complete source index to verify their identities.
    if (target.source_id == doc.source.source_id
        || target.canonical_path == doc.source.canonical_path)
        && target != &Target::from(doc)
    {
        return Err(Violation::InvalidTarget);
    }
    if !canonical(&target.canonical_path)
        || target.canonical_path.trim().is_empty()
        || target.source_id.0.trim().is_empty()
        || target
            .document_id
            .as_ref()
            .is_some_and(|id| id.0.trim().is_empty())
        || (*rule == RelationRule::GovernedIdentifier && target.document_id.is_none())
    {
        return Err(Violation::InvalidTarget);
    }
    Ok(())
}

fn check_reference(
    doc: &DocumentIdentity,
    candidate: &mut RelationCandidate,
) -> Result<(), Violation> {
    if candidate.source_id != doc.source.source_id || candidate.document_id != doc.document_id {
        return Err(Violation::IdentityMismatch);
    }
    let span = &candidate.source_range;
    if span.byte_start >= span.byte_end
        || span.byte_end > doc.source.byte_length
        || span.line_start == 0
        || span.line_start > span.line_end
    {
        return Err(Violation::InvalidRange);
    }
    let raw = &candidate.raw_reference;
    if raw.trim().is_empty() || candidate.normalized_key.trim().is_empty() {
        return Err(Violation::EmptyKey);
    }
    match candidate.rule {
        RelationRule::SameDocumentAnchor => {
            if !raw.starts_with('#')
                || candidate.normalized_key != format!("{}{raw}", doc.source.canonical_path)
                || candidate.resolution != Resolution::Resolved(Target::from(doc))
            {
                return Err(Violation::InvalidAnchor);
            }
        }
        RelationRule::GovernedIdentifier => {
            if !candidate
                .normalized_key
                .split_once(':')
                .is_some_and(|(ns, value)| !ns.trim().is_empty() && value == raw)
                || !matches!(
                    candidate.resolution,
                    Resolution::Resolved(_) | Resolution::Unresolved | Resolution::Ambiguous(_)
                )
            {
                return Err(Violation::RuleMismatch);
            }
        }
        RelationRule::FileLink if raw.starts_with('#') => return Err(Violation::RuleMismatch),
        RelationRule::FileLink => (),
    }
    match &mut candidate.resolution {
        Resolution::Resolved(target) => {
            check_target(doc, target, &candidate.rule)?;
            if candidate.rule == RelationRule::FileLink
                && candidate.normalized_key.split('#').next() != Some(&target.canonical_path)
            {
                return Err(Violation::InvalidTarget);
            }
        }
        Resolution::Ambiguous(targets) => {
            // Normalize first so malformed permutations report the same error.
            targets.sort();
            targets.dedup();
            for target in targets.iter() {
                check_target(doc, target, &candidate.rule)?;
            }
            if targets.len() < 2
                || targets
                    .windows(2)
                    .any(|pair| pair[0].source_id == pair[1].source_id)
            {
                return Err(Violation::InvalidAmbiguity);
            }
        }
        Resolution::External
        | Resolution::Unresolved
        | Resolution::Noncanonical
        | Resolution::RejectedRootEscape
        | Resolution::InvalidPath => (),
    }
    Ok(())
}

impl Relation {
    /// Every document has a definition and may have one explicit declaration.
    pub fn definition(doc: &DocumentIdentity) -> Result<Self, Diagnostic> {
        check_document(doc).map_err(|violation| Diagnostic {
            violation,
            source_id: doc.source.source_id.clone(),
            range: None,
        })?;
        Ok(Self {
            source: doc.source.source_id.clone(),
            document: doc.document_id.clone(),
            fact: Fact::Definition,
        })
    }

    pub fn declaration(doc: &DocumentIdentity) -> Result<Option<Self>, Diagnostic> {
        let definition = Self::definition(doc)?;
        Ok(doc.explicit_governed_identifier.clone().map(|id| Self {
            fact: Fact::Declaration(id),
            ..definition
        }))
    }

    /// Check local consistency only. Target membership belongs to graph integrity.
    pub fn reference(
        doc: &DocumentIdentity,
        mut candidate: RelationCandidate,
    ) -> Result<Self, Diagnostic> {
        check_document(doc)
            .and_then(|()| check_reference(doc, &mut candidate))
            .map_err(|violation| Diagnostic {
                violation,
                source_id: doc.source.source_id.clone(),
                range: Some(candidate.source_range.clone()),
            })?;
        Ok(Self {
            source: candidate.source_id.clone(),
            document: candidate.document_id.clone(),
            fact: Fact::Reference(Box::new(candidate)),
        })
    }

    pub fn source_id(&self) -> &SourceId {
        &self.source
    }
    pub fn candidate(&self) -> Option<&RelationCandidate> {
        match &self.fact {
            Fact::Reference(candidate) => Some(candidate),
            _ => None,
        }
    }

    /// A missing endpoint is not a negative claim or a synthetic node.
    pub fn edge(&self) -> Option<(Node, EdgeKind, Node)> {
        let document = Node::Document(self.document.clone());
        match &self.fact {
            Fact::Definition => Some((
                Node::Source(self.source.clone()),
                EdgeKind::Defines,
                document,
            )),
            Fact::Declaration(key) => {
                Some((document, EdgeKind::Declares, Node::Identifier(key.clone())))
            }
            Fact::Reference(candidate) => {
                let Resolution::Resolved(target) = &candidate.resolution else {
                    return None;
                };
                let endpoint = target
                    .document_id
                    .clone()
                    .map(Node::Document)
                    .unwrap_or_else(|| Node::Source(target.source_id.clone()));
                Some((document, EdgeKind::References, endpoint))
            }
        }
    }
}
