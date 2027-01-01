# Codex Execution Contract v2 — WP-MVP-0006

Execution: EXEC-0011
Generated: 2027-01-01T09:55:27Z
Branch: `wp/mvp-0006`
Worktree: `/workspace/.monad-worktrees/wp-mvp-0006`
Baseline: `cb9f2917fac34fe484af75bd1dbec15574f8c92a`
Governing hash: `f06f1897c6a7ba73a1f6b7cb9fb6ddcb58f3cfd7d46ece414578b2e08328b50f`
Contract hash: `3058629004271d4311164e5b3e294a2a2d3e07a69a1c68d1d2e1ebf763a6bf9c`

## Authority

This contract authorizes bounded implementation only. It does not authorize changes to product/architecture/specification policy unless the work packet explicitly lists the exact governed path with `allowed-governed-path`.

## Concurrency / Freshness

Before finalizing work, verify this contract with `./scripts/eos contract verify EXEC-0011`. If governing inputs drift, stop: the execution contract is invalid.

## Execution Scope

- allowed-path: `*`
- allowed-path: `**/*`

## Work Packet

# WP-MVP-0006 — Local reference resolution

**Status:** IN_PROGRESS

**Epic:** EPIC-003  
**Feature:** F-003-04  
**Program Increment:** PI-MVP-001  
**Work Cycle:** WC-MVP-0002  
**Product Goal:** PG-001

## Objective

Resolve local governed identifiers and canonical file references deterministically into provenance-rich typed relation candidates while preserving missing, ambiguous, external, and noncanonical targets explicitly.

## Governing authority

- FR-002, FR-003, FR-004; QR-001, QR-003
- ADR-0003, ADR-0004
- DATA-SOURCE-0001
- TECH-INGEST-0001/0002/0003
- ADR-0005 (Accepted)

## Dependencies

WP-MVP-0004 and WP-MVP-0005 provide parsed reference candidates; WP-MVP-0003 provides stable identity. Full source index must be available before deterministic resolution. WP-MVP-0003 through WP-MVP-0005 are CLOSED in the reconciled baseline, and ADR-0005 is Accepted. Resolving the historical prerequisite block does not make this packet Ready, authorize it, or start execution. Adoption/Ready, authorization, and execution start remain separate governed EOS gates. Planning tasks #496–#501 do not authorize implementation.

## Acceptance criteria

- [ ] US-018 local governed-ID and canonical file references resolve against the complete source index.
- [ ] US-019 unresolved, ambiguous, external, and noncanonical references remain explicit; no traversal-order winner is invented.
- [ ] US-020 resolved references emit typed relation candidates carrying rule and source provenance.
- [ ] `..`/root-escape references are rejected/diagnosed.
- [ ] external URLs are never fetched during resolution.
- [ ] ordering is deterministic under randomized parse/input ordering.

## Out of scope

semantic graph materialization, network resolution, semantic inference from prose, package-manager/module resolution, native tool execution.

## Validation

Golden/property reference corpus covering valid/missing/duplicate IDs, relative paths, anchors, excluded targets, traversal attempts, external URLs, duplicate filenames, case ambiguity, and randomized input ordering.


## Governing Input Fingerprints

- `engineering/increments/PI-MVP-001-SEMANTIC-FOUNDATION.md` — `bece83dc3997145b356fec00b224ea72ba8791cba0b03ab2563716fc252a34df`
- `engineering/work-cycles/WC-MVP-0002.md` — `d6d06775832ece5a13c21668dc89da43c3682c19106e371866a2cf8eb10bb06e`
- `engineering/work-packets/WP-MVP-0003.md` — `853872eb65818c12c2a3eb7fb2e27728f5dc5f80e8bd56fca8db5ae37d341292`
- `engineering/work-packets/WP-MVP-0004.md` — `b3dfc3ffb9ad509ccde044e159a7464cdd758ecc65f67ec0755dee473dfee952`
- `engineering/work-packets/WP-MVP-0005.md` — `bb22fd7de623589baa6c5a3ddd6aadb336214cb4ba45d999d0b1b38da1476ac6`
- `engineering/work-packets/WP-MVP-0006.md` — `9b9ede983fc0f5e3aa1811611316485d33f3eb257a6db5a997e50665899ac034`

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

Write JSON matching the contract to `.eos-result-EXEC-0011.json` in the worktree, then ingest it from the main repository:

`./scripts/eos execution ingest EXEC-0011 <path-to-result.json>`

The result is a claim. EOS independently compares it with the real Git diff and contract fingerprint.

