# RFC-012: Quarterly billing

Status: Accepted | Author: Priya | Created: 2026-10-02

## Summary

Priya is writing this document to outline the changes we need in our subscription setup. Lena noticed during operational reviews that our current cadences force customers into awkward procurement cycles. Tom and Aisha looked at the database models and found that extending our subscription options requires adjustments across Stripe webhooks and our internal billing worker. Marco reviewed the terms to ensure our commitments align with standard commercial contracts, while Sam gathered feedback from support tickets about customer friction. The team agreed we should introduce this new cadence option alongside our existing cycles. The rules below outline the specific policy details.

- Quarterly billing (period 'quarterly'): three months at the monthly price, no discount.

## Who asked

Sam flagged this issue after going through customer tickets in Zendesk. Several operations managers and finance leads at expanding accounts reached out explaining that their internal budget cycles do not map neatly to how our system bills today. Lena pulled Metabase extracts and confirmed that many teams repeatedly ask their internal account owners for tailored invoice schedules, which creates substantial manual overhead for our team.

Tom and Aisha set up an internal review with Sam to walk through these specific customer messages. One recurring theme was procurement department friction: customer procurement departments operate on fixed review cadences and prefer a schedule that aligns directly with those internal milestones. Marco also weighed in because some prospective buyers hesitated during contract review, noting that our standard contract cadence required special legal riders. Marco had to draft custom addenda just to satisfy their internal audit requirements, which slowed down sales cycles considerably.

Priya discussed this with Lena during our regular product operations sync. We realized that handling these one-off requests through manual intervention in Stripe was becoming completely unsustainable for Lena. Support spent far too much time adjusting account records by hand, and Lena had to reconcile those exceptions during routine financial closes. Introducing an additional cadence natively into our customer settings will remove this friction. It gives customers the predictability their finance departments demand while ensuring our background workers handle recurring subscriptions cleanly without manual patches from engineering.

## Invoices and renewals

Lena and Aisha mapped out how our recurring subscription scheduler must interact with Stripe. Currently, when an account reaches its renewal milestone, our billing service fires an event that generates an invoice and triggers a payment attempt. With an additional cycle introduced into the application, Tom pointed out that our webhook listeners must handle state transitions carefully so we do not generate duplicate invoice objects or interrupt active chat workspaces during off-peak sync jobs.

Sam requested that customer administrators receive an automated notification before renewal occurs, giving account owners an opportunity to review their workspace member roster and update payment details ahead of time. Marco wants the notification text to explicitly state recurring terms to keep our commercial agreements consistent. Lena noted that failed charges should route directly into our standard payment recovery workflow, where Stripe automatically retries the payment method on file while our service marks the workspace in a pending state rather than immediately revoking team communication tools.

Aisha will modify the subscription event consumer in our core backend service. When a renewal payment succeeds, the service updates the workspace expiration timestamp in Postgres and emits an audit event. If a payment fails across the standard retry cycle, the subscription shifts into a past-due status, prompting an update banner designed by Priya so workspace owners can resolve billing discrepancies.

Tom reviewed our logging infrastructure and emphasized that every invoice generation event must write directly to our ledger database for compliance. Lena will review these records during regular operations audits to ensure our external payment gateway and our internal database records remain completely synchronized. Marco confirmed that keeping the renewal logic unified across all self-serve options prevents legal ambiguity, while Sam confirmed this automation eliminates support intervention.

## Migration

Lena and Tom reviewed how existing accounts can switch into this new billing cadence without creating database discrepancies. When a customer decides to switch cadences within their workspace billing portal, our frontend will submit a change request to the billing API. Aisha is writing a dedicated migration service that applies this change at the end of the customer’s active billing period so their current cycle finishes cleanly.

Marco confirmed that changing cadences requires an updated agreement acceptance checkbox in the UI, which Priya will incorporate into the settings redesign. Sam raised concerns about workspace owners accidentally triggering a cadence shift mid-period. To address this, the modal will clearly explain that the change takes effect at the subsequent renewal cycle, preventing any premature billing events.

For teams that Lena previously transitioned via manual database updates, Tom will run a one-time reconciliation script against Postgres. This script matches active Stripe subscription identifiers with our internal records, ensuring legacy manual overrides transition cleanly into our automated pipeline. Lena will verify the output in Metabase before we deploy the update, ensuring that every migrated account renews through our standard system without requiring ongoing manual monitoring from engineering or support.
