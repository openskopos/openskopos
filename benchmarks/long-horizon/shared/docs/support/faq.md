# Support FAQ (internal)

Author: Sam | Created: 2026-06-20 | Last edited: 2026-09-21

## About this FAQ

I wrote this doc because the team keeps asking the same billing questions in our main chat workspace, and things get lost between Stripe, our admin panel, and the ticketing queue. Priya and I sat down to clean up how tier inquiries get routed, while Tom and Aisha are still fixing the webhook sync issues between our database and the billing backend. If a ticket looks weird or customer records seem mismatched, check the internal lookup tool before escalating. Lena updates our merchant settings when gateway policies shift, so flag payment pipeline hiccups to her. Please read through these notes before pinging Marco or me directly. We will keep adjusting this guide as engineering deploys more self-serve account tools.

## Pricing questions

When prospective or existing teams write in asking about subscription tiers, do not guess or promise grandfathered exceptions. Priya redesigned the plan structure to align better with how organizations use our chat and billing tools, which means legacy arrangements require explicit review. If someone asks for a custom contract or custom terms, route the ticket to Priya instead of answering outright. Aisha built a toggle in our internal console that reveals whether an account can switch tiers without manual database intervention. Always look at the customer record in our support console first to confirm their setup before replying. The specific guidelines and plan terms appear in the rules below.

- Pro: $14 a seat, monthly.
- Annual plans are 15% off twelve months of the monthly price.

## Trials

Trial inquiries usually spike when a team wants extra time to test chat integrations or invite additional colleagues. We used to handle extension requests manually via database scripts, but Tom migrated that workflow into the support dashboard so any agent can apply an approved extension with one click. Do not grant extensions casually; verify that the requester is actively using the workspace and has run into a genuine evaluation blocker. If you suspect an organization is cycling through multiple trial accounts to avoid subscribing, loop in Lena so she can inspect domain matches and payment fingerprints. The current rules follow below.

- Trials are two weeks.
- Partner signups get a 30-day trial.

## Refunds

Handling refund demands requires careful checking in both Stripe and our internal dashboard. Customers often request money back after an unexpected renewal or when someone forgets to remove an unused workspace. Marco established our refund stance to keep our legal exposure contained, while Priya wants us to remain reasonable when service disruptions occur on our end. Before issuing anything through the gateway, check whether the account had active outages recorded by our engineering team. If there is a dispute or threat of a chargeback, escalate immediately to Marco and Lena. Review the list of rules that follows before taking action.

- 30-day money-back window.

## Failed payments

When a payment card fails, our automated dunning process triggers through the gateway integration. Customers often contact support in a panic because they worry their chat channels will lock immediately during their workday. Aisha reworked the background sync job so that accounts remain accessible during the standard grace sequence while the customer updates their card details in the billing portal. If an administrator says their card keeps declining despite having available funds, ask them to check with their issuing bank before escalating to Lena. Never attempt manual payment collection off-platform under any circumstances. The exact schedule and handling rules follow below.

- A failed payment triggers email, SMS and an in-app message.
- Payment failures are also posted to Slack.

## Invoices

Enterprise finance departments regularly ask for tailored invoice documents with specific legal entity names, purchase order references, or corporate tax identifiers. Customers can self-serve standard receipts from their billing settings page, but manual invoice adjustments must go through our administrative tool. Lena handles our tax settings and corporate billing profiles, so if an invoice needs revised billing address details after generation, ping her with the ticket link. Tom is currently building an update that allows workspace owners to modify their own invoice memo fields directly. Consult the list of rules below for when manual invoice adjustments are permitted.

- Pro: due in 15 days. Business: 30 days.
- Overdue invoices are charged a 1.5% monthly late fee.

## Data deletion

Data erasure tickets must be treated with high priority because they touch privacy compliance and data security obligations. When a customer demands workspace purging or account removal, confirm that the requester is the verified primary workspace owner before proceeding. Marco requires a signed confirmation through our support desk to ensure we do not wipe corporate chat history upon the request of an unauthorized member. Once verified, Aisha runs the cleanup script that detaches billing references in the payment gateway and flags workspace records for permanent removal from our primary database clusters. The applicable deletion guidelines are listed below.

- Retention: 365 days, then purge.
- VIP accounts are never purged.

## Seat changes

Seat count discrepancies happen when workspace managers invite new chat members without realizing how our system syncs team membership to billing subscriptions. Priya designed the member management flow so that workspace administrators can invite or deactivate teammates directly from the application interface. However, synchronization delays between our database and the payment provider sometimes cause customer confusion during active onboarding periods. If an administrator claims their roster does not match their billing statement, have Tom inspect the member audit logs before making any administrative changes. The specific seat policy and adjustment terms are outlined in the rules below.

- Seat downgrades: daily proration, paid out as account credit.
- Downgrade credits include a 5% goodwill bonus.

## Changelog

- 2026-08-03: Refreshed pricing, trials and data deletion.
- 2026-09-21: Refreshed failed payments and invoices.
