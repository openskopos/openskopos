# Billing 101 for new engineers

Author: Lena | Created: 2026-06-26 | Last edited: 2026-07-06

## Welcome

Welcome to the team. I put this guide together because billing touches every part of our chat infrastructure, and when something snaps, Sam gets buried under customer support tickets while Marco worries about regulatory headaches. Our chat service relies on subscription status checks before letting a workspace connect to message brokers, so an unhandled webhook or an awkward database lock can disrupt communications for an entire office.

Tom and Aisha built most of our sync jobs and webhook listeners, so lean on them for architecture walk-throughs and pull request reviews. Priya sets the product direction and priorities for account tiers, so any request to change user access behavior should run past her before you write code. Marco reviews our terms and privacy commitments, while my role in ops is keeping our payment infrastructure running smoothly and making sure our logs match what the gateway reports.

Billing code moves slower than the rest of the product because mistakes mean real money and messy reconciliation. Take your time, test against sandbox endpoints, and ask questions early. Whenever you touch subscription logic, assume a network call will fail midway through and design your handler to recover cleanly without leaving orphaned records.

## Plans and prices

We offer Pro and Business plans for our chat product. Priya owns feature packaging and decides which collaboration capabilities sit behind each subscription level, while Tom maintains the catalog sync scripts that push updates out to our payment gateway. In the past, someone changed a plan identifier directly in the gateway dashboard without updating our database schema, which caused workspace upgrades to fail silently until Sam noticed customer complaints. Because of that incident, all catalog changes now require a migration reviewed by Aisha and signed off by Priya. Never edit plan names or identifiers manually in production. Marco also insists that our terms match the checkout copy verbatim, so whenever Priya adjusts a plan definition, legal has to review the checkout screen copy before deployment. The current rules and details for each plan are listed below.

- Pro: $14 a seat, monthly.
- Business costs $24 per seat per month.
- Paying yearly gets you two months free.

## Trials

New workspaces start on an evaluation period so teams can test chat rooms and admin controls before purchasing. Aisha designed the background worker that checks workspace evaluation state and flips accounts to a restricted mode when the evaluation concludes. Sam frequently receives customer inquiries asking for more evaluation time; support handles these by toggling a flag in the internal admin console after checking with Priya. Do not automate custom extension logic or bypass the background worker without consulting Aisha, as state mismatches can lock a workspace out of its message archives. The specific rules governing workspace evaluations are detailed below.

- The free trial lasts 14 days.
- Trial reminder: 3 days before the end.

## When a payment fails

When a subscription charge cannot be processed, our payment gateway fires a webhook to our ingest service. Tom wrote the handler that receives this event, validates the signature, and updates the workspace billing state. Instead of immediately severing access to chat channels, the application enters an unsettled state where team members see a persistent warning banner prompting administrators to update payment details. Sam monitors incoming tickets from administrators experiencing card declines, while my ops alerts fire if failed webhooks pile up in the dead-letter queue. Marco requires clear written notice before any workspace experiences service degradation, which is why our notification worker sends automated notices to the registered account owner. If card updates continue to fail through the gateway, workspace access is eventually suspended by our cleanup script. See the list of failure handling rules that follows.

- We retry failed charges on day 1, 3 and 7.
- Dunning mail is sent at 08:00 customer time.
- A failed payment triggers email, SMS and an in-app message.

## Refunds

Sam and the support team process refund requests through our internal admin portal, which communicates directly with the payment processor via authenticated API requests. Marco established our refund guidelines to maintain consistent treatment across all customer accounts and keep our merchant standing healthy. Engineers should never issue manual adjustments directly from the payment processor dashboard; all actions must flow through our internal tool so audit logs record the responsible staff member and the customer ticket reference. Lena reviews gateway activity regularly to ensure ledger entries reconcile with our internal database logs. The established refund rules appear below.

- Full refund within 30 days of payment; nothing after that.

## Invoices

Business customers often require formal invoice documents rather than simple payment receipts for their accounts payable departments. Our system generates invoice records automatically through the gateway, and Aisha wrote the microservice that compiles these details into downloadable documents with our corporate tax identifiers. Marco reviews the invoice templates to ensure compliance with merchant regulations and tax requirements. Sam helps administrators change their billing email addresses or add purchase order references when requested through support tickets. If an invoice generation job fails, an alert routes to the engineering on-call channel for prompt intervention. The active invoice rules are below.

- All invoices are due in 30 days.

## Data retention

Retaining customer financial history is governed by strict legal standards, whereas chat logs and attachments follow separate lifecycle policies managed by Priya and Marco. Aisha maintains the database pruning jobs that sweep expired session tokens and temporary checkout data, but transaction records, receipt snapshots, and invoice tables are protected from deletion scripts. Marco insists that all ledger artifacts remain accessible for audit purposes even if a workspace owner deletes their team account. Ops maintains read-only database replicas specifically to support financial audits without putting load on our primary production database cluster. The precise retention rules are documented below.

- Customer data is deleted after one year (365 days).
- Active customer: someone who paid in the last 30 days.

## Where things live

Finding your way around our billing stack can feel confusing because pieces are split between application code and external vendor consoles. Our core application repository holds the workspace billing state machine, subscription middleware, and webhook handlers. Aisha maintains the webhook parser under the services directory, where incoming gateway payloads are validated against cryptographic secrets before triggering database transactions.

For customer support operations, Sam and the front-line team use our internal admin portal. That portal talks to our primary relational database and lets authorized staff inspect subscription flags, change primary contacts, or trigger credential resets. You can run the admin portal locally using our standard development containers, connecting against sandbox fixtures rather than live accounts.

The external payment processor dashboard contains customer tokens, transaction histories, and active subscription schedules. Access to production processor credentials is restricted; Lena manages provisioning through our access management vault, while engineers use shared sandbox keys during development. Never paste real customer tokens or gateway responses into common messaging rooms.

For observability, Tom set up our monitoring dashboards to track webhook latency, failed signature counts, and checkout event rates. If you suspect an event dropped, check the dead-letter topic in our event bus, then inspect the ingestion logs. Ops keeps an architectural diagram in our engineering documentation repository that maps payment endpoints from the front-end checkout form down to our backing database tables. If you need sandbox test credentials or access to development accounts, check the onboarding checklist in that repository or reach out directly to Aisha.

## Changelog

- 2026-07-06: Updated prices.
