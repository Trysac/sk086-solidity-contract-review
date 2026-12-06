---
name: solidity-contract-review
description: "Defensive static review of your own Solidity contracts: reentrancy, access control, unchecked arithmetic and unsafe calls. Reads .sol files only; never deploys or touches a chain. Use when reviewing your own Solidity contracts before a deployment or audit."
metadata:
  version: "1.0.0"
---

# Solidity contract review (lite)

## When to use

- You ask to review your Solidity contract or to look for reentrancy.
- A `.sol` file uses `call{value:`, `delegatecall` or `tx.origin`.
- External functions lack an access modifier, or arithmetic sits in `unchecked`.

Only for contracts you wrote. Never deploy, sign, query a node or analyse someone else's contract.

## When NOT to use

- Contracts you do not own: the review is defensive and scoped to your own code.
- A replacement for a professional audit or formal verification: the static scan is a pre-audit check.
- Deploying or testing on a chain: the skill reads .sol files only and never touches a network.
- Smart contract languages other than Solidity: the rules do not cover them.
- Off-chain payment webhooks: use webhook-payment-idempotency-review.

## Agent flow

1. Confirm the contracts belong to the user.
2. Run `sh scripts/scan.sh <path>` on the `.sol` files (rules R01, R03 and R06).
3. Read each finding in context.
4. Check the checks-effects-interactions order (see `references/checklist.md`).
5. Review roles and privileged functions.
6. Propose minimal fixes with a short example.
7. Deliver the report and remind the user that it does not replace an audit.

## Scripts

`scripts/scan.sh` needs only `sh`, `find`, `sort` and `awk`; no build step. It prints
`file:line: RULE message` and exits 0 (no findings), 1 (findings) or 2 (usage error).
