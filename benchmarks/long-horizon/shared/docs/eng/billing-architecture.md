# Billing architecture

Author: Tom | Created: 2026-05-25

## Overview

Aisha and I started this document because our billing backend became tightly coupled with the team chat infrastructure over the past year. Lena brought up several operational incidents where database connection spikes caused chat delivery delays simply because background billing tasks shared the primary database pool. At the same time, Sam raised tickets from workspace owners who were locked out after account ownership transitions, which left support handling manual database fixes. Priya wants clear boundaries between chat team management and tier entitlements across Pro and Business without engineers having to ship custom database patches for every operational edge case. Marco also stepped in regarding customer contract retention and how audit trails get saved when team structures shift.

Our goal here is to isolate the billing domain into a dedicated internal service. The current monolithic approach makes it too easy for team membership changes to trigger payment lookups inside chat event handlers. Moving forward, the chat service will only publish workspace membership events to a message bus, and our billing worker will consume those events asynchronously. This keeps chat snappy even when the external payment gateway experiences latency or brief outages.

This architecture replaces the patchwork of cron jobs and direct database writes that grew organically as the company scaled. We need a system where Lena can monitor throughput independently, Sam can inspect workspace status from an internal dashboard without contacting an engineer, and Aisha and I can deploy billing updates without risking chat uptime. The design focuses on operational reliability, explicit event boundaries, and strict idempotency across all ledger entries. By separating these domains now, we allow Priya to adjust product packaging and let Marco verify compliance standards without forcing Aisha and me to rewrite core messaging pathways every time an organizational requirement shifts.

## Components

The architecture splits into several discrete services that communicate through internal network calls and message queues. Aisha took ownership of the gateway adapter and webhook ingress, while I focused on the internal event consumer and the billing state machine.

The ingress service receives raw notifications from our external payment gateway. It performs signature verification and immediately drops the payload onto an internal queue before returning an acknowledgement. We deliberately avoid doing any database lookups or customer account updates inside this request cycle. Marco reviewed the signature validation logic to ensure compliance with external audit standards. If the payment gateway sends duplicate notifications, our message bus handles deduplication using unique payload hashes before any downstream workers see the message.

The event consumer listens for changes from the chat platform, such as member additions, member removals, and workspace deactivations. Rather than writing directly to billing tables, the chat service emits structured events to RabbitMQ. The consumer reads these messages, validates the workspace identifier, and routes them to the state machine. Lena helped set up dedicated worker pools so that heavy chat activity cannot starve critical billing events.

The billing state machine serves as the central brain. It maintains the authoritative status of each workspace subscription, tracking whether an account is active, past due, or suspended. It interacts with the database using isolated transactions and emits domain events whenever an account status changes. If an account enters a suspended state, the state machine informs the chat platform to restrict access to workspace features according to Priya's tier specifications.

Finally, we provide an internal administration gateway for Sam and the support team. Historically, support agents had to contact engineering to resolve discrepancies or look up payment failures. The administration gateway exposes an internal API consumed by our backoffice portal. Support agents can view ledger histories, inspect recent webhook payloads, and trigger manual synchronization jobs without needing direct production database access. Lena configured role-based access controls for this gateway, ensuring support staff have visibility while preventing unauthorized record updates. System metrics and structured logging are embedded across each component so that Lena and on-call engineers can track queue depth, processing latency, and external gateway error responses from a unified Grafana dashboard.

## Data model

The billing database runs on an independent PostgreSQL cluster managed separately from the chat database. Aisha and I designed the schema around immutable records and explicit foreign keys to eliminate the orphaned records that previously troubled Sam and the support team.

The core entity is the customer record, which maps an organization in our chat product to an external gateway identifier. Each customer record links to one active subscription record at a time. The subscription record tracks the selected tier, either Pro or Business, along with the current lifecycle status. Instead of overwriting subscription state in place, transitions generate records in a subscription history table. This satisfies Marco's requirement for verifiable audit logs during contract disputes and compliance reviews.

Below subscriptions, we maintain workspace binding records. Because our chat platform supports multi-workspace organizations, the binding table maps individual chat workspaces to a parent billing customer. This decouples team chat settings from corporate billing ownership, addressing the issue Sam flagged where changing an administrative user severed the billing relationship.

Financial activity is recorded in an append-only ledger table. Every charge attempt, settlement, and balance adjustment creates an immutable ledger entry associated with a customer and an external transaction reference. We use an idempotency token column with a unique database constraint on this table. If a network blip causes the payment gateway or an internal worker to process an event repeatedly, the unique constraint rejects the duplicate write immediately.

Payment methods are stored purely as gateway tokens within a dedicated payment profile table; we never store raw card details in our database, which keeps our infrastructure scope minimal for Marco's compliance filings. Aisha added database triggers that record all schema mutations into an audit log table, giving Lena clear visibility when debugging data anomalies.

## Jobs

Background jobs handle reconciliation, maintenance, and delayed processing without blocking user-facing traffic. Lena configured our worker framework using Redis-backed queues, separating heavy reporting tasks from time-sensitive operational updates.

The primary background job is the ledger reconciliation worker. During quiet maintenance windows, this job queries the external payment gateway for transactions recorded during earlier settlement cycles and compares them against our internal ledger entries. If the worker discovers a discrepancy, such as a transaction that succeeded externally but failed to persist locally due to a network timeout, it flags the record and alerts the engineering team. Sam's team can see these flagged items in their backoffice dashboard before a customer even notices an issue.

Another essential background job is the membership reconciliation worker. Because network interruptions can occasionally drop chat membership events, this job performs a state comparison between chat workspace rosters and billing entitlement records. It runs during off-peak windows, scanning active workspaces and queueing corrective balance updates whenever divergence is found. Priya emphasized that this worker must run quietly without disrupting active chat sessions or altering user permissions abruptly.

We also run an invoice finalization worker and an account state evaluator. The account state evaluator checks for accounts with outstanding failed charges, advancing them through review stages toward suspension. Aisha implemented error recovery logic within the worker to prevent overwhelming external APIs during gateway degradations. Lena established alerting thresholds on queue age so that on-call engineers receive alerts if background jobs stall.

## Testing

Our testing strategy focuses on preventing regressions in payment states and ensuring that chat features remain resilient during billing outages. Aisha and I established a suite of automated unit tests, integration tests, and sandbox simulations that run on every pull request.

Unit tests validate state machine transitions and payload parsing. We mock external payment gateway responses to test edge cases, including malformed webhooks, unexpected currency codes, and out-of-order event delivery. Aisha wrote contract tests that verify our internal domain models match the specifications agreed upon with Priya and Marco.

Integration testing relies on containerized instances of PostgreSQL and Redis running inside our continuous integration pipeline. We use the local gateway mock CLI to execute end-to-end checkout and subscription change flows. These tests ensure that database constraints properly reject duplicate idempotency tokens and that workspace bindings update correctly when team ownership changes.

Lena built a staging environment that mirrors production topology, where we run synthetic event generators to test how the billing consumer behaves under heavy chat event floods. Sam assisted us by providing anonymized scenarios based on past support escalations, which we transformed into automated acceptance tests. Before any release reaches production, our deployment pipeline verifies that database migrations can roll forward and backward without service interruption.
