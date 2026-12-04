# Notifications service

Author: Lena | Created: 2026-07-16

## Overview

Right now our billing pipeline relies on scattered calls across background workers to alert account owners about account state changes, expired cards, and subscription events. Aisha and Tom have spent too much time chasing race conditions where one subscription update triggers repeated dispatches or completely drops an event whenever our primary relational database handles schema migrations. Sam keeps escalating customer confusion because workspace admins show up in our support queue wondering why their access lapsed without warning.

Priya asked us to pull all dispatching logic out of the core application code and isolate it inside a dedicated internal service. Under this plan, the billing engine will emit state events to our message broker, and this notification worker will consume those events, evaluate recipient targets, and handle the dispatch cycle. Marco also checked in on audit requirements; we need clear tracking of message deliveries for compliance without persisting raw payment tokens or unnecessary personal details in the notification database.

From an ops perspective, this separation lets us monitor delivery throughput in our dashboards and manage worker pools independently from customer-facing web traffic. Tom already set up the initial repository, while Aisha is finishing the message schema. My priority here is establishing how we handle routing, template compilation, and failure backoffs so we can deploy to staging soon without breaking Sam's team or causing a flood of false alerts.

## Channels

Our routing logic determines which transport routes an outgoing message based on the event category, user preferences, and workspace configuration. Priya and Marco flagged that certain compliance notices must land directly in specific destinations regardless of what an individual team admin toggles off, while operational updates can follow standard team-wide delivery paths. Aisha built the dispatcher interface so we can swap underlying delivery vendors without rewriting core event listeners. We maintain separate adapters for each vendor, with health checks pinging endpoints regularly to prevent queue stalls when external provider networks experience degradations. The active routing constraints and destination priorities are documented in the rules below.

- Failed payment: email + SMS + in-app.
- Proposed by Sam: Failed payments are also notified in Slack.

## Reminders

Sam frequently reminds us that customer churn often traces back to surprises during renewal cycles, which makes pre-renewal alerts critical for customer success. We run a scheduled collector job that sweeps active subscriptions, compares current account timestamps against upcoming renewal milestones, and enqueues reminder intents. Tom structured the collector to run in batches using cursor pagination across the database replica to avoid locks on live workspace records. Once an intent is generated, the notification worker verifies that no repeated reminder was processed for the exact same billing cycle before assembling the payload. The specific schedule and cadence appear in the rules below.

- Trial reminder: 3 days before the end.

## Templates

Template management has historically been painful because copy changes required full application deployments. Aisha moved our raw markup files into an isolated directory structure within the notification service repository, rendered through a standard template compiler. Priya and Sam now own the copy review process directly. Whenever product copy changes, Sam reviews the drafts to ensure customer instructions match our current dashboard navigation, while Marco ensures required legal language, company identity, and unsubscribe clauses stay intact in the base layout.

We divide templates into shared wrappers and event-specific partials. The shared wrapper contains brand assets, header styling, and the mandatory compliance footer managed by Marco. The inner partials inject dynamic context such as workspace names, seat adjustments, or past-due notices. Tom built a validation script that runs during continuous integration, ensuring that required data variables exist in the mock payload before any branch merges. If an engineer adds a variable to a template without defining a fallback or updating the schema contract, the build fails immediately.

Rendering occurs inside the worker process just prior to dispatch, caching compiled abstractions in memory. We deliberately avoid storing fully rendered markup in the database; instead, we store the template identifier, the git commit hash, and the metadata payload. This design keeps our storage footprint lean while allowing Sam to inspect exactly what text was generated if an account owner submits a support ticket questioning an alert.

## Retries

Transient outages from external delivery vendors and network timeouts represent the bulk of our delivery exceptions. Aisha implemented an exponential backoff policy managed directly through our message broker delay queues. When an external transport returns a connection timeout or a temporary server error, the worker catches the exception, increments an attempt counter in the message header, and schedules the message into a delayed exchange.

Hard failures, such as malformed recipient addresses or rejected authentication tokens, bypass the backoff pipeline entirely. Tom configured the service to drop those messages immediately into a dead letter queue while logging an error event. Sam's support team has read-only access to view dead letter records, which helps them explain to workspace owners why delivery stopped for specific team members without having to page an engineer.

Ops tracks queue depth and error rates through our monitoring dashboards. If the dead letter queue experiences a sudden spike, Lena receives a page to verify whether an external provider is suffering a widespread outage. Once an incident resolves, our operational tooling allows us to replay messages from the dead letter queue back into the active processing stream with one command, ensuring no customer notification gets lost permanently during external vendor downtime.
