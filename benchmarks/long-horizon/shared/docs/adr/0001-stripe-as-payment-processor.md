# ADR 0001: Stripe as payment processor

Status: Accepted | Author: Tom | Created: 2026-05-05

## Context

Our team chat system requires a stable way to process customer payments for paid workspace plans without forcing our small team to maintain core cardholder vaults. Aisha and I spent time reviewing our application architecture against merchant integration options. Storing sensitive card information directly inside our primary database was rejected early because Marco emphasized the massive regulatory audit scope and compliance burden that would land on us. We simply do not have the engineering bandwidth to manage that level of security certification alone.

At the same time, Priya needs workspace administrators to manage their own subscription lifecycles, upgrade their tiers, and update their billing details through a direct self-service interface. Right now, customer requests are routed into support queues, which creates unnecessary backlog for Sam. Lena also noted that our operational workflows around ledger tracking and bank reconciliation are too fragmented across internal spreadsheets.

We evaluated building custom adapters against traditional bank processors versus integrating a unified software platform. Traditional merchant gateways required extensive custom code for recurring schedules, tokenization, customer portals, and webhooks. Stripe offers an established hosted checkout flow, customer portal components, and reliable webhook infrastructure that integrates directly into our existing backend services. Marco approved their standard data handling terms, Lena confirmed their reporting export features work with our accounting tools, and Priya confirmed that their hosted checkout meets our product design requirements. Based on our technical evaluations and operational discussions, we needed one central provider to manage recurring card transactions, card updates, and hosted payment interfaces.

## Decision

We will adopt Stripe as our exclusive payment processor across the company. Aisha and I will integrate their hosted checkout experience and billing customer portal into our workspace management console, avoiding custom card input forms inside our application code.

We will configure asynchronous webhooks to synchronize subscription state changes into our primary application database, using their official client library within our backend services. Each customer account in our system will map directly to one customer entity within their platform. Marco has approved their vendor contract terms, Lena will oversee administrative dashboard permissions, and Sam will handle frontline support inquiries directly through their administrative interface.

## Consequences

Choosing this path removes the requirement for our team to hold cardholder data, which keeps our audit obligations minimal and satisfies Marco. Handing off subscription maintenance to their hosted customer portal frees Sam from handling routine account requests, such as card updates and billing address modifications. Lena gains automated transaction exports and reporting tools that directly assist our operational bookkeeping.

However, this choice introduces an architectural dependency on one external vendor. If their platform experiences downtime, customers cannot start or alter subscriptions. Aisha and I must build idempotent webhook event processing to guarantee our local workspace records remain consistent even during network partitions or delayed event deliveries. We also need to build reliable fallback logic in our background workers so temporary vendor issues do not disrupt team chat functionality for our active users.

Lena and Sam will manage administrative dashboard permissions and review dispute alerts without engineering intervention. Priya will align self-service subscription flows with their platform capabilities. Overall, the reduction in operational maintenance and legal liability outweighs the vendor lock-in risk for our engineering group.
