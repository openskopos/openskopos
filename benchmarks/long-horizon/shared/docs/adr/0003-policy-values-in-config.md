# ADR 0003: Policy values live in billing/config.py

Status: Accepted | Author: Tom | Created: 2026-05-20

## Context

We currently have product parameters and operational rules scattered all over our backend code. Aisha found hardcoded checks inside the webhook processor, while other checks were tucked away inside background workers and database triggers. Whenever Priya requests an update following conversations with Marco, engineering has to spend effort searching through pull requests and repository history just to locate where that specific behavior lives.

This setup creates friction across teams. Sam frequently escalates customer tickets because support cannot verify our actual operational behavior without asking engineering to inspect application code. Lena has raised concerns during deployments because configuration parameters were split between environment variables, database tables, and inline constants. When an incident occurred recently, Aisha and I spent significant effort reconciling what Marco had approved against what was actually executing in production.

Our codebase handles Pro and Business tiers, but the boundaries between core application logic and company operating guidelines have blurred. Having operational parameters defined inside nested conditional branches makes testing difficult and prevents legal and product stakeholders from auditing our system directly. We need one dedicated location in our repository where these parameters live, so everyone knows where to verify them and updates do not require wide code modifications across unrelated services.

## Decision

We will consolidate all billing and subscription policy values into one module located at `billing/config.py`.

All operational limits, grace settings, and related system constants will be declared as plain Python constants within this file. Aisha and I will remove hardcoded values across background jobs, webhooks, and domain models, replacing them with direct imports from this module.

No policy constant may be defined in environment variables, database seed scripts, or local helper functions. Any change to a policy value must go through a dedicated pull request touching this file, requiring review from Priya for product alignment and Marco for compliance. Lena will verify that deployment manifests no longer contain overrides for these settings.

## Consequences

This architecture clarifies ownership and significantly accelerates our deployment review cycle. Sam and the support team gain an authoritative reference when triaging customer inquiries, eliminating the need to inspect commit logs or ask Aisha and me to confirm active behavior. Marco and Priya can audit our entire policy footprint in one file during routine reviews, ensuring that legal updates and product decisions match what runs in our software.

Testing also becomes much simpler. Our automated test suite can now mock one module or import constant definitions directly, rather than overriding disparate environment variables or patching scattered functions. Lena benefits from cleaner deployment pipelines because service containers no longer need synchronization of separate configuration flags across servers.

However, this pattern introduces trade-offs. Because these constants reside in application code, updating any policy requires a full code deployment rather than a runtime configuration toggle. Engineers must exercise discipline to avoid reintroducing inline logic or hiding values elsewhere in the codebase. Aisha will add a linter rule in our continuous integration pipeline to block hardcoded literals in billing modules, ensuring all developers import from our central configuration file. Tom will document the file structure in our developer handbook so new team members understand our convention.
