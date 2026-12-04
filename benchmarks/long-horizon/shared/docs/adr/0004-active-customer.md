# ADR 0004: Definition of an active customer

Status: Accepted | Author: Tom | Created: 2026-05-29

## Context

Priya pulled our monthly reporting out of the warehouse last week and noticed that our account counts did not match the dashboard Lena uses in operations. When Aisha investigated the disparity, she found that the billing system, the chat infrastructure, and the customer data platform each rely on a separate query to determine whether an account is active.

This drift causes daily friction. Sam has had support tickets routed incorrectly because the help desk software marked a workspace as dormant while team members were actively chatting inside channels. Marco also stepped in during contract reviews to warn us that our terms require a single definition across all systems for audit purposes. Right now, one system looks at recent logins, another checks token activity, and the billing worker simply checks whether a recurring charge succeeded.

We cannot continue patching individual cron jobs whenever a discrepancy surfaces. Aisha and I spent time tracing how events move from our message bus into the billing database, and it is clear we need a shared contract. If product, legal, support, and operations do not share one baseline, we will keep wasting engineering time debugging ghost accounts.

## Decision

We are establishing a unified definition of an active customer across the chat platform, the billing engine, and internal reporting tools. Aisha will implement this logic inside our shared core library, which the analytics pipeline and backend workers will consume directly. The specific criteria and thresholds adopted across engineering, product, and legal are detailed in the rules below.

- Active customer: someone who paid in the last 30 days.

## Consequences

Aisha will package the logic into a shared module and publish it for backend services. This requires refactoring the worker jobs that evaluate workspace state and updating the background tasks that flag accounts for deactivation. I will oversee the schema migration on the primary database, ensuring that existing records receive the updated status flag without interrupting user traffic during deployment.

Lena will need to rewrite several internal dashboards and update monitoring alerts so ops monitors the exact same customer status as product. For Sam, this will resolve the ticket routing inconsistencies in the support desk, since customer profile synchronization will now reflect real usage instead of stale payment records.

On the compliance side, Marco confirmed this satisfies our audit requirements by eliminating conflicting workspace classifications between internal logs and customer-facing interfaces. We do anticipate a temporary spike in database write volume while we backfill historical customer records across the platform. However, consolidating this logic into one place eliminates duplicate sync jobs, reduces maintenance overhead for engineering, and prevents future disagreements over customer engagement metrics across departments.
