---
name: delivering-tickets
description: Deliver or resume one ticket end to end, spec through push, in any project (Jira, GitHub issue, or a markdown ticket). Use when the user names a ticket key, URL or file to work on ("làm ticket PROJ-260", "làm tiếp #45", "deliver docs/tickets/login.md"). A code review with no ticket to deliver is out of scope.
argument-hint: <ticket-url-or-key-or-file> [spec|plan|code|test-real|verify|review|ship|done] [--lite|--full] [--onboard] | --update
version: 0.2.3
---

# delivering-tickets

One command drives a ticket through a closed loop. Each run reads the state, executes the next phase, and stops only at a gate, a blocker, a *needs user* item, or done. Terms: `GLOSSARY.md`.

`<skill>` is this directory. `<KEY>` is the ticket key (`PROJ-260`, `GH-45`, or the markdown file's slug). `<key>` is lowercase. Run commands from the project root.

`<dt>` is a command prefix: `"<skill>/bin/dt"` (`dt.exe` on Windows, called with `&` in PowerShell) for `start-run`; from then on the prefix its `DT` line prints, as `reference/rules.md` → *Commands* says. No such file → the install is incomplete: ask the user to run the skill's install script (`README.md`), then start again.

## Update

`--update` instead of a ticket → run `"<skill>/bin/dt" update`, with `--project` when `<skill>` is inside the project. Show the user its output and stop: the new instructions load in a new session. It refuses → report the reason; the user decides what happens to their changes.

## Start of every run

1. No `delivery.config.json` in the project root, or `--onboard` → `reference/onboarding.md` first, then come back here.
2. `<dt> start-run --key <KEY>`, alone. It checks the config, the companion skills, the state, the branch and the snapshot fingerprints, and prints the `DT` prefix, the phase, `next`, the agent detected and the `READ <file>` lines. Its output stands in for reading `state.json`. `NO STATE` → phase 1.
3. Read each file listed by `READ` once. Follow the agent adapter for questions and delegation, the shared rules for every phase, and the resume instructions before continuing the phase.
4. *Source check* (below), then start from `next`. A `[phase]` argument overrides `phase`, never an unanswered gate.

## Loop

```
1 spec (bug: 1-bug) → 2 plan → ⛔G1 → 3 code (slice S1 → S2 → …) → [test-real] → 4 verify → 5 review ─┬→ ⛔G2 → 6 ship → 7 done
                             ↑                                                       │
                             └──────────── code changed by review fixes ─────────────┘
spec through review or respec ──(user chooses wait)──→ blocked (reference/blocker.md)
source changed ──→ enter or continue respec ──⛔GΔ──→ reopened slices / phases
```

`test-real` exists only when the `real-api` capability is on (`capabilities/real-api/PHASE.md`).

| Phase | Output |
| --- | --- |
| spec | `<KEY>-spec.md` |
| respec | AC delta, impact map, ⛔GΔ |
| plan | `<KEY>-plan.md` (lite: spec section 6), slices, ⛔G1 |
| code | every slice green |
| test-real | real-API tests green or blocker |
| verify | final check, `evidence/<KEY>/` |
| review | findings fixed or reported, ⛔G2 |
| ship | the ticket commit |
| done | retro note, pushed, final report |

`start-run` and `transition-state` print the phase's file as a `READ` line (`phases/<n>-<phase>.md`; a bug's spec phase: `phases/1-bug.md`). The phase file names the companion skills it uses; one is missing → `reference/companion-skills.md`.

## Mode

**lite** when all hold: ≤ 3 ACs; no new screen, route, user flow or endpoint; no data migration; no permanent write on a shared environment. Otherwise **full**. `--lite` / `--full` overrides. Phase 1 proposes the mode; G1 confirms it. Lite uses one slice, a spec with the plan in section 6 and a report. Gates and review still apply.

## Capabilities

Optional modules listed in `reference/capabilities.md`, switched on in `delivery.config.json` → `capabilities` at onboarding. A phase step that names a capability runs only when it is on; the file of one that is off stays unread.

## State

`.delivery/<key>/state.json`, committed with the ticket (schema: `reference/state.md`; read it in phase 1 and whenever you write a field for the first time).

After phase 1 creates the state, every phase change goes through `<dt> transition-state --key <KEY> --to <phase> --next "<one action>" --reason "<criterion met / gate>"`. It rejects skipped phases, missing gates, open slices and a ship without a commit; never edit `phase` by hand. Other fields: `<dt> set-state`.

**Clear points** (the phase files say where): make sure state and docs hold every decision, then print the clear-point line in the user's language, e.g. `Đã lưu state (<phase>/<slice>). Có thể clear context rồi chạy lại delivering-tickets <KEY> để tiếp tục.` Keep working unless the user interrupts.

## Source check

At the start of every run and right before the commit, compare the remote version of each `state.sources` entry with the stored one, reading version metadata only (calls per source type, and which changes count: `reference/source-check.md`).

- Changed → `<dt> set-state --set respecFrom=<current phase>`, then `<dt> transition-state --to respec --next "fetch and diff changed sources" --reason "source version changed"`. Already in respec → keep `respecFrom`; respec takes the newer version in.
- Same → continue silently.

## Gates

A **gate** is the user's decision (G1, GΔ, G2); a **check** is a command that goes green or red. Each gate's content is defined in the phase that runs it (G1: phase 2, GΔ: respec, G2: phase 5). A gate has two parts:

1. **Summary message**: everything the phase lists for the gate, as compact tables, with a recommendation on each open point.
2. **Decisions**: only the points that need an answer, asked the way the agent adapter says (a question tool when the agent has one, otherwise numbered questions Q1, Q2 … each with a recommended answer). Group related points; recommended option first.

A gate is answered when every open point has an answer; store it before moving on (spec section 5 rows: `<dt> spec-decision`).

**Needs user** is a decision only the user can make outside a gate: a write to a shared environment not on the approved list, a blocker, a guard block you cannot fix in scope, a shared file outside the plan, a red test outside the ticket, the gaps of a bug before diagnosis. A sub-agent returns it in its *Needs user* line and stops; the main session asks at once. These are the only stops outside a gate.

## Sub-agents

The main session orchestrates. Work that reads many files or runs many turns goes to a sub-agent when the agent adapter says the agent has them; otherwise it runs in the main session with a clear point after it.

| Where | Sub-agent | Lite |
| --- | --- | --- |
| Phase 1: reading raw sources; code map | one each | same |
| Phase 1-bug: code map; diagnosis | one each | same |
| Phase 3, each slice | one per slice | main session |
| test-real + verify | one for both | main session |
| Phase 5: `code-review` axes | the two `code-review` spawns | same |
| Phase 5: fix loop, and work the user adds at G2 | one for every round, continued | same |

Gates, respec, docs, ship and done stay in the main session; done's retro note draws on what went wrong in this session.

- A sub-agent ends at "write state, return" (`reference/sub-agent.md`); whatever a phase file says after that point, the main session does.
- **Continue, never respawn**: answers and the next round go to the same sub-agent when the agent can message it.
- **Prompt = addresses**: the `DT` line, key, slice or phase, mode, and the paths to read (`reference/sub-agent.md` first, then `reference/rules.md`, the phase file, the overlay, `DOCS` and gotchas lines `start-run` prints for the phase, `state.json`, the slice's plan and spec rows).
