# ChatGPT Review Contract — WP-MVP-0007

Review the target against all applicable accepted higher-authority artifacts.

## Target

# WP-MVP-0007 — Semantic graph ontology

**Status:** IN_REVIEW
**Epic:** EPIC-004
**Feature:** F-004-01
**Program Increment:** PI-MVP-001
**Work Cycle:** WC-MVP-0003
**Product Goal:** PG-001

## Objective and authority

Define the in-memory vocabulary and local validity rules for MVP-C03 under FR-003 and QR-001. Follow product/backlog/MVP-BACKLOG.md, product/MVP-RELEASE-1.md, product/product-requirements.md and architecture/overview.md. ADR-0001 and ADR-0005 place this pure model in monad-core. ADR-0003, ADR-0004, DATA-SOURCE-0001 and TECH-INGEST-0003 govern identities, ingestion, resolution and source evidence. No additional ADR or external schema is required for this local vocabulary. It does not publish stable identifiers or a wire format.

## Dependencies and scope

Use the accepted outputs of WP-MVP-0003 through WP-MVP-0006. Require the semantic graph cycle and a distinct execution contract before implementation. Limit changes to crates/monad-core/src/ontology.rs, its module export in crates/monad-core/src/lib.rs, crates/monad-core/tests/ontology.rs and synchronized machine companions.

## Acceptance criteria

- [ ] US-021 distinguish source, parsed document and namespaced identifier nodes using existing stable identity types.
- [ ] US-022 distinguish source-to-document definition, document-to-identifier declaration and document references. Preserve the original rule and resolution, including targets without a parsed document.
- [ ] US-023 enforce local endpoint roles, identity consistency, nonempty keys, valid source ranges, same-document anchors and genuine ambiguity. Never turn uncertain outcomes into resolved edges.
- [ ] Verify invalid and boundary inputs with typed, source-located failures. Preserve raw reference, range, source and rule for inspection.
- [ ] Equivalent inputs yield equal ordered facts under permutations. Exercise real parser and resolver output and verify no new high-risk behavior.
- [ ] Document invariants and synchronize deterministic machine projections.

## Exclusions and compatibility

No graph assembly, global duplicate policy, graph-wide integrity traversal, new provenance subsystem, KIR serialization, persistence, CLI, inference, network, native execution or dependencies. WP-MVP-0008 and WP-MVP-0009 remain separate. Reuse existing identity values without changing their encoding.

## Validation

Run cargo test --locked -p monad-core --test ontology, cargo test --workspace --locked, cargo fmt --all -- --check and cargo clippy --locked -p monad-core --all-targets -- -D warnings -A clippy::large_enum_variant. Check python3 tools/eos/trace_integrity.py, python3 scripts/sync-machine-docs.py --check and scripts/eos verify --strict after integration. Record completion evidence in the execution result and packet review.


## Required Review Dimensions

- scope conformance;
- requirements and specification conformance;
- architecture conformance;
- acceptance criteria;
- deterministic validation evidence;
- security/reliability risk;
- traceability completeness;
- unresolved findings;
- recommendation: ACCEPTED / ACCEPTED_WITH_FOLLOW_UP / REJECTED / BLOCKED.

Do not impersonate final human authorization where the governance model reserves
that decision to the human.
