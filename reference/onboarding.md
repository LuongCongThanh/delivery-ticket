# Onboarding (first run in a project, or `--onboard`)

Goal: fit the flow to the project by reusing what it already has, creating only what is missing, and only after the user approves. Main session.

## Steps

1. **Companions and install.** `<dt> install --check`: the skill is visible to every agent on the machine (`SKILL OK`), and so is the `mattpocock/skills` collection (`COMPANIONS OK`). Anything missing → `<dt> install` prints the links it would make and the commands it would run; after the user approves, `<dt> install --apply`. An `AMBIGUOUS` line (two managers own copies) → ask the user which one to keep. A `DUPLICATE` line (a plugin copy of the same collection) is reported to the user, who removes the plugin; the command never removes it.
2. **Scan.** `<dt> onboard --scan > .delivery/onboarding-scan.json` walks `reference/onboarding-checklist.md` and prints a summary: each item found (path), each capability's signals, the project's scripts, the agents on the machine, existing hooks. Read the summary, then open only the files it marks as needing judgement (instruction files, standards, test docs, hook scripts).
3. **Classify** every checklist item as *exists, use* / *exists, needs adapting* / *missing, will create*, with the reason. For:
   - **Project scripts:** a script that does what a flow step needs (lint, format, typecheck, test one file, i18n check, boundary check, commit-message check) is used for that step and goes to `projectScripts` / `commands`; one that does not fit is left out, and the skill's own command is used. Destructive or environment-touching scripts (`seed`, `deploy`, `db:*`, `release`) are listed as *reference only*, never run without per-run permission.
   - **Capabilities:** on / off per *When it applies* in the `CAPABILITY.md` of each one with signals, with the tool chosen by the tool order of `reference/capabilities.md`.
   - **Hooks:** for each guard in `hook-templates/` (ADR 0003), the project's existing hook that overlaps it, compared side by side (what each blocks, how it is configured, which is stricter or clearer), with a recommendation: keep the project's / use the skill's / merge. No overlap → install the skill's.
   - **Docs:** the project's standards, test docs, naming and E2E conventions, glossary, ADR folder, retro folder, PR template → their paths go to config `docs` / `paths`.
   - **Agents:** `agents` defaults to the agents found on the machine.
4. **Ask** the user to approve the table (grouped: commands and scripts; capabilities; hooks; docs and paths; agents; files to create). Nothing is written before the answer.
5. **Write**, per the answer:
   - `delivery.config.json` (schema `<skill>/config/delivery.config.schema.json`);
   - `docs/delivery/onboarding.md` from `templates/onboarding.md`: the classified table, the decisions, the skill version used;
   - the hooks (`hook-templates/HOOKS.md`): `<dt> install-hooks --guards <list> [--agent-hooks claude]` prints the plan; rerun with `--write` (and `--merge` for each overlap the user chose to merge, `--upgrade` to move an existing pin or replace Node.js hooks). Commit the hook folder; every other clone runs `sh <paths.hooks>/dt.sh setup` once. `guards.gitHooks` in the config lists the guards taken from the skill;
   - the agent instruction blocks: `<dt> onboard --write-blocks` writes `templates/agent-block.md` between `<!-- delivering-tickets:start -->` and `<!-- delivering-tickets:end -->` in the instruction file of each agent in `agents` (`CLAUDE.md`, `AGENTS.md`, `.github/copilot-instructions.md`); `--create` only for the missing files the user approved;
   - missing folders only when approved: `docs/delivery/gotchas/`, the retro folder, the glossary file.
   - `/setup-matt-pocock-skills` (or the agent's equivalent invocation) when the repo has never run it; then reconcile the files it creates with the table, so no second glossary or ADR folder appears.
6. **Verify:** `<dt> onboard --verify` (config matches the schema, every command and capability check resolves to a script, binary, file or program — none is run —, the git hooks are wired and their dt is ready, instruction blocks present, `.gitignore` hides no committed delivery folder, the onboarding doc exists). Report the result, then return to SKILL.md → *Start of every run*.

## Re-onboarding

`--onboard` on a configured project re-runs the scan and shows only the differences (new tools, removed files, new agents, new capability signals). Instruction blocks are rewritten only between their markers; project-owned hooks are never overwritten, only compared, and the pinned hook version moves only with `--upgrade`.
