# RFC-001: Pricing model for launch

Status: Accepted | Author: Priya | Created: 2026-05-15

## Summary

We need an agreed structure before launch for our tier setup across Pro and Business. Engineering needs clear logic for our database flags, and customer support needs documented procedures before launch day. Over recent sprint reviews, Aisha and Tom pointed out that our billing service cannot handle arbitrary exceptions, while Marco raised compliance concerns about subscription renewals and user agreements. Lena also reviewed our operational readiness and flagged that our payment gateway integration must stay maintainable without manual overrides. This document gathers input across product, legal, engineering, and operations so we can commit to a stable pattern, avoid manual intervention by Sam and the support team, and give engineering an unambiguous baseline for implementation.

## Background

When we started architecting our core messaging and collaboration product, our focus was entirely on real-time sync, websocket reliability, and team workspace isolation. Billing was temporarily handled through ad hoc configuration in our payment dashboard. We lacked formal consensus on how tier boundaries should behave in edge cases, which left everyone guessing during testing. However, as we prepare for general availability, relying on ad hoc setups creates severe operational risk.

Sam ran into trouble during our closed preview because customers asked about team adjustments and plan transitions, but support lacked a defined workflow. Sam had to ping Tom directly in internal channels to alter tenant records directly in the production database. Modifying production records by hand is dangerous, creates audit headaches for Lena, and will not scale once our signups accelerate.

Concurrently, Marco reviewed our draft master subscription agreement and pointed out that our product flows must align with legal expectations around term commitments, cancellation windows, and renewal notices. Without clear guardrails, our exposure grows. Meanwhile, Aisha completed a technical review of the billing sync engine and discovered that recurring background jobs frequently desynchronize when workspace owners modify their roster mid-cycle. Aisha and Tom pushed back on building custom corner cases into our service repository, arguing instead that we should standardize the billing lifecycle entirely through our core gateway connector.

Lena also audited our infrastructure and concluded that manual reconciliation between provider events and our internal database led to data drift during the beta test. We spent extensive sprint cycles untangling tenant states because our events were not idempotent and our team lacked a unified policy document. We therefore agreed during our recent cross-functional sync that product, engineering, legal, and operations must formalize the launch parameters. We cannot launch general availability until engineering has clean specifications to build against and support has clear operating runbooks.

## Proposal

We propose formalizing our pricing tiers around the standard Pro and Business offerings using our native payment provider integration. Under this proposal, Aisha and Tom will implement tenant state machines directly within our billing microservice, mapping workspace memberships to the external subscription object. This structure will remove the need for database hot-patching by engineering when tenant changes happen.

Marco has approved the contractual language for standard subscription cycles, auto-renewals, and terms of service acknowledgments during signup. Marco also confirmed that our terms will handle account ownership transfers cleanly without requiring manual contract amendments. Lena will configure our event handlers to process subscription updates automatically, ensuring that workspace status remains synchronized across our application database and billing provider. Lena will establish monitoring dashboards to catch payment gateway timeouts before they trigger customer complaints. Sam will prepare support macros and troubleshooting trees based on these defined states, allowing the customer support team to assist workspace administrators through the admin console without engineering escalations.

The engineering implementation will strictly follow the policy specifications determined by leadership. For complete transparency across our legal, operational, and customer service teams, the formal operating parameters are recorded directly in the documentation. The rules below govern these configurations and provide the exact values for our launch implementation.

- Pro is $12/user/month.
- Business costs $24 per seat per month.
- Paying yearly gets you two months free.

## Alternatives considered

During our planning sessions, we explored different alternative approaches before choosing this design.

One alternative was keeping our manual concierge approach through the initial launch period. In this model, Sam and the support team would manually handle upgrades, plan adjustments, and subscription changes through the admin portal, while Lena would periodically review billing logs. We rejected this approach because it creates an unsustainable burden on support. Sam noted that even a modest increase in signup volume would overwhelm support agents, while Tom pointed out that manual adjustments lead directly to database desynchronization.

Another option evaluated by Aisha was building a completely custom internal billing engine from scratch rather than relying on our payment platform capabilities. Under this design, our service would manage recurring schedules, transaction tracking, and subscription state machines natively in our primary database. Tom and Aisha conducted an architecture spike and advised strongly against this route. Maintaining a custom billing engine would divert significant engineering effort away from core messaging features, search infrastructure, and mobile app performance. It would also increase our compliance overhead, which Marco noted would require extensive legal review and external audits.

Finally, we considered implementing a usage-driven billing model tied to message volume or file storage rather than our current tier structure. Lena and Priya evaluated this option and decided against it. Message volume metrics fluctuate significantly, making costs unpredictable for workspace owners and prompting unnecessary billing tickets for Sam. Choosing predictable Pro and Business tiers offers clarity to customers and simplifies our launch architecture.

## Rollout

Implementation begins as soon as this document receives final approval from all team leads. Aisha and Tom will merge the subscription management branch into staging, running full integration checks against mock billing events. Lena will verify our event listeners and database migrations in our pre-production environment, ensuring telemetry and error alerts fire appropriately.

Once staging passes verification, Sam will lead internal walk-through sessions with customer support, training the team on admin tools, customer communication guidelines, and ticket resolution paths. Marco will perform a final review of the checkout copy and customer agreement flows embedded in the web onboarding flow. After all operational checklists are signed off, Lena will toggle the launch feature flag for production traffic. Engineering and support will maintain an active watch on error rates and incoming tickets during launch, with regular standups between Priya, Tom, and Sam to resolve any unexpected customer edge cases promptly.
