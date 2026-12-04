# Postmortem: double dunning retries

Author: Aisha | Created: 2026-08-18

## Summary

During a deployment of the billing service, our background payment retry worker began dispatching duplicate collection attempts for accounts with failed renewals. The problem surfaced when Sam reported an unusual spike in customer tickets complaining about repeated settlement requests hitting their banks in rapid succession. I checked the production telemetry alongside Tom, while Lena looked into our queue health and database replication status. We discovered that the queue listener was processing failed events repeatedly because message acknowledgments were timing out during high latency on the primary database cluster. Priya coordinated team communication while Marco evaluated the regulatory implications regarding our processor terms. To mitigate the issue, Tom temporarily paused the queue consumer worker while I purged duplicate entries and deployed a hotfix with explicit locking. Normal operations resumed after verification.

## Timeline

* Early morning: Tom deployed the updated dunning worker code to production following our standard release review.
* Midday: Lena observed database replication lag and elevated response times across the billing cluster during a heavy batch run.
* Shortly after: The message broker began redelivering dunning retry tasks because acknowledgment signals from worker processes were exceeding the timeout threshold.
* That afternoon: Sam alerted the engineering team about customers submitting urgent support tickets regarding multiple payment collection attempts appearing on their bank accounts.
* Shortly thereafter: I joined Tom and Lena on an incident call to inspect worker logs, where we identified that failed payment tasks were being re-queued while existing attempts were still executing against the gateway.
* Mid-afternoon: Priya joined the incident coordination to align updates for the support team and draft customer-facing explanations, while Marco was notified to monitor compliance with payment processor policies.
* Later that afternoon: Lena halted the consumer pods on Kubernetes to stop further task processing, preventing additional redundant transaction requests from reaching our external payment gateway.
* Late afternoon: Tom identified the missing idempotency check in the worker task handler, while I drafted a software patch to introduce a distributed lock on the subscription record and prevent simultaneous executions.
* Evening: We deployed the hotfix to our staging environment, validated that duplicate tasks were discarded, and pushed the build to production.
* Later that evening: Lena restarted the consumer workers with reduced batch concurrency, and Sam confirmed that support ticket volume had dropped back to normal levels.
* Night: We monitored queue metrics, worker thread health, and transaction logs, verifying that each account had only one active retry process running and that error rates remained stable.

## Expected behavior

Dunning retries should execute strictly according to our defined schedule without overlapping attempts or duplicate processing. The system must verify that no pending collection task exists before initiating a charge attempt. When an attempt fails, the worker must log the outcome and wait for the designated interval before attempting collection again. Only one task should process an account at any moment. See the rules below for the full collection schedule and retry policy.

- We retry failed charges on day 1, 3 and 7.

## Root cause

The failure originated from an interaction between elevated database latency and missing task-level locking in our background job pipeline. When Tom deployed the revised dunning consumer, the handler relied on the database to update task status flags upon job completion. However, during the afternoon database maintenance window, replication lag caused transactional writes to block for longer than expected.

Because our message broker operates with an acknowledgment timeout, tasks that took longer to persist were marked as unacknowledged by the broker. The broker promptly re-queued these tasks and delivered them to available worker nodes. Since the codebase lacked an external idempotency guard or distributed lock per customer account, another worker picked up the same payment retry task while the original worker was still waiting for the gateway response.

Separate workers subsequently submitted payment processing calls to the gateway for the same invoice. The gateway processed each request because each call carried a newly generated unique request token rather than one stable idempotency key derived from the invoice and attempt count. Consequently, customer cards experienced multiple authorization attempts in rapid sequence. Furthermore, when the original workers finally completed their database transactions, they overwrote state changes, causing confusing event histories in the internal billing console. In addition, our automated test suite had only exercised the dunning worker against a local mock database with instantaneous response times, masking the risk of acknowledgment timeouts under production load. Lena and Tom confirmed that the missing mutual exclusion check was the core architectural defect.

## Action items

* Aisha to enforce deterministic gateway idempotency keys derived from the invoice identifier so that the payment gateway rejects any duplicate call outright.
* Tom to add distributed locking using our caching cluster across dunning task consumers to guarantee that only one execution context can process an account at any given moment, and add integration tests covering database latency scenarios.
* Lena to configure monitoring alerts that trigger notifications whenever message broker redelivery rates or worker acknowledgment durations exceed baseline thresholds.
* Sam to provide support team members with updated guidance and response templates for handling customer inquiries regarding duplicate charge attempts.
* Priya to update the internal incident playbook for billing operations, clarifying protocol for pausing worker queues during payment gateway anomalies and defining escalation paths.
* Marco to complete a review of our incident log against payment network operating regulations and archive the documentation.
