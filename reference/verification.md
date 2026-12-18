# Verification by change

Use at onboarding, when planning tests, and at verify. Match the changed paths and behavior to the checks below. Confirm actual project commands during onboarding. Put additional required steps in `gate.verification` and record any manual evidence in the report.

| Change | Evidence to consider |
| --- | --- |
| Logic | Focused unit or integration tests |
| Component or user flow | Component assertions, E2E, visual evidence |
| Endpoint, DTO, public type | Contract checks, typecheck, consumer tests |
| Schema or migration | Isolated migration validation |
| Auth or permissions | Positive and denied access regression tests |
| Dependency | Build and compatibility checks |
| Skill, hook, config or docs | Config validation, consistency and link checks |

## Path rules

Each matching Rust regex on a repository-relative path requires the named gate step at final, verify, review rounds and retro. Rules include deleted paths. Use `tests`, `e2e`, `lint`, `typecheck`, `cap:<name>` or `script:<name>`. A rule checks for an existing step. Configure its safe command separately using the project's commands, enabled capability or required project script. Required project scripts run at their configured phase even outside matching paths. Keep destructive scripts reference-only.

```json
{
  "gate": {
    "verification": [
      {"pattern": "\\.tsx?$", "check": "typecheck"},
      {"pattern": "^src/auth/", "check": "tests"},
      {"pattern": "^db/migrations/", "check": "script:migration-check"}
    ]
  }
}
```

## Read the result

1. Preview `<dt> verification-plan --key <KEY>` with the same `--specs` as verification. This runs no project checks. Resolve missing required commands with the project owner.
2. Run the phase 4 verify gate without `--files`. A full verify always runs AC trace, including real API coverage where configured. A run with `--files` writes to `logs/gate/verify-partial/` and leaves the full record intact. An empty selection from the bundled related-test runner is `NOT_RUN`. Inspect the actual summary and assertions. `PASS` means the step succeeded. `FAIL` means a check failed. `NOT_RUN` means a check did not execute. `N/A` means no applicable test was selected. Record skip reasons, including optional warnings. A required missing or failed check prevents approval. For an accepted pre-existing failure use the approved exclusion and rerun. If no safe check exists, raise the gap with the user.
3. `verification.json` beside state records check name, status, requirement, exit code when available, elapsed milliseconds, reason and summary path. Keep credentials and raw commands out of the record. Link the summary in the report. A passing command alone cannot establish AC coverage.
4. `<dt> check-verification --key <KEY>` checks the full summary hash and record against the current config and changed inputs outside ticket docs, state and evidence. After a fix or a stale result rerun full verification, refresh affected evidence and repeat review before G2. For older tickets with slices and no record, run full verification first. A docs-only bug without slices can still use short G2.
