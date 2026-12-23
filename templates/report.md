<!-- Write the content in the config's `language`; keep these headings, section numbers and table columns as they are (scripts read them). -->
# <KEY>: Report — results, evidence, review

|  |  |
| --- | --- |
| Ticket | [<KEY>](<url>) — <title> |
| Code | `<integration branch>` — commits: `git log --oneline --grep "<KEY>"` |
| Date | <yyyy-mm-dd> |
| Mode | full (slices S1…Sn) / lite |
| Results | unit <n>/<n> · e2e <n>/<n> · real API <n>/<n> |

## 1. Summary

<3–5 sentences: which ACs pass, which are blocked and why.>

## 2. Results per AC

| AC | Short text | Tests | Data | Result | Evidence |
| --- | --- | --- | --- | --- | --- |
| AC01 | | `<file>`, TC-XX-001 | | ✅ / ❌ (reason) / ⏸ blocked | `evidence/<KEY>/<AC>/…` |

Evidence index: `evidence/<KEY>/INDEX.md`. Look first: <folders or files>.

### Verification

Link the gate summary and `verification.json`. List optional skips with reasons and any accepted exceptions. Include the assertion file and line in each AC’s test notes.

## 3. External requests

<Each per `templates/external-request.md`, with status: waiting / resolved (date).>

## 4. Code review

How it ran (`check-report` reads these rows; one line each):

| | |
| --- | --- |
| Base | <fixed point sha> |
| Diffs | <review-standards.diff / review-spec.diff: files, lines> |
| Mode | <parallel / sequential / main; isolation limits> |
| Standards sources | <docs.standards, docs.testing files> |
| Spec inputs | <spec, plan, API contract, userRequested> |
| Mechanical checks | <check-test-design, check-ac-trace, check-scope, capability checks: result> |
| Rounds | <0–2: what each round fixed; round check result> |

### 4.1 Standards

| # | Severity | File:line | Finding | Standard | Verdict |
| --- | --- | --- | --- | --- | --- |

### 4.2 Spec

| # | Kind (missing / out of scope / possibly wrong) | File:line | Finding | AC line | Verdict |
| --- | --- | --- | --- | --- | --- |

### 4.3 AC ↔ test

| AC | Tests that assert the outcome | Enough? | Notes |
| --- | --- | --- | --- |

### 4.4 Scope

`check-scope` result: shared files changed (why, consumers tested), unplanned files removed.

### 4.5 Requested changes

| Date | Request | Files | Tests |
| --- | --- | --- | --- |

### 4.6 Review gaps

<"None." when the review left none.>

| # | Gap | Touches (AC / behavior / safety / none) | Recommendation | Decision (user, date / not asked: reason) |
| --- | --- | --- | --- | --- |

## 5. Risks and open items

| # | Item | Severity | Owner |
| --- | --- | --- | --- |

## 6. Data left on shared environments

| Record | Date | Action | Final state |
| --- | --- | --- | --- |

## 7. Re-run

```bash
<the exact commands to re-run the ticket's tests and evidence>
```
