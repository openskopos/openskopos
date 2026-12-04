# ADR 0005: Dunning as scheduled jobs

Status: Accepted | Author: Aisha | Created: 2026-06-03

## Context

Tom and Aisha spent the previous sprint reviewing how payment recovery operates when an attempted charge fails. Right now, incoming payment vendor failure events trigger immediate synchronous updates inside our event listener. When the payment gateway experiences transient network blips or delivers out-of-order payloads, our database records lock up, creating drift between our local database state and the payment gateway console. Sam noted that the support team receives continuous inquiries from confused workspace administrators who find their workspaces restricted while recovery attempts are ongoing. Lena also identified that connection pool exhaustion happens whenever a cluster of subscription renewals fails concurrently on our production cluster.

Priya wants a predictable lifecycle where workspace administrators receive formal notices and clear grace intervals without losing team collaboration capabilities unexpectedly. Marco reviewed our master subscription terms to make sure our involuntary churn procedures align with standard contract commitments regarding service suspension. Our present reliance on immediate event processing leaves no robust audit trail when customer success asks why an account was restricted. Migrating dunning logic out of real-time event listeners will restore system stability. The operational parameters and retry sequences are detailed in the rules below.

- We retry failed charges on day 1, 3 and 7.

## Decision

We will transition all dunning operations to scheduled jobs executed by our background worker fleet rather than executing synchronous state mutations during incoming gateway callbacks. Gateway event listeners will now only persist the raw event into an audit log table and set a flag on the customer account record. A scheduled worker will periodically query for accounts carrying this flag and advance them through our billing state machine.

Tom will implement the scheduled worker logic and guarantee idempotency through database row locks so concurrent worker threads cannot mutate the same account simultaneously. Lena will isolate these recurring jobs on a separate background worker tier to prevent recurring recovery tasks from consuming web server capacity. Aisha will connect the state machine transitions to our message broker so downstream internal services handle account restrictions asynchronously.

## Consequences

Decoupling workspace status changes from external gateway latency ensures that transient gateway errors do not impact core chat platform availability. By managing dunning through a recurring worker, Lena and the operations team obtain complete visibility through our central dashboard, making it straightforward to inspect pending jobs and re-run stalled tasks without manual database scripts.

Sam and the support team will have access to an unambiguous event history for every customer, allowing them to explain why a workspace status shifted without parsing unstructured application logs. When an administrator contacts support, our team can reference one clear timeline in our administrative portal.

Priya gets dependable state progression across customer workspaces, avoiding unexpected lockouts triggered by dropped gateway events. The trade-off is additional background queue architecture that Tom and Aisha must maintain, along with alerting if worker heartbeats fail. We also introduce a slight delay between when a charge fails at the gateway and when the account status updates locally, because state transitions wait for the next scheduled job run. However, the reliability improvements justify this latency.
