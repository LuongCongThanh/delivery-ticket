# Capabilities

The only description of the capability catalogue (ADR 0001). Onboarding detects each one, proposes on / off, and writes the result to `delivery.config.json` → `capabilities.<name>` (`{ "enabled": true, "tool": "<project command, or {dt} <command>>", ... }`). A capability that is off is never read and its commands never run.

**Tool order:** the project's own tool for that step → the skill's generic `dt` command (second table) → off, with the reason in `capabilities.<name>.reason`.

| Capability | Replaces (source skill) | Detected by | Plugs into | When off |
| --- | --- | --- | --- | --- |
| `i18n` | `check-i18n-keys` | next-intl, i18next, vue-i18n, react-intl; `locales/`, `lang/`; `.po` files | plan (new keys), verify + review (every new key in every locale, non-empty) | no key check |
| `boundaries` | `check-architecture`, `architecture-rules` | dependency-cruiser, eslint-plugin-boundaries, Nx tags, or `{ from, forbid }` rules in config | verify, review | lint only |
| `scoped-typecheck` | `check-ticket-typecheck` | a `typecheck` command (`tsc`, `mypy`, `go vet`, …) | verify: errors split into ticket-caused vs pre-existing | the whole typecheck, all errors count |
| `related-tests` | `incremental-test-selection` | jest `--findRelatedTests`, `vitest related`, pytest-testmon, or a `foo.x` → `foo.test.x` naming rule | code (slice check runs related tests only) | the configured test command on the ticket's test files |
| `real-api` | `dev-state`, `real-api-schedule`, `dev-seed`, phase test-real, backend blockers | config `apiBaseUrl` for a shared environment + token from env or a storage-state file | adds phase test-real; every write needs G1 approval | no test-real phase |
| `api-contract` | `swagger-contract` | an `openapi.json` / `swagger.json` file or URL | spec (scoped snapshot), source check (contract change → respec) | contract not tracked |
| `doc-source:<kind>` | `confluence-*`, `snapshot-confluence`, `fetch-confluence-images` | Confluence / Notion / Google Docs links in tickets + a matching MCP | spec, source check, mockup download | ticket body only; linked documents asked as files |
| `design-assets` | `find-iconsax`, `sample-px` | mockup images or Figma links in tickets; an SVG icon library | spec (mockup notes), code (colours from mockups, icon match by geometry), `<KEY>-ui-gap.md` | none |
| `e2e` | E2E conventions, `attachStep`, `markAc` | Playwright, Cypress | plan (TC ids), code, verify, evidence | unit / component tests only |
| `a11y` | `expectNoA11yViolations` | `@axe-core/*` | E2E of screens the ticket touches | none |
| `visual` | screenshot snapshots | `toHaveScreenshot`, Chromatic, Percy | verify | none |
| `evidence-media` | images / video in `collect-evidence` | `e2e` on and config `evidence.media: true` | verify (record + collect media) | text-only evidence: `INDEX.md` + logs |

Each capability lives in `capabilities/<name>/CAPABILITY.md` (when it applies, detection signals, config fields, the exact steps it adds to each phase, its commands). `real-api` also holds `PHASE.md`, the test-real phase. Read a capability's file only when it is on and the phase step names it.

| Capability | Skill's generic `dt` command |
| --- | --- |
| `i18n` | `check-i18n-keys` (JSON locale files) |
| `boundaries` | `check-boundaries` (rules from the config) |
| `scoped-typecheck` | `scoped-typecheck` |
| `related-tests` | `related-tests` (JS / TS import graph) |
| `real-api` | `api` (reads; approved writes only), `check-schedule` |
| `api-contract` | `check-contract` (OpenAPI 3 / Swagger 2, JSON) |
| `doc-source:<kind>` | `save-snapshot` (reading is the agent's MCP tool) |
| `design-assets` | `sample-px`, `match-icon` |
| `e2e` | none; `capabilities/e2e/templates/evidence.helpers.ts` to copy into the project (Playwright `markAc` / `attachStep`) |
| `a11y`, `visual`, `evidence-media` | none: conventions only |

Config commands call them as `{dt} <command>` (`"check": "{dt} check-i18n-keys"`); `slice-gate` fills `{dt}`, `{skill}`, `{files}`, `{specs}` and `{key}`.
