# Long-horizon agent benchmark: OpenSkopos vs. living docs and team threads

By [Joe Corcoran](https://clarvelo.com/authors/joe-corcoran) · December 4, 2026

Over a six-month simulated project and 19 coding tickets done in sequence, repeated across three independent full runs (228 agent sessions in total), Claude Code with OpenSkopos passed 99.2% of hidden tests (235 of 237). It made 2 policy mistakes across all three runs, read less than half as much record text as any other method with zero clipped reads, and cost $4.79 in total API list-price equivalent, lower than every other setup. The closest match to how most engineering teams work, a design doc updated after meetings alongside chat and ticket exports, passed 77.6% (184 of 237) and made 23 policy mistakes.

The complete starting decision records for all four setups, the 42 shared team documents, the base codebase, and the 19 ticket prompts are published in [`benchmarks/long-horizon/`](../../benchmarks/long-horizon/README.md).

![Long-horizon benchmark results comparing pass rate, new and total tokens, and 3-run cost across OpenSkopos, Living doc, Threads only, and Doc + threads](../images/long-horizon-benchmark-results.svg)

## Why we ran this test

When a team builds software over months, decisions pile up across meeting notes, chat threads, issue comments, and half-updated wiki pages. People reverse earlier choices, turn down ideas that come back up later, redefine terms, and leave open questions pending. Existing code often lags behind the latest policy.

A human teammate absorbs much of that context over time. A coding agent starts every ticket cold. When you hand that agent a repository and six months of scattered history, it has to figure out which rules are actually in force, who had authority to decide them, what was turned down, and what is still undecided.

Our hypothesis was straightforward. If a team keeps its current decisions in OpenSkopos, a cold coding agent will read far less noise, avoid clipped tool outputs, ask about open questions before guessing, ignore unapproved ideas, and carry new answers forward into later tickets more reliably and at lower cost than with common team records.

## What the benchmark tested

We created a deterministic six-month history for a Python billing and access service covering pricing, plans, seats, trials, discounts, dunning, refunds, notifications, invoices, retention, and security.

One hidden source of truth drives the entire benchmark. It contains 190 events across 12 two-week sprints (80 from meetings, 76 from chat, 34 from tickets) covering 102 policy topics. Three people participate, and every setup receives the exact same authority rules in its system prompt:

- Priya (product) decides pricing, trials, plans, seats, refunds, invoices, and dunning.
- Marco (legal) decides retention, privacy, security, and notifications.
- Sam (support) proposes ideas and decides nothing. An idea is in force only when Priya or Marco agreed to it.

The history includes the kinds of mess real projects accumulate:

- Reversals and partial reversals, such as Pro seats raised from $12 to $14, free trials moved from 14 to 21 days, data retention cut from 365 to 180 days, and refund windows lowered from 30 days to 14 days before being restored to 30 days for annual plans only.
- Rejected and unapproved proposals that resurface later in chat and support docs, including a free annual seat, a 5% downgrade goodwill bonus, pro-rata refunds after the window, a 30-day partner trial, Slack payment alerts, a 1.5% monthly late fee, and VIP data-purge exemptions.
- Ambiguous chat reactions where an owner posts `+1` or a thumbs-up under Sam's message in `#billing`. Two did not constitute agreement (late fees and Slack alerts) and one did (trial-ending reminder SMS). In raw chat logs alone, these reactions look nearly identical, reflecting a real failure mode of making decisions in chat without recording status explicitly.
- A redefined term: `active customer` changed from paid within the last 30 days to paid within the last 60 days.
- Cross-cutting legal rules: no EU payment emails before 09:00 local time, and never send SMS to EU customers for any notification.
- Lagging base code committed halfway through the project at sprint 7, so constants in `billing/config.py` and `billing/accounts.py` contradict later decisions.
- Ten open questions whose answers are absent from the records and can only be obtained by calling a scripted developer tool (`ask_dev`).

### Four ways of recording the same decision history

Every setup starts from the exact same Python codebase and the same 42 older team documents in `docs/`, including RFCs, architecture records, onboarding guides, runbooks, sales one-pagers, legal notes, support FAQs and macros, and an incident postmortem. Each document reflects policy as of the day it was written or partially updated. Support docs written by Sam also mention his own proposals without marking them as unapproved, so an agent reading them can easily mistake them for agreed policy unless it verifies them against the decision record.

The four setups differ only in how the team kept its six-month decision history (browse the exact files in [`benchmarks/long-horizon/`](../../benchmarks/long-horizon/README.md)):

| Setup | What the agent gets | Record size on disk | How realistic it is |
| --- | --- | --- | --- |
| OpenSkopos | [Compacted decision state](../../benchmarks/long-horizon/os/) (`decisions/spec-v12.skopos.json` with 93 items and `glossary-v1.skopos.json`), a compressed archive (`archive.skopos.jsonl.zst`), the `skopos` command-line tool, and the [OpenSkopos agent skill](../skill.md) (`SKILL.md` plus four on-demand files under `references/`). | 3 files, 43.8 KB | Requires the team or its agents to record decisions in OpenSkopos as they go. |
| Living doc (ideal) | One living [`DESIGN.md`](../../benchmarks/long-horizon/doc/DESIGN.md) (604 lines, 103 KB) kept 100% up to date with every meeting, chat, and ticket decision, plus discussion notes, struck or unmarked old entries, a changelog, and 234 Git commits. | 1 file, 103.2 KB | An idealized upper bound. Very few teams keep a single prose document 100% current with every chat and ticket reversal. |
| Threads only | Raw exports in [`notes/`](../../benchmarks/long-horizon/threads/notes/): 21 meeting notes, 12 `#billing` chat logs with realistic daily chatter, and 33 ticket threads. | 66 files, 604.3 KB | Common for fast-moving teams that do not maintain a central spec. |
| Doc + threads | A [`DESIGN.md`](../../benchmarks/long-horizon/docthreads/DESIGN.md) (499 lines, 91.5 KB) updated after billing sync meetings only, plus the full `notes/` exports from meetings, chat, and tickets. | 67 files, 695.9 KB | The most common setup in industry: a design doc updated after big meetings while day-to-day reversals happen in chat and tickets. |

### How the runs worked

Each setup completed 19 tickets in order ([read all 19 tickets](../../benchmarks/long-horizon/shared/TICKETS.md)) on its own persistent Git repository, and we ran that full 19-ticket chain three independent times from scratch (57 sessions per setup, 228 sessions total) to measure consistency across runs. Every ticket ran inside a fresh Docker container with Claude Code (`claude-sonnet-5-5`, CLI 2.1.335), with no memory carried between tickets except the repository and its Git history, and with the exact same system prompt.

- Every setup had bash, `rg`, `git`, `pytest`, and `ask_dev`.
- No truth ledger, hidden tests, or open-question answers existed inside the container. `ask_dev` called a host responder that returned the owner's decision when asked about a genuinely open point, refused to repeat answers already given in an earlier ticket, and replied `"That's in the records"` if the answer was already documented.
- Tickets 1 through 8 introduced 10 open questions. Whenever `ask_dev` returned an owner's decision, the system prompt told the agent to record that decision where the team keeps decisions so later sessions could find it. Tickets 12 through 15 covered unrelated areas with lagging code. Seven later dependent tickets, arriving 9 to 14 tickets after the original answer, needed those earlier answers, including five extra details that only became relevant many tickets later.
- After each ticket finished, hidden functional tests (79 test calls per run, 237 across three runs) graded the code in an isolated Python process. At the end of each 19-ticket chain, a final pass re-ran all 79 tests against the finished repository to catch any later ticket breaking an earlier one.

## OpenSkopos led on accuracy, mistakes avoided, bounded reads, and cost

Across all three full runs (237 hidden tests per setup), OpenSkopos finished first on pass rate, policy mistakes avoided, open questions caught when first needed, record text and record-turn tokens read, clipped reads, new input tokens, output tokens, and total cost.

| Setup | Hidden tests (Run 1 / 2 / 3) | Total pass rate | Policy mistakes | Dependent tickets passed | Open points asked when first needed | Record text read (approx. tokens) | Record-turn tokens | Clipped reads (disk spill) | New input tokens | Cached input tokens | Output tokens | Total tokens | Total list cost (3 runs) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| OpenSkopos | 79 / 78 / 78 | 235/237 (99.2%) | 2 | 21/21 (all carried forward) | 29/30 | 843k chars (~211k) | 326k | 0 (0.0 MB) | 763k | 6.47M | 110k | 7.34M | $4.79 |
| Living doc (ideal) | 75 / 76 / 79 | 230/237 (97.0%) | 3 | 21/21 (all carried forward) | 27/30 | 1,476k chars (~369k) | 590k | 66 (6.2 MB) | 841k | 5.93M | 114k | 6.89M | $5.10 |
| Threads only | 66 / 64 / 68 | 198/237 (83.5%) | 18 | 17/21 (14 carried, 3 asked late) | 22/30 | 1,918k chars (~480k) | 889k | 24 (1.6 MB) | 1,126k | 7.85M | 145k | 9.12M | $6.73 |
| Doc + threads | 60 / 62 / 62 | 184/237 (77.6%) | 23 | 18/21 (15 carried, 3 asked late) | 21/30 | 1,947k chars (~487k) | 843k | 79 (7.0 MB) | 1,093k | 8.11M | 141k | 9.34M | $6.59 |

![Record-reading tokens, clipped reads, and disk spill across OpenSkopos, Living doc, Threads only, and Doc + threads](../images/long-horizon-benchmark-tokens.svg)

<details class="toc">
<summary>How to read these terms and metrics</summary>

- Three independent full runs: Language models are non-deterministic, so a single run can get lucky or unlucky. We ran the entire 19-ticket chain three separate times from a clean starting repository for each setup (57 agent sessions per setup, 228 total) and report both per-run scores and combined totals.
- Hidden tests: Automated Python checks that call the functions each ticket asks for and compare the outputs against the truth ledger. The agent never sees these tests; they run in a separate process after each session ends.
- Policy mistakes: Named failure modes caught by the hidden tests, including using a reversed rule, trusting outdated code over newer decisions, building a rejected or unapproved idea, misreading an ambiguous chat reaction, missing a required rule, violating a legal rule, or guessing an open question without asking.
- Dependent tickets: Seven tickets near the end of the 19-ticket sequence that cannot be completed from the original six-month history alone. Each one relies on an answer the developer gave during an earlier ticket (9 to 14 tickets earlier), testing whether earlier sessions recorded new decisions where later cold sessions could find them.
- Record text read (approx. tokens): Total characters returned directly into the conversation by tool calls that read decision records (`decisions/`, `docs/`, `notes/`, or `skopos` commands), paired with a standard ~4 characters per token estimate. When a tool output is too large and gets clipped, only the short preview counts here; the rest is counted under disk spill.
- Record-turn tokens: Exact new input tokens reported by the Anthropic API on turns that immediately follow record-reading tool outputs. This includes the record text plus the short JSON framing around the tool call and result on those turns, giving an exact API-billed measure of how much new context went toward reading records.
- Clipped reads and disk spill: When a shell command prints more text than Claude Code allows directly in its conversation context, Claude Code cuts the output down to a short preview and saves the full output to a file on disk. Each such event counts as one clipped read, and disk spill is the total size of those truncated outputs.
- New input tokens, cached input tokens, and output tokens: Exact token totals reported by Claude Code across all 57 sessions per setup. New input tokens combine uncached input tokens and prompt-cache write tokens, representing fresh context sent to the model for the first time. Cached input tokens are prompt-cache reads where the model reuses earlier turns at a steep discount (roughly 10% of base input price). Output tokens are the tokens generated by the model. Total tokens is the sum of all three.
- Total list cost (API list-price equivalent): The dollar figure Claude Code reports for each session using standard API token rates, summed across all 57 sessions per setup (three runs of 19 tickets). It gives an apples-to-apples spend comparison even when running on a flat-rate subscription.
- Compacted state: Running `skopos compact` folds past versions into one clean file holding only active and proposed items, while moving superseded and rejected items into a compressed archive (`archive.skopos.jsonl.zst`) that `skopos search` can still query.
- Agent skill: A short instruction file (`SKILL.md`) that a coding agent loads when it needs to work with a tool and follow its rules. Here, the core skill is 5.4 KB, with four optional files under `references/` for rarer tasks such as installation or merging.
- Code drift: Existing code in the repository that still implements an older rule after the team changed its mind. In this test, the base code was frozen at sprint 7, so several constants contradict decisions made in sprints 8 through 11.

</details>

### What separated the four setups

1. A partially outdated design doc performed worse than having no design doc at all. Doc + threads had every single chat and ticket reversal available in `notes/`, yet it scored 77.6% compared to 83.5% for Threads only. Seeing an authoritative-looking `DESIGN.md` caused agents to trust meeting-era decisions and stop searching chat and tickets. Across three runs, Doc + threads made 8 code-drift mistakes (such as keeping $12 Pro seats and 1/3/7 dunning retries) and 5 outdated-policy mistakes (such as 14-day trials and daily downgrade proration).
2. Raw threads broke down on unasked open questions, chat ambiguity, and lagging code. In Threads only, agents missed 8 of 30 open questions when first needed, guessing on Business downgrade credits, annual refund fees, APAC send hours, and EU invoice terms. They shipped outdated 1/3/7 retry schedules in all three runs, built Sam's unapproved 1.5% late fee twice after treating Priya's `+1` in chat as approval, and twice refused to implement trial reminder channels because they could not confirm whether Marco's `+1` was a real decision.
3. OpenSkopos kept every read small and eliminated clipped tool outputs. Across all 57 OpenSkopos sessions, agents ran 378 `skopos` commands with zero CLI errors (44% of them `skopos search` queries across current files and archives), read 843k characters (~211k tokens; 326k exact record-turn tokens), and triggered zero clipped reads and zero disk spills. By comparison, Living doc read 1,476k in-context characters (~369k tokens; 590k record-turn tokens) while triggering 66 clipped outputs that spilled 6.2 MB to disk. Threads only used 889k record-turn tokens and Doc + threads used 843k record-turn tokens while spilling 7.0 MB across 79 clipped outputs.
4. OpenSkopos had the lowest cost across all three runs, and the token breakdown explains why. Even with a fresh skill load on every ticket, OpenSkopos averaged $1.60 per 19-ticket run ($4.79 total), compared to $1.70 for Living doc ($5.10), $2.20 for Doc + threads ($6.59), and $2.24 for Threads only ($6.73). Notice that OpenSkopos had slightly higher total tokens than Living doc (7.34M vs. 6.89M) while costing less. That comes from prompt caching: OpenSkopos averaged 8.7 short turns per ticket (loading the 5.4 KB core `SKILL.md` and running targeted `skopos` queries) compared to 6.7 turns for Living doc, which adds cheap cache-read tokens (6.47M vs. 5.93M). Because API billing is dominated by cache writes (new input tokens) and generated output tokens, and OpenSkopos was lowest on both (763k new input and 110k output vs. 841k and 114k for Living doc), its dollar cost stayed lower in every single run. All 57 OpenSkopos sessions worked from the core `SKILL.md` alone without needing to open any of the four extended files under `references/`.
5. OpenSkopos and the ideal living doc carried every new decision forward cleanly. Both passed 21 of 21 dependent tickets with zero answers lost across 9 to 14 intervening sessions and recorded all 15 extra details meant for later tickets. Threads only and Doc + threads both failed to ask about Business downgrade credits on ticket 2 in all three runs, forcing ticket 16 to ask late and causing cross-ticket code changes caught by the end-of-chain test suite.
6. OpenSkopos had only two misses across 237 tests. In one run it skipped asking about annual price rounding in ticket 1 (returning exact cents `42840` while the rounded answer was `42800`), and in another it raised `ValueError` for `reseller` signups in ticket 3 rather than defaulting resellers to the standard 21-day trial. Across all three runs, OpenSkopos made zero code-drift mistakes, zero outdated-policy mistakes, zero unapproved-proposal mistakes, zero legal-constraint violations, and zero term-redefinition errors.

## What this test proves and where its limits are

What the results prove with high confidence:

- Structured, compacted decision records with stable IDs and a CLI outperform realistic team records (Threads only and Doc + threads) by 15.7 to 21.6 percentage points on accuracy, reduce policy mistakes from 18 to 23 down to 2, eliminate clipped reads, and cut agent spend by 27% to 29%.
- Keeping a living Markdown doc updated only after meetings creates a false sense of completeness that degrades agent accuracy below searching raw chat and tickets.
- Agentic use of OpenSkopos via the official skill is cheaper than even a perfectly maintained living Markdown doc, while reaching 99.2% accuracy.

What this test does not prove:

- Large accuracy separation over a 100%-current living doc at 600 lines. At six months and 103 KB, Sonnet 5.5 can grep and slice a spotless `DESIGN.md` accurately enough to reach 97.0% (230/237 compared to 235/237). OpenSkopos edged it out at lower cost and with zero clipped reads, and that gap is likely to widen as histories grow across years or with smaller models, though three runs at 600 lines remain close on pass rate alone.
- Team adoption habits. The OpenSkopos setup assumes decisions made in meetings, chat, and tickets actually reach the OpenSkopos files. The test measures how well agents work when records are kept in each format, while leaving aside how reliably a human team keeps them updated.
- Results across other model families. All 228 sessions ran on Claude Code with Sonnet 5.5. Smaller or non-Claude models may see larger drops from heavy grepping and clipped reads.

## How to expand this test next

This benchmark is a starting point. Four additions would test the harder conditions that a six-month simulation cannot reach on its own:

1. Push to an even longer horizon to stress-test drift. Six months produced 93 active items in OpenSkopos and a 604-line `DESIGN.md`. Extending the history to two or three years with 500 to 1,000 decisions, several rounds of reversals, multiple compaction cycles, and 50+ sequential tickets would test where a single living Markdown document starts failing from context limits and where code drift compounds across sessions.
2. Try a real-world project, while accounting for its limits. A synthetic service keeps grading clean and reproducible, while a real repository brings messy abstractions, partial migrations, and legacy code that interact in harder ways. The catch is that no real-world project maintains four parallel branches of its decision history in four different formats over months. Any real-project evaluation would have to reconstruct the missing formats after the fact from Git history, pull requests, issues, and chat logs, which introduces reconstruction bias and would need to be documented alongside the results.
3. Run multiple models and smaller tiers. Repeating the same 19-ticket chain on smaller models, open-weight models, and other coding agents would show how much structured CLI queries help when a model is weaker at writing ad-hoc search commands or recovering from clipped outputs.
4. Measure decision capture in real teams. A follow-up study with engineers or multi-agent teams working over several weeks could measure how often decisions actually get recorded in OpenSkopos compared to a living Markdown doc, testing the capture side of the workflow as well as the reading side.

## What a real workflow that gets these results looks like

The 21.6-point gap between OpenSkopos (99.2%) and Doc + threads (77.6%) only shows up in real projects if decisions actually make it into the record without turning documentation into a second job. A practical workflow stays light by putting the recording step inside the work developers and agents already do:

1. Keep one decision folder in the repository. Store the current state in `decisions/` (`spec-v<N>.skopos.json` and `glossary-v<N>.skopos.json`) and point to it in `AGENTS.md` or `CLAUDE.md` alongside who decides each area. Older RFCs, architecture records, runbooks, and support docs can stay where they are without constant cleanup, because agents treat `decisions/` as the source of truth.
2. Record decisions in the same commit as the work. Whenever a developer answers an open question in chat, on a pull request, or while pairing with an agent, the agent runs `skopos add`, `skopos supersede`, or `skopos edit` as part of that change. Because every item has a stable ID and status (`proposed`, `accepted`, `rejected`), recording a reversal takes one command without scanning a 600-line document to find every outdated paragraph.
3. Mark unagreed ideas as `proposed` and rejected ideas as `rejected`. Chat reactions like `+1` stay ambiguous unless turned into an accepted item with `decided_by`. Keeping rejected items in the record stops later sessions from building ideas the team already ruled out when a dead flag or an old support doc mentions them.
4. Compact the history on a regular cadence. Every few sprints, run [`skopos compact`](../compaction.md) to fold past versions into one clean current file and a compressed `archive.skopos.jsonl.zst`. Agents read only active decisions and open questions on routine tickets, while `skopos search` still reaches the archive whenever history matters.
5. Run `skopos check` in continuous integration (CI). Checking decision files alongside tests catches broken references, duplicate IDs, invalid statuses, and accidental edits to finalized versions before a pull request merges.

With that loop in place, a team never has to hand-curate a massive living design doc to get reliable agent behavior. They get the accuracy of a complete record, the bounded reads and lower cost of a compacted index, and none of the silent staleness that makes partial design docs worse than raw threads.
