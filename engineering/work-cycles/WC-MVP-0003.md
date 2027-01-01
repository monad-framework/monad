# WC-MVP-0003 — Semantic graph

**Status:** AUTHORIZED

## Sprint goal

Under PI-MVP-001, represent the repository knowledge required by MVP-C03 as a deterministic graph with explicit provenance and uncertainty. Entry requires the closed parsing and resolution cycle and verified local relation candidates.

## Planned packets

- WP-MVP-0007 defines the ontology and local invariants.
- WP-MVP-0008 constructs the graph and handles duplicates and conflicts.
- WP-MVP-0009 checks graph integrity and provenance.

Each packet requires its own Ready, authorization, START and execution contract. Only the first is in the current implementation scope.

## Authority and exit

Follow FR-003, ADR-0001, ADR-0003 through ADR-0005, DATA-SOURCE-0001 and TECH-INGEST-0003. Keep the model local to monad-core. No remote lookups, inferred claims, new persistence layer or public interchange schema. Exit requires accepted child evidence, equivalent outputs under input permutations, explicit unresolved references, traceable source and rule identities, cycle review and retrospective.
