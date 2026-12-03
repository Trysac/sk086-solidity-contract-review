# Review checklist

1. State changes happen before external calls (checks, effects, interactions).
2. Every low-level call result is captured and checked.
3. Authorization uses `msg.sender`, never `tx.origin`.
4. Every external function that changes state has an access modifier or a sender check.
5. Every `unchecked` block has a comment that proves the arithmetic cannot overflow.
6. `delegatecall` targets are fixed, not caller-supplied.
7. `selfdestruct` is absent or restricted.
8. Privileged roles are listed, minimal and documented.

Known differences between the lite awk scanner and the CLI: the scanner is line based,
covers only R01, R03 and R06, only looks at low-level `.call`, does not honour reentrancy
guard modifiers, and tracks local variables only by simple declarations.

This list is a preparation aid, not an audit.
