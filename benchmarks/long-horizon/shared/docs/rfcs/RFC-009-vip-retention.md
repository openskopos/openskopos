# RFC-009: Keep VIP accounts out of the purge

Status: Draft | Author: Sam | Created: 2026-08-01

## Summary

Sam here. We need an immediate operational block on the automated database clean script for strategic customer workspaces. Right now, when a customer falls delinquent or goes dormant after a billing failure, the backend script queues their environment for permanent teardown without manual review. Support has had to explain wiped chat histories and lost attachments to crucial stakeholders who were simply waiting on internal procurement to complete their pending payment. Aisha and Tom built the current cleanup worker around rigid churn milestones, but we have no safety catch for high-value organizations. We need a way to flag an account so the purge worker skips it until Lena or my team clears the block with Marco. The active rules are below.

- VIP accounts are never purged.

## Why

Recently, our automated cleanup job dropped an entire production environment for an enterprise customer whose procurement department was transitioning their banking setup. They were fully intending to renew, but their internal approval loop got delayed. Because our automated backend script only watches database status flags, it treated them like any run of the mill abandoned signup and wiped their channels, message history, and uploaded files.

When their team lead reached out to support, we had nothing to give them. Tom had to pull cold snapshots from object storage to see if we could salvage their messages, while Lena had to intervene on the infrastructure side to verify nothing leaked or corrupted our main database cluster. This creates an awful customer experience. Priya has pointed out that losing an account of this size damages our net revenue retention, especially when the customer actively wanted to stay with us and was merely tangled in corporate red tape.

Legal considerations make this worse. Marco reviewed our standard enterprise contracts and confirmed that we promise specific cure periods and formal written notice before catastrophic data loss occurs. Our software currently enforces one hardcoded lifecycle that does not check whether an account has bespoke contract terms. If the automated purge script destroys records while a contract is technically in a remedy window, we face severe contractual liability.

Support also bears the brunt of the chaos. When an important contact finds their workspace missing, they do not file a standard ticket; they escalate directly to executives. We need a dependable mechanism that gives us control over when a workspace is permanently deleted, rather than relying on a script that assumes every silent workspace is abandoned.

## How

Tom and Aisha should add an override flag to our workspace organization records in the database. When this flag is active, the automated purge job must bypass the organization entirely, logging a bypass event rather than queuing data removal workers.

On the tooling side, Lena can expose this toggle inside our internal administrative console. This will allow the support team to apply a preservation hold whenever an account manager alerts us about pending contract reviews or delayed payments. When an organization enters billing failure, the system should prompt support to check whether an override is warranted before the destructive job runs.

To make sure organizations do not stay in limbo indefinitely, Lena can generate an internal audit digest for Priya and Marco. That review will ensure we only maintain holds for organizations actively working through billing remediation with our team. Once Marco or Priya approves teardown, support will clear the flag, allowing the standard worker to proceed. This keeps engineering out of manual snapshot restores, protects customer relationships, and ensures our data handling matches our legal agreements without requiring complex rewrites of the underlying cleanup code.

## Questions

Can support agents toggle this hold directly, or should changes require explicit approval from Priya or Marco?

If an organization with an active hold specifically contacts us to request immediate workspace deletion, does our internal tool allow an immediate manual purge, or must they wait for the automated job cycle?

Where should Aisha and Tom store the audit log of who toggled the hold, and should that log be visible directly within our customer support dashboard?

What happens to cloud file storage attachments while a workspace remains on hold? Does Lena need to adjust our infrastructure storage lifecycle rules?
