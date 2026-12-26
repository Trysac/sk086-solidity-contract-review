# trysac-solidity-contract-review

Defensive static review of your own Solidity contracts: reentrancy, access control, unchecked
arithmetic and unsafe calls. Reads `.sol` files only; never deploys or touches a chain.

`sol-review` is a deterministic Rust command line tool. It makes no network calls, reads no
environment variables and never runs the code it analyses. The rules are heuristics: they help
you prepare for a professional audit and never replace one. Use it on your own contracts only.

The crate also ships an agent skill (`skill/solidity-contract-review/`) whose shell and awk
scripts work without building the tool.

## Install

```sh
cargo install --path .
```

This installs the `sol-review` binary. The library is available as `solidity_contract_review`.

## Use it in an agent

The skill is the folder `skill/solidity-contract-review/`. Copy it to where your agent looks for skills; for Claude Code:

```sh
git clone --depth 1 https://github.com/Trysac/sk086-solidity-contract-review.git
mkdir -p ~/.claude/skills
cp -r sk086-solidity-contract-review/skill/solidity-contract-review ~/.claude/skills/
```

Start a new session and ask for the task ("Review this contract for reentrancy.") or call it by name: `/solidity-contract-review`.

## Usage

```sh
sol-review scan <path> [--format json|md]
```

`<path>` is a `.sol` file or a directory searched recursively (hidden directories and symbolic
links are skipped). The default format is `md`. One run on a vault that calls out before it
updates the balance:

```sh
sol-review scan contracts --format json
```

```text
{"count":1,"findings":[{"file":"contracts/Vault.sol","line":10,"rule":"SK086-R01","severity":"error","message":"external call happens before a state update (reentrancy risk) (function withdraw)"}]}
```

Rules `SK086-R01` to `SK086-R07` are described in `docs/rules.md`; flags are in `docs/usage.md`.
Findings are sorted by file, line and rule, so two runs on the same input are byte-identical.

## Exit codes

| Code | Meaning |
|---|---|
| `0` | No findings (a directory without `.sol` files also gives `0`) |
| `1` | At least one finding |
| `2` | Usage error, missing path, unreadable file or a size limit exceeded |

Limits: 1 MiB per file, 10000 files per scan, directory depth 32.
