# Codex Execution Contract v2 — WP-MVP-0007

Execution: EXEC-0012
Generated: 2027-01-01T10:17:33Z
Branch: `wp/mvp-0007`
Worktree: `/workspace/.monad-worktrees/wp-mvp-0007`
Baseline: `1026eae76d5048486e4f99327ee09c5f309da51b`
Governing hash: `6340736216261ad328a83b6143b546c976987c2eef50a75533c2bf3792045964`
Contract hash: `3c966f216f2c50e12790d149213adcc67fd19a48d61fa002341db9bce20ecbd0`

## Authority

This contract authorizes bounded implementation only. It does not authorize changes to product/architecture/specification policy unless the work packet explicitly lists the exact governed path with `allowed-governed-path`.

## Concurrency / Freshness

Before finalizing work, verify this contract with `./scripts/eos contract verify EXEC-0012`. If governing inputs drift, stop: the execution contract is invalid.

## Execution Scope

- allowed-path: `*`
- allowed-path: `**/*`

## Work Packet

# WP-MVP-0007 — Semantic graph ontology

**Status:** IN_PROGRESS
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


## Governing Input Fingerprints

- `engineering/increments/PI-MVP-001-SEMANTIC-FOUNDATION.md` — `bece83dc3997145b356fec00b224ea72ba8791cba0b03ab2563716fc252a34df`
- `engineering/work-cycles/WC-MVP-0003.md` — `a93d733f3e6f51dff8a05c0ce4c58ce961b0a78416a628d83ad542faf44738df`
- `engineering/work-packets/WP-MVP-0003.md` — `853872eb65818c12c2a3eb7fb2e27728f5dc5f80e8bd56fca8db5ae37d341292`
- `engineering/work-packets/WP-MVP-0006.md` — `51563fea5ebfd7fcd10e730af56add36bd1febd2e644a0a0c8f5de67e10f393a`
- `engineering/work-packets/WP-MVP-0007.md` — `679107faf1e5e989623d2d3cde50bdfe4d70ba8dbf58224b36ce81e61395dcf4`

## Required Operating Procedure

1. Work only inside the assigned worktree and branch.
2. Do not edit `.eos/` or Git internals.
3. Do not expand product/architecture/specification scope to make implementation easier.
4. Preserve stable IDs and traceability references.
5. Run repository-prescribed validation and WP-specific validation.
6. Compare actual Git changes against execution scope.
7. Produce the structured JSON completion result described below.
8. Stop and report BLOCKED if a governing decision must change.

## Required Completion Result

Write JSON matching the contract to `.eos-result-EXEC-0012.json` in the worktree, then ingest it from the main repository:

`./scripts/eos execution ingest EXEC-0012 <path-to-result.json>`

The result is a claim. EOS independently compares it with the real Git diff and contract fingerprint.

