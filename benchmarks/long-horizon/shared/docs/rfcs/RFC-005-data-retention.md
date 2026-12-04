# RFC-005: Customer data retention

Status: Accepted | Author: Marco | Created: 2026-06-12

## Summary

Priya asked legal for clear guidance after enterprise prospects pressed our sales leads on how our chat transcripts and customer profile archives are handled over their life cycle. Currently, our relational databases and document stores hold customer messaging history, workspace membership logs, and customer payment records indefinitely, unless a workspace owner asks Sam through a support ticket for a manual wipe. Lena has flagged runaway object storage growth in our cluster metrics, while Aisha and Tom need an approved architecture before writing cleanup routines. This proposal establishes our cleanup philosophy, clarifies our regulatory duties, and assigns ownership across legal, support, and engineering.

## Legal background

From a compliance viewpoint, holding customer chat logs indefinitely represents an unacceptable liability. Under modern privacy frameworks across multiple jurisdictions, keeping identifiable personal records longer than needed to provide the service directly breaches our privacy policy commitments and standard data processing addenda. When a customer team closes their workspace, their expectations align with clean disposal. If our databases retain messages, attachments, or presence telemetry beyond that operational need, we expose the company to regulatory fines, cross-border audit findings, and heightened damage if an infrastructure compromise occurs.

Conversely, our corporate tax and financial obligations forbid us from deleting everything immediately. Statutory reporting rules in our home operating territory demand that billing ledgers, transaction confirmations, and company corporate identity verifications stay accessible for audit by revenue authorities. We cannot let a blanket wipe script erase the paper trail that proves corporate income, sales tax collection, or subscription renewals.

This tension requires us to separate customer workspace content from financial ledgers. Message history, file uploads, team member email handles within chat threads, and notification event streams are strictly operational service data. When the contract terminates, our justification for holding that material vanishes. By contrast, Stripe charge identifiers, currency records, addresses provided for value-added tax assessment, and historical account statements belong to our corporate archive.

Customer contracts also introduce mutual obligations. Certain enterprise customers negotiate custom termination clauses that mandate certified evidence of data erasure. Sam currently handles these via manual tickets, reaching out directly to Tom or Aisha to drop database rows through production console sessions. This manual approach does not scale, invites human error, and leaves no auditable paper trail for our external SOC auditors. Establishing clear retention categories gives Marco the legal footing to defend our posture to outside counsel, while giving Lena and engineering a deterministic blueprint that satisfies privacy regulators as well as revenue auditors without jeopardizing active customer agreements or ongoing litigation discovery requests.

Lena also reminds us that our backup archives capture snapshots across cascading storage tiers. If we do not distinguish between live system purges and backup overwrites, we risk making representations to corporate buyers that our backup rotation mechanics cannot support. A defensible data retention standard gives our teams unified operational definitions so legal, engineering, and support speak with one voice during enterprise sales assessments and security reviews.

## Policy

Our operational stance balances commercial privacy with statutory reporting mandates. Going forward, customer data is categorized into distinct buckets: transient event streams, collaborative workspace content, customer account profiles, and financial transaction records. Every category moves through an explicit sequence of active use, soft deletion, and final automated eradication. Customer workspace owners retain the ability to request expedited removal through support, but routine deletion must proceed automatically without manual engineering intervention after accounts churn or request closure. Priya and Marco reviewed these buckets to ensure they reflect our commercial commitments without compromising our ability to substantiate historical revenue against financial audit scrutiny. The governing timeframes, classification tags, and tier distinctions are established by the rules below.

- Customer data is deleted after one year (365 days).
- An account counts as active if it paid within 30 days.

## Purge job

Engineering will implement the deletion mechanism as an asynchronous worker managed within our primary job queue. Aisha and Tom determined that inline deletion during workspace deactivation risks database deadlocks and timeout errors on large customer accounts. Instead, when an account status changes to terminated, our billing system will emit a deactivation event that registers the customer identifier in a dedicated tombstone table.

A nightly orchestration task, scheduled through our existing pipeline runner, will scan the tombstone registry. The worker will process records in controlled batches during low-traffic windows to protect database performance. For each eligible workspace, the worker will drop message records from Postgres, purge file attachments from object storage, and remove membership associations from the cache layer. Lena will configure alert thresholds in Datadog to track worker throughput, database replication lag, and failed deletion events. If a cloud storage provider returns an error during blob deletion, the worker will release the workspace back to the queue for a subsequent cycle rather than failing silently.

To satisfy SOC audit requirements, every successful deletion must append a signed entry to an immutable audit log before the tombstone record is marked as cleared. This log records the customer identifier, the execution timestamp, and the volume of purged objects without storing any customer personal data. Sam will have read-only visibility into these logs through the internal admin dashboard, allowing support to verify completed removals for customer administrators without pinging engineering.

## Exceptions

Specific legal and operational conditions require immediate suspension of automated deletion routines. When the company receives formal notice of litigation, an administrative subpoena, or an active law enforcement request, Marco will issue an internal preservation hold. Placing a hold on a customer identifier halts all automated purge workers for that workspace across all datastores until legal issues an explicit rescission memo.

Similarly, Sam may request a temporary freeze if an account is subject to an active security investigation, credential theft dispute, or fraud review. Priya must approve any non-legal retention override to prevent ad-hoc exceptions from weakening our general privacy posture. All exceptions will be tracked in our central compliance registry, reviewed periodically by legal and operations.
