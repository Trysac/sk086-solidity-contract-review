# Rules

All rules are heuristics over comment-free source text. They can miss problems and can flag safe
code; review each finding in context. Passing the tool is not a security guarantee.

## SK086-R01

**What:** a low-level `.call` is followed, in the same function, by a state write.
**Why:** the callee can re-enter the function before the state is updated.
**Fix:** apply checks-effects-interactions: update balances first, call last, or add a reentrancy guard.
**Caveat:** only the first `.call` per function is considered; writes to local variables that are not
declared in the statement can be mistaken for state writes.

## SK086-R02

**What:** a `public` or `external` function that is not `view` or `pure` writes state and has no
modifier and no `msg.sender` check.
**Why:** anyone can call it, for example to take over ownership.
**Fix:** add an access modifier such as `onlyOwner` or a role check.
**Caveat:** any modifier counts as access control, including non-security ones; writes keyed by
`msg.sender` are not flagged; calls to helpers named `_check*`, `_only*`, `_auth*` or `_require*`
count as a guard.

## SK086-R03

**What:** `tx.origin` is compared or used in `require`, `if` or `assert`.
**Why:** a malicious contract called by the owner passes the check.
**Fix:** authorize with `msg.sender`.
**Caveat:** `tx.origin == msg.sender` as an externally-owned-account check is flagged too.

## SK086-R04

**What:** an `unchecked` block with arithmetic and no comment on its line, the line before or the
line after.
**Why:** overflow checks are off, so the reasoning must be written down.
**Fix:** add a comment that states why the operation cannot overflow.
**Caveat:** any comment counts; the tool does not judge its content.

## SK086-R05

**What:** `.delegatecall` whose target is not a constant, an immutable, `address(this)` or a literal.
**Why:** the callee runs with your storage and can overwrite it.
**Fix:** use a fixed implementation address or restrict who can choose it.
**Caveat:** assembly `delegatecall(...)` is not analysed.

## SK086-R06

**What:** the result of `.call`, `.send`, `.delegatecall` or `.staticcall` is ignored, or its success
variable is never used in a later `require`, `assert`, `if` or `return`.
**Why:** a failed call goes unnoticed and state may diverge.
**Fix:** capture the boolean and revert on failure.
**Caveat:** a result passed on in another way is not recognised.

## SK086-R07

**What:** `selfdestruct` inside a `public` or `external` function without modifier or sender check.
**Why:** anyone could destroy the contract.
**Fix:** restrict it with an access modifier, or remove it.
**Caveat:** `selfdestruct` in internal helpers is not reported.
