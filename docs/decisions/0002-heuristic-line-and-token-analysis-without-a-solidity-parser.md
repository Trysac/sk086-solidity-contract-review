# Heuristic line and token analysis without a Solidity parser

Status: accepted (generated, pending human review)

## Context

The review CLI must be deterministic, offline, dependency-free and work on incomplete or non-compiling contracts. A full Solidity parser would need a dependency or a large hand-written grammar, and parser failures would hide findings.

## Decision

Strip comments and strings into an ASCII copy with the same offsets, match brackets once in a single pass, split function bodies into statement fragments and apply small token heuristics per rule. Findings are sorted by file, line and rule. Fixtures are kept as .sol.txt data files and renamed in a temporary directory by the tests.

## Consequences

The tool is fast, linear in practice, has bounded inputs and never fails on odd syntax. Precision is limited: some safe code is flagged and some unsafe code is missed, so every rule documents its caveat in docs/rules.md and the reports remind users that the tool does not replace an audit.
