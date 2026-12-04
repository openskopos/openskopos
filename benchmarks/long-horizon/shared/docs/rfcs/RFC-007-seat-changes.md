# RFC-007: Seat upgrades and downgrades

Status: Draft | Author: Tom | Created: 2026-06-16

## Summary

Our admin console handles seat modifications through separate endpoints that grew organically over the past year. Aisha and I reviewed the webhook handlers that sync changes between our main datastore and the payment processor, and there is clear drift between what customers request and what the billing engine records. Lena highlighted incidents where workspace owners adjusted access while subscription tasks were still running, causing operational lockouts. Priya wants us to consolidate the upgrade and downgrade workflows into one unified pipeline before the upcoming platform release. This document outlines technical handoffs, background job states, and team responsibilities across engineering, support, and legal.

## Upgrades

When a workspace administrator requests additional capacity or transitions to higher access, the admin console currently fires an asynchronous task directly to our billing processor before committing the change to our main cluster. If that external call stalls, the user interface hangs and prompts repeated clicks. Aisha began rewriting this flow so the application writes a pending transition record into our database initially. As soon as that record exists, a dedicated background worker calls the payment gateway. If the gateway accepts the modification, a success event notifies the chat engine to lift directory limits, and Lena's operational monitoring picks up the completed state.

Support has dealt with confusion when administrators attempt to add colleagues while a previous adjustment remains pending. Sam noted that workspace owners assume new team members can log in immediately upon the button press. Under the revised approach, the workspace receives the provisioned access right away, while the billing engine updates in the background. If the payment call ultimately fails, the system rolls back the permission set and flags the incident in the support dashboard so Sam's staff can intervene before Marco needs to review breach terms.

Marco reviewed the clickthrough language and requested that we log an explicit audit event whenever an owner initiates an expansion. We will store the acting account identifier, the client browser payload, and the operational timestamp in the audit table. Aisha and I also agreed to retire the legacy upgrade script that Lena previously used during manual maintenance windows, moving all tier changes into the standard queue.

## Downgrades

Seat reductions introduce operational friction because removing access requires deactivating specific team members within the chat system. Workspace owners frequently ask support to remove seats without deciding which individual colleagues should lose access to their channels and message history. Aisha added a pre-check modal that forces the workspace administrator to select specific accounts for removal before the reduction request reaches the backend service.

After the administrator confirms those choices, the system revokes active session tokens, reassigns shared team channels to the workspace owner, and schedules the subscription change with our payment provider. Lena requested that we hold the subscription record in a staged condition until the billing cycle rolls over, rather than terminating system permissions abruptly mid-cycle. Marco reviewed this sequence to ensure our data retention commitments remain intact. The current rules governing this process are listed below.

- Seat downgrades: daily proration, paid out as account credit.

## Goodwill on downgrades (proposal from support)

Sam submitted an enhancement request on behalf of the support desk to handle scenarios where workspace owners downgrade seats by mistake or experience sudden company reorganization. Currently, when an administrator downplays capacity in error, restoring those members requires manual database adjustments by engineering, which creates a queue for Lena and Aisha.

Under the workflow Sam suggested, senior support specialists would have access to an internal tool that pauses pending deactivations and resets the account status back to its active baseline without requiring engineering assistance. Priya agreed that offering this flexibility preserves customer trust, while Marco verified that using an exception pathway for honest operational mistakes satisfies our standard customer agreements. The guidelines for applying these support exceptions follow below.

- Proposed by Sam: Downgrade credits get a 5% goodwill bonus.

## Edge cases

Several complicated conditions require defensive handling in our background architecture. One common edge case occurs when an account administrator submits an adjustment, then immediately submits another change while the original worker is still communicating with the payment processor. To stop race conditions, Aisha introduced a distributed lock keyed on the workspace identifier. Any subsequent attempt to modify seat capacity while a lock is held returns an operational conflict response, prompting the administrator to wait until the active transaction settles.

A different failure mode involves payment methods that lapse during an active modification sequence. If the gateway rejects the card update during an expansion, the billing daemon must avoid leaving the workspace in a partially provisioned state. Lena configured a reconciliation task that checks for unconfirmed subscription payloads and triggers an alert in the customer console. If the customer does not remedy the issue, the chat platform gracefully steps back the newly allocated privileges. Sam agreed that handling this programmatically reduces urgent incoming tickets.

We must also handle the scenario where a workspace owner initiates a seat reduction and then deletes their own personal profile from the team before the scheduled subscription change completes. In that situation, channel ownership defaults to the oldest remaining active administrator, and our event bus assigns the pending billing ticket to that surviving administrator.

Finally, network partitions between our application servers and the payment provider occasionally cause lost webhooks. Aisha built an idempotency verification step into our ingestion worker so that duplicate webhook deliveries do not alter account status repeatedly. Marco asked that we preserve all raw webhook payloads in our long-term logging bucket for compliance audits, which Lena has already implemented across our production clusters.
