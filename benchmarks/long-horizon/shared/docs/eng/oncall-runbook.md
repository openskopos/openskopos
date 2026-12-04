# Billing on-call runbook

Author: Tom | Created: 2026-07-08

## Before your shift

Before taking over the on-call pager, coordinate with Aisha or whoever is finishing the prior rotation. Make sure your administrative credentials work for the primary cloud console as well as the payment provider dashboard. If you need elevated database access, request temporary clearance through Lena so you are not scrambling during an active incident.

Next, review the open handoff notes in the team repository. Check in with Sam to see if support has noticed any persistent customer complaints regarding subscription statuses or team provisioning. Support often spots checkout snags long before automated systems trigger an incident. You should also check the deployment board to see whether Lena has queued any infrastructure changes or if Priya has scheduled changes to feature availability flags. When core services are undergoing maintenance, billing workers can run into unexpected connection resets.

Finally, verify that your local environment has the debugging scripts synced and ready. Ensure your administrative authentication token has not expired and that you can query the charge ledger and event queue without delay. If anything looks broken or permissions are missing, resolve it with Lena before the rotation handoff is finalized.

## Alerts

When an alert fires, acknowledge the page promptly so the system does not escalate outward. Open the main observability dashboard and inspect the error rate across our payment workers and checkout endpoints. The billing pipeline relies on several asynchronous queues, so an alert typically indicates that queue depths are backing up or the payment processor is rejecting requests.

Begin by determining whether the issue stems from our own cluster or the external provider. Check the external provider status page and our outbound networking logs. If outbound requests are timing out, check with Lena to verify if our network gateway or egress proxies are degraded. If the provider is functioning normally, inspect our application logs to identify the failing component. Common culprits include database pool starvation, deadlocks during subscription record updates, or unhandled exceptions thrown during payload serialization.

If an alert points to elevated failure rates for subscription transitions, notify Sam so the support team can watch for inbound tickets from customers unable to update their accounts. Do not attempt dangerous manual database edits to silence an alert. If you see elevated error rates across multiple services, pull Aisha into the incident response immediately. Aisha knows the connection pooling logic inside out and can help diagnose worker bottlenecks.

Keep operational notes updated in the active incident ticket throughout the event. Document when the spike began, what services were impacted, and any configuration adjustments you applied. If you need to temporarily throttle background sync jobs to let critical user checkout transactions through, inform Priya before making the change so product understands the temporary downstream impact on reporting. After metrics stabilize and error rates return to normal, post a brief summary before closing the incident.

## Stuck charges

A stuck charge occurs when a checkout transaction or renewal attempt enters an indeterminate state. This usually happens when our backend sends a charge request to the payment gateway, but the network connection drops before we receive the confirmation payload. Our billing engine creates an internal ledger record in a pending state, waiting for confirmation that never arrives.

To investigate, locate the customer record in the internal administrative portal using their organization identifier. Compare the ledger state in our database with the charge log in the payment provider dashboard. Check the idempotency key attached to the request. If the provider never recorded the charge, check application logs for exceptions thrown prior to network dispatch. If the provider shows the payment as successful but our internal database still marks it as pending, do not execute a brand new charge. Instead, run the reconciliation script Aisha built to manually sync the state from the provider payload into our database.

If a transaction shows conflicting states or if a customer disputes a charge, loop in Marco before taking action. Marco handles regulatory and compliance questions and will tell you whether the transaction requires manual legal review. At the same time, keep Sam updated so support can reassure the customer that their account will not be interrupted while we verify the transaction record. Document every script execution and data fix directly in the incident tracking system for auditable tracking.

## Webhooks

Our billing architecture relies on incoming webhooks from the payment gateway to keep account states, renewals, and payment statuses synchronized. When the provider emits an event, our ingestion service validates the cryptographic signature, writes the raw event payload to durable storage, and publishes a message to the worker queue.

If webhooks begin failing, check the ingestion endpoint health metrics right away. Signature verification failures usually mean an encryption secret was rotated incorrectly or an intermediate proxy stripped necessary headers. If signatures pass but the worker queue is stalling, inspect worker logs for unhandled schema changes. Aisha restructured the event processor to isolate failures into a dead letter queue, preventing an isolated malformed event from blocking other events.

When you encounter messages parked in the dead letter queue, pull one event payload and inspect the failure trace. Often, an event fails because the corresponding organization record does not exist yet due to an out of order delivery sequence. After you identify and fix the underlying issue, use the administrative tool to replay the failed events from storage.

Do not delete or drop any unprocessed webhook messages. If events fail consistently across several accounts, notify Lena to check queue health and alert Sam that account status updates might lag behind real world payments. Keep Priya informed if subscription tier provisioning is delayed, since users who just upgraded their plan will expect their new capabilities to unlock without manual intervention.

## Escalation

You are not expected to solve every billing crisis alone. If an outage affects user access, core checkout flows, or database consistency, escalate immediately. Bring in Aisha for bugs deep in the billing engine code, transaction deadlocks, or persistent worker queue failures. Contact Lena if the problem involves infrastructure, cloud connectivity, network routing, or database capacity limits.

When an issue touches user agreements, terms of service, or disputed transactions, bring Marco into the discussion. Marco ensures our remediation steps stay fully compliant with our legal commitments. For widespread service degradation or user facing messaging, coordinate directly with Sam so support can prepare communication templates and handle incoming volume without panic. If an incident forces us to make product trade offs, such as pausing certain plan features or temporarily disabling self service upgrades, consult Priya to get sign off before altering customer facing behavior.
