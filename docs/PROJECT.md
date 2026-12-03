# Project record

## Objective

Defensive static review of your own Solidity contracts: reentrancy, access control, unchecked arithmetic and unsafe calls. Reads .sol files only; never deploys or touches a chain

## Scope

- In scope: the public API documented in [README.md](../README.md), documented and tested.
- Out of scope: anything that needs dependencies or I/O without an accepted ADR.

## Timeline

| Date | Event |
|---|---|
| 2026 | Repository created from the factory utility template. |

## Effort metrics

Measured values only; a value that has not been measured stays "pending measurement".

| Metric | Value |
|---|---|
| Tokens (input / output) | 1166641 / 120354 |
| Hours (human) | pending measurement |
| Cost (USD) | 1.3672 |

## Factory run sk086 (measured from API usage)

| Date (UTC) | Phase | Model | Batch | Input | Output | Cache write | Cache read | Cost (USD) |
|---|---|---|---|---|---|---|---|---|
| 2026-12-03 | generation | claude-sonnet-5-5 | yes | 4578 | 86255 | 0 | 5845 | 0.4361 |
| 2026-12-03 | fix-1 | claude-sonnet-5-5 | no | 10 | 770 | 9550 | 85418 | 0.0744 |
| 2026-12-03 | fix-2 | claude-sonnet-5-5 | no | 12 | 2036 | 10820 | 103325 | 0.1007 |
| 2026-12-03 | audit | claude-sonnet-5-5 | no | 14 | 9378 | 40759 | 186744 | 0.2144 |
| 2026-12-03 | fix-3 | claude-sonnet-5-5 | no | 40 | 12928 | 39586 | 744164 | 0.5334 |
| 2026-12-03 | docs | claude-haiku-5-5 | no | 36491 | 8987 | 0 | 0 | 0.0081 |

Total: $1.3672. Prices: Anthropic list prices. Providers serve the current version of each model id, so the date tells which version answered; versions, launch stages and price sources per line are in the factory's model register (docs/MODELS.md).
