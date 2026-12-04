# Dunning service design

Author: Aisha | Created: 2026-06-09

## Overview

Tom and I are finally pulling our payment retry workflow out of the legacy background worker into a dedicated dunning service. The existing setup grew organically out of background tasks that periodically polled Stripe webhooks, which caused issues whenever webhook delivery lagged or when database worker pools exhausted their connections. Lena flagged that the recurring contention on our main database cluster during collection sweeps was hurting real-time chat delivery.

From the product side, Priya wants cleaner handling before a customer workspace transitions into a restricted state, giving team owners adequate notice instead of dropping them straight into an unusable view. Sam has spent a lot of time in the support queue fielding tickets from confused team administrators who found their teams locked out without understanding why their card charges failed. Marco also reviewed the flow to ensure our notification intervals satisfy contract obligations around notice before suspension.

The new service will run as an isolated worker application consuming payment failure events from Kafka. It tracks workspace states through an internal state machine rather than relying on Stripe metadata tags. This decouples our billing states from external gateway timing, prevents race conditions when cards get updated during processing, and lets us manage messaging and access downgrades systematically. We also want to stop storing transient billing flags directly on user records. Keeping billing state isolated in this new service avoids write locks across our main account directory, giving Lena cleaner operational boundaries and letting Tom test failure scenarios in staging without touching core chat infrastructure.

## Schedule

Retry scheduling will move away from random cron intervals toward deterministic queue executions managed by our background task runner. When a payment attempt fails, the worker registers an entry in the retry queue according to the cadence agreed upon by Priya and Marco. Tom set up dedicated Redis queues so that dunning evaluation does not compete with real-time chat operations or customer exports. If a card update event arrives while an attempt is pending, the runner drops the scheduled entry and initiates an immediate verification instead. Lena asked us to stagger worker execution across availability zones to avoid synchronized load spikes against the payment gateway. The current rules are below.

- Retry schedule: D+1, D+3, D+7.

## Email timing

Sam worked with Priya to standardize customer messaging sent during card failure sequences, replacing our old transactional messages with copy managed through our customer communication pipeline. Instead of firing messages on every gateway hiccup, the system groups notification events so workspace administrators receive warnings without getting overwhelmed by redundant notices. Marco approved the specific wording for warnings preceding access changes to ensure regulatory requirements are satisfied. The service dispatches delivery jobs through our worker pool based on workspace state changes. This prevents customers from receiving repeated alerts when automated retries occur in close succession. See the list that follows for the timing specification.

- Dunning emails go out at 8am local time.

## Failure handling

When an upstream payment gateway rejects a transaction, the dunning service must distinguish between transient network issues, soft payment declines, and definitive hard rejections. In the past, any failure triggered the exact same code path, which sometimes left accounts hanging in limbo or prematurely severed team access.

Under the new design, gateway timeouts and internal service errors trigger automated retries through our message broker using exponential backoff with jitter. If Stripe returns a hard decline, such as a stolen card or an invalid account, the service bypasses the normal retry cycle and immediately transitions the workspace into an action-required state, alerting the account owner that a new card must be submitted.

For soft declines, the workspace remains active while the scheduler steps through the configured retry progression. If all attempts exhaust without a successful charge, the system shifts the workspace into a read-only state. Priya and Sam requested that team members retain the ability to search and view past conversation history, but message posting, file uploads, and team member invitations become locked.

Lena asked for a circuit breaker on our outbound gateway calls. If the gateway starts returning high error rates, dunning sweeps pause automatically to avoid locking out customers due to vendor downtime. Once the gateway stabilizes, Lena or Tom can resume the queue manually. When a customer updates their billing profile, the billing portal emits a Kafka message that prompts the dunning service to re-attempt collection immediately. If that attempt clears, the service lifts all workspace restrictions, restores standard chat functionality, and updates the local state cache. Marco confirmed that preserving historical records during read-only status satisfies our terms of service while preventing unpaid resource usage.

## Monitoring

Lena and Tom configured observability for the dunning engine using our standard Prometheus metrics exported to Grafana dashboards. The service reports counters for total failed attempts, successful card recoveries, workspace transitions into read-only mode, and unrecoverable drop-offs. We track consumer lag on the Kafka payment event topic to ensure dunning processing does not fall behind real-time billing activity.

Alerts notify on-call engineers through PagerDuty if the worker error rate exceeds our baseline or if queue processing latency spikes unexpectedly. Lena also introduced a dead-letter queue for malformed webhook payloads or unhandled database exceptions, triggering alerts whenever an item lands there so engineering can intervene before an account ends up stuck.

Sam has access to an internal administrative panel that displays the exact dunning state for any workspace. This allows the support team to see past payment attempts, scheduled retries, and customer message logs without having to pull engineering into everyday troubleshooting. Priya requested a summary report on overall recovery trends, which Lena feeds into our data warehouse via an automated extract. If system anomalies occur, the team can freeze automated dunning across the cluster with one feature flag.
