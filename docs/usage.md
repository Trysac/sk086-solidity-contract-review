# Usage

```sh
sol-review scan <path> [--format json|md]
```

## Arguments

- `<path>`: a `.sol` file or a directory. Directories are walked recursively in sorted order;
  hidden directories and symbolic links are skipped. Other file types are ignored.
- `--format json|md` (also `--format=json`): output format. The default is `md`.

## Output

Json: `{"count":N,"findings":[{"file","line","rule","severity","message"}]}` followed by a newline.

Markdown: a title, `Findings: N` and one bullet per finding, or `No findings.`

Findings are sorted by file, line and rule. The tool reads only local files, makes no network
calls and reads no environment variables.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | no findings |
| 1 | at least one finding |
| 2 | usage error (message on stderr), path not found, unreadable file or limit exceeded |

## Limits

One file may be at most 1048576 bytes, one scan reads at most 10000 files and walks at most 32
levels of directories. Over a limit the tool exits with `2` and an error code on stderr.

## Library

`solidity_contract_review::rules::analyze(source, file)` reviews a text, `scan::scan_path`
reviews a path and `report::render` formats the findings. Errors use `solidity_contract_review::Error`
with a stable `code()`.
