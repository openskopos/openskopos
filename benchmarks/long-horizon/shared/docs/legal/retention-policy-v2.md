# Data retention policy (revised)

Author: Marco | Created: 2026-09-01

## Purpose

We revised our internal data retention stance because our previous setup caused friction across customer conversations and platform operations. Sam kept flagging customer tickets where workspace administrators asked why old chat messages lingered after account closure, while others asked for archived billing records to satisfy tax reviews. At the same time, Lena warned us about storage bloat inside our primary PostgreSQL clusters and Stripe synchronization logs, which Aisha and Tom had to prune using manual scripts whenever disk space got tight. Priya and I sat down to align customer expectations with our actual statutory and privacy duties.

As we scale both Pro and Business tiers, we need clear boundaries between active team communication, cached session tokens, and financial audit artifacts. We cannot treat conversation snippets the same way we treat tax records or charge receipts. Keeping operational records indefinitely creates a serious exposure surface if an old data store gets compromised, but purging billing events prematurely exposes us to tax liability and auditor scrutiny. This document establishes why we keep certain categories of information, how teams determine operational necessity, and when engineering must wipe data permanently from our servers.

## Retention period

Our engineering team will adjust the automated lifecycle jobs according to the rules below. Aisha previously set temporary environment variables to hold records, but we now require formal schedule definitions based on classification. Different information classes require distinct timeframes because customer expectations around conversation logs differ from statutory bookkeeping demands. Review the operational guidelines carefully before adjusting cron triggers or cloud database settings.

The current rules are below.

- Retention is six months (180 days).

## Scope

This policy applies across our entire software platform, including our real-time messaging pipeline, customer billing portal, internal logging infrastructure, and support ticketing integrations. Every piece of information generated through customer activity falls into this framework. Specifically, the scope covers chat messages sent within channels, direct peer messages, uploaded file attachments, workspace member directories, and profile settings managed by workspace administrators.

On the billing and commercial side, the policy governs records maintained within our payment provider dashboards, subscription transition event logs, invoice delivery metadata, and tax calculation records. It also extends to technical artifacts generated while running the service, such as access tokens, application error logs, audit trail entries, and temporary file caches managed by Lena in cloud storage buckets.

Customer support conversations managed by Sam and correspondence handled through our help desk software are likewise bound by these expectations. Personal notes maintained by staff members outside authorized systems are expressly prohibited. Neither Tom nor Aisha should create independent database dumps or backup snapshots on local development machines without immediate sanitization, as unmonitored local copies bypass our governance framework entirely and create unacceptable compliance exposure for our business.

## Deletion

When records reach their end of life, deletion must be irreversible across all production systems and warm replicas. Tom and Aisha implemented a staged mechanism where records undergo a preliminary soft-delete flag before automated background jobs execute hard removal. Marking a record as deactivated merely hides it from workspace members and search indices; true compliance requires database rows to be scrubbed and associated object storage keys to be permanently purged.

For chat logs and user uploads, background workers sweep through tombstoned records, removing file blobs from object storage and stripping metadata rows from relational tables. Lena maintains oversight of bucket lifecycle rules so that lingering file fragments expire cleanly. Backup archives present a unique challenge, as database dumps cycle on independent rotations. When a customer demands complete workspace eradication through Sam, the team applies cryptographic erasure where feasible or confirms that rolling system backups overwrite the remaining data over standard operational cycles.

Aisha documents all automated pruning runs in our central observability platform. Any manual script execution requires peer review and sign-off to ensure production data is not dropped mistakenly. After hard deletion finishes, records cannot be restored by support agents or engineering staff.
