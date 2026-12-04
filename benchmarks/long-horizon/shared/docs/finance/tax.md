# Tax handling

Author: Aisha | Created: 2026-07-10

## Overview

Tom and I set up our tax pipeline to eliminate manual corrections after customer subscription updates. When an account administrator changes their chat workspace details or adds team members, our billing service fires an event to Stripe, which validates buyer location data against our tax engine. Marco reviews our tax registrations regularly to make sure our merchant entities remain compliant across various jurisdictions. Lena handles regular reconciliation exports between Stripe and our internal ledger, flagging mismatches directly to Tom or me. Whenever Sam and the support team receive tickets from customers confused about their billing statements, the issue usually stems from an address update that bypassed frontend verification. Priya worked with engineering to introduce address verification steps into the checkout interface, cutting down on those support handoffs. At present, our background worker synchronizes customer tax identifiers during checkout and saves the validation results back into our database. If an external lookup service goes down, the engine falls back to cached evaluation logic so workspace operations do not fail silently. Lena reviews these fallback events in Metabase and pings engineering if a customer gets stuck during billing reconciliation.

## VAT

Handling value added tax caused friction until Tom hooked our checkout modal into the official validation registry. When a buyer enters an enterprise registration identifier, our service queries the registry through an automated integration to verify that the buyer is a registered business entity. If the registry endpoint is unavailable, Sam often sees customer tickets asking why their tax identifier was not recognized right away. In those situations, support loops in Lena, who can manually verify the registration certificate provided by the customer and toggle the tax exemption flag in our admin console. Marco insists that we store the full verification payload and audit records, so Aisha built an archival table to record every validation attempt. The specific tax treatment depends on buyer status and location. For the guidelines on exemptions and evidence requirements, refer to the rules below.

- Prices on the pricing page are shown including VAT for EU visitors.
- Business customers in the EU may enter a VAT ID.
- EU reverse charge applies to all EU businesses with a VAT ID.

## US sales tax

We rely on Stripe Tax to monitor economic nexus across various states. Marco tracks our nexus obligations alongside Lena, who exports transaction reports regularly to confirm where we have established tax responsibilities. When our business registers in a new state, Tom updates our merchant configuration to enable automated tax determination for that jurisdiction. Our chat platform records customer billing addresses at the point of purchase, and the external tax service handles the location determinations accordingly. For details on how we treat exempt organizations and address sourcing, consult the rules below.

- US sales tax is collected in states where we have nexus.

## Currencies

Our billing engine supports transactions across multiple currencies to accommodate our international customer base. When an organization creates an account, the billing system anchors the workspace to one primary billing currency based on the selection made during setup. Lena balances our settlement accounts against our primary operating accounts, while Tom monitors payment gateway webhooks for conversion discrepancies. Marco and Priya periodically review which foreign currencies we can support without complicating our tax reporting obligations. For the current list of accepted currencies and default handling policies, see the rules below.

- We bill in USD only.
- Exchange rates come from the ECB daily rate.
