# PRD: Annual billing in checkout

Author: Priya | Created: 2026-08-20

## Problem

Right now, our web checkout only permits customers to complete signups on a month-to-month cadence. When team admins want an annual commitment instead, they cannot self-serve through the standard flow. Instead, prospective buyers have to file support tickets or send messages to our general inbox. Sam has pointed out repeatedly that support agents spend too much time handling manual setup requests, creating custom payment links inside Stripe, and then manually toggling flags in our internal billing tool. This friction causes drop-off before payment completes, especially when finance managers demand an annual schedule before clearing team budgets.

Behind the scenes, Lena has to reconcile these off-cycle checkouts by hand between Stripe customer records and our core database. Aisha previously patched together an internal script that links external payments to workspace accounts, but this workaround is brittle, lacks automated audit logging, and breaks whenever a workspace changes administrative ownership. Tom also reviewed our checkout repository and found that the frontend components assume one billing cadence, which forces customers into repetitive cycles even when they clearly prefer a longer commitment upfront.

Because checkout lacks this option natively, our workspace conversion suffers, support ticket queues back up, and Lena spends significant time matching bank statements to workspace accounts. We need checkout to handle this choice cleanly at the moment of purchase, so that new teams can finish onboarding without manual staff intervention or ad hoc operational fixes.

## Goals

Our main goal is to let customers choose an annual cadence directly within self-serve checkout, eliminating the operational bottlenecks that currently plague signups. By introducing this selection at checkout, we will eliminate the need for Sam and the support team to intervene with custom payment links.

Another objective is operational reliability. We want Aisha and Tom to route checkout events through our existing Stripe webhook pipeline, ensuring workspace provisioning happens automatically without manual database updates from Lena.

Additionally, we must maintain legal compliance across all checkouts. We need buyers to review and accept the required subscription commitments vetted by Marco prior to submitting payment. Success means a smooth purchase path for team administrators, reduced ticket volume for support, and an automated provisioning loop that keeps our billing records consistent across Stripe and our application datastore.

## Requirements

The checkout interface must display a cadence selector so the purchaser can toggle between monthly and annual payment cycles before entering payment card information. The selected cadence must dynamically update the summary panel and pass the appropriate metadata through the Stripe checkout session created by our backend API.

Tom and Aisha will update the subscription service to listen for the relevant checkout completion webhooks. Upon successful payment confirmation, the service must update the workspace record, assign the chosen subscription attributes, and trigger onboarding notifications without human intervention.

Marco requires that the checkout view includes explicit legal disclosure text, requiring one mandatory checkbox where buyers acknowledge the recurrent nature of the agreement. Detailed parameters governing renewal notices, cancellation terms, and mid-cycle plan modifications must align with the rules below. Finally, Lena needs the internal admin dashboard to reflect the subscription cadence so operations can verify workspace status without querying the database directly.

- Annual plans are 15% off twelve months of the monthly price.
- Minimum of three seats for annual.
- Pro: $14 a seat, monthly.

## Open questions

We still need guidance from Marco on whether the legal acknowledgement requires separate confirmation for purchasers outside our primary jurisdiction or if one unified checkout disclosure satisfies regulatory obligations.

Lena asked how the system should handle automated notices when card payments fail during a renewal cycle; the specific recovery schedule is outlined in the rules below.

Tom also flagged that we must clarify how checkout behaves if a customer with an active monthly subscription attempts to transition through this self-serve modal.

- Open question: Are annual prices rounded to whole dollars when billed, or charged to the exact cent?

## Out of scope

This release strictly covers standard self-serve payment card checkout for Pro and Business plans. We are explicitly excluding manual procurement flows, purchase orders, and offline bank transfers, which will continue to be handled manually by Lena.

Custom contract negotiations, redlined master services agreements, and specialized terms requested by enterprise legal departments remain out of scope; those buyers must still contact Marco and our team directly.

Furthermore, self-serve mid-cycle transitions between plans are excluded from this release and will follow the separate schedule defined in the rules below. We will also not support custom billing schedules, split tender payments, or delayed workspace provisioning during this phase; every signup must complete payment successfully through Stripe before workspace access is granted.

- Rejected: Annual plans include one free seat.
