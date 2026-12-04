# RFC-010: Late fees on overdue invoices

Status: Proposed | Author: Sam | Created: 2026-07-10

## Summary

Priya asked for an RFC after our weekly sync about unpaid balances lingering in Stripe. Right now, support handles overdue accounts manually when Lena flags them during our month-end audit. Sam drafted this document to establish an automated approach within our billing engine instead of relying on manual outreach. Marco reviewed the terms for customer contracts, while Tom and Aisha looked at how our background jobs would handle billing adjustments. The intention is to introduce a standardized mechanism that applies when balances remain unsettled past their due point, shifting work out of support tickets and into the core application. This will give our team an agreed operational path forward and prevent customer accounts from remaining indefinitely active without payment. The operational details and thresholds are defined in the rules below.

- Overdue invoices are charged a 1.5% monthly late fee.

## Motivation

Over the past months, Lena has spent considerable time during our reconciliation cycle tracking down accounts that have stopped paying. When an account goes past its due marker, our existing setup simply leaves the balance open in Stripe while the customer continues using the team chat workspace without disruption. This creates an awkward dynamic for support. Customers often reach out only after their service gets interrupted, and by then the billing thread is cold, leading to drawn-out ticket exchanges where support agents have to chase finance contacts who do not log into the product.

Priya noted that our current process depends entirely on manual intervention. Lena has to run queries against Postgres, export a spreadsheet, and ping individual team leads. Meanwhile, Sam’s team gets stuck serving as ad-hoc collectors instead of helping customers resolve workspace setup problems or configure their chat integrations. When support handles these conversations without a clear framework, negotiations become arbitrary and inconsistent.

Marco also pointed out that our customer agreements already contain language allowing us to take action on delinquent accounts, but our product has no automated way to follow through on that agreement. Without an automated mechanism in place, customers have little urgency to clear their outstanding items, and our team shoulders the operational overhead. Introducing structured handling inside our billing pipeline will bring consistency across all accounts, reduce manual spreadsheet tracking for Lena, and give support a predictable baseline so we no longer negotiate settlements on one custom thread after another.

## Implementation

Tom and Aisha will lead the engineering changes in the billing worker service. The plan is to create a recurring background job that inspects open invoices synchronized from Stripe. When an unsettled invoice crosses the defined threshold, the worker will generate an adjustment line item and attach it to the pending customer balance. Aisha will extend the database schema in Postgres to record when an account has an active balance adjustment, ensuring the job remains idempotent if Stripe webhooks fire repeatedly.

Tom will update our internal admin console so support and operations can view the status of overdue accounts. Lena needs visibility into which workspaces have received an adjustment, along with an audit log showing when the billing worker took action. For support, Sam requested a manual override switch in the admin tool. If an account manager or Marco grants an exception, an agent can pause the automated action with one click, leaving an internal note explaining the reason. Tom will also ensure that our workspace banners display a notice directing the workspace owner to update their payment method in the billing portal before further service restrictions occur.

## Communication

Before turning on the background worker, we need clear messaging across our touchpoints. Marco will draft updated billing notice language to ensure our outreach matches our customer contracts. Sam will update the Zendesk macro library so support agents have standardized responses ready when customers ask about adjustments on their invoices. Instead of debating the policy on individual calls, agents will direct customers to the billing portal to settle their balance.

Lena will coordinate with Priya to send an advance announcement to primary billing contacts across active accounts, explaining that our billing system will now automate overdue balance procedures. Within the product, workspace owners with unpaid items will see a persistent warning banner inside their workspace settings. If an invoice remains unsettled, the system will deliver automated reminders directly to the billing address on file. Support will handle escalations through one unified Zendesk queue to keep track of common customer questions.
