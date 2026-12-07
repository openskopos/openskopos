# Billing service: design and decisions

Last updated 2026-10-01. This is the living design doc of the billing team. Priya (product) decides pricing, trials, plans, seats, refunds, invoices and dunning. Marco (legal) decides retention, privacy, security and notifications. Sam (support) brings proposals. When something changes, add an update under the entry or in the changelog at the end.

## Terms

- active customer: A customer who paid within the last 30 days. (Priya, 2026-05-28)
  - Update 2026-08-12 (Priya): active customer now means: A customer who paid within the last 60 days. Why: Annual customers looked inactive under 30 days.

## Pricing

This part covers how our product catalog maps to customer subscriptions and how product changes affect our active catalog. Lena and Priya own this setup directly, while Marco reviews any terms tied to our service agreements. Tom implemented our internal catalog sync job, which updates the database whenever we change a product definition in our billing provider. Watch out for orphaned catalog identifiers during deploys. When an engineer pushes an updated plan key without coordinating with Lena, customers can hit checkout errors or get stuck between checkouts. If we ever modify an existing entry, Tom needs to check that our background sync finished before Lena updates the admin console for the sales team. Lena also audits currency mapping.

- A Business seat costs $24 per month. (Priya, 2026-05-04.) Why: Twice Pro, matching the feature gap.
- Proposal from Sam (2026-05-05): Early customers can buy a lifetime deal.
  - Rejected by Priya (2026-05-22): Lifetime deals hurt revenue later.
- An annual plan costs 10 times the monthly price (two months free). (Priya, 2026-05-14.) Why: Standard annual incentive. (changed later, see below)
- A Pro seat costs $12 per month. (Priya, 2026-05-14.) Why: Launch price, to be checked against the first cohort. (changed later, see below)
- Proposal from Sam (2026-06-02): Annual plans include one free seat.
  - Rejected by Priya (2026-06-12): The annual discount is the incentive; no stacking.
- ~~Existing customers keep their price for 6 months after a price change. (Priya, 2026-06-12.) Why: Simpler to support.~~
- An annual plan needs at least 3 seats. (Priya, 2026-07-17.) Why: Small teams churn less on monthly; annual is for teams.
- Update 2026-07-27 (Priya): An annual plan costs 12 times the monthly price, minus 15%. Why: Finance prefers a percentage; easier to show on invoices.
- Open question from Sam (2026-08-12): Are annual prices rounded to whole dollars when billed, or charged to the exact cent?
- Customers can pay quarterly (period 'quarterly'): three months at the monthly price, with no discount. (Priya, 2026-10-01.) Why: Mid-size customers asked for fewer invoices.

### Pricing: notes from discussions

* Notes dumped from product syncs and disconnected message threads over time. Trying to preserve context on why dynamic tiering through external payment provider metadata was rejected.

* Ticket BILL-catalog-sync: Aisha flagged that having tier definitions maintained inside our service repository and within the external checkout platform creates continuous drift. When an administrator switches a workspace between Pro and Business, our database receives an event through a background hook, but if the event processing worker fails, workspace permissions remain frozen while the external catalog reflects the change. Lena had to manually patch customer records in the production database recently to unblock a workspace administrator.

* Tom's comment on Aisha's merge request: We should treat our internal database as the one authoritative source of truth for plan states and rely on external payment systems strictly for payment capture. Marco pushed back citing legal and compliance obligations. If a customer signs up for specific plan terms at checkout, the checkout snapshot holds contractual weight. Marco insisted that every change to the self-serve checkout flow must undergo legal review before engineering can merge it.

* Support volume raised by Sam: Customers routinely submit support tickets because they cannot tell whether team members who only read discussions require a paid license. Sam wants product to redesign the member assignment interface within the management console so administrators understand which accounts consume licenses before confirming an upgrade.

* Tangent from Lena: The ops console is overwhelmed with error alerts originating from old development accounts. Lena requested a complete cleanup of stale testing records before the team introduces any further changes to the tier configuration engine.

* Aisha pointed out that internal naming conventions are confusing everyone across engineering. Inside our codebase, services still refer to legacy labels like basic and premium, whereas the user interface displays Pro and Business. Whenever an engineer writes permission checks for chat features, they have to verify the internal mapping dictionary. Tom proposed a thorough database schema migration in ticket BILL-schema-refactor, but Priya deprioritized it so the team could focus on core messaging reliability.

* Marco raised concerns regarding extended contract commitments. When customers switch between billing intervals or move between Pro and Business, the self-serve portal currently lets them complete the modification without re-signing updated terms. Marco stated that completing an upgrade must trigger a mandatory terms acceptance dialog. Sam strongly disagreed, arguing that introducing additional confirmation steps into the upgrade path causes friction and leads to checkout abandonment.

* Support ticket cluster noted by Sam: Several workspace owners reported that after changing tiers between Pro and Business, invited guests received system alerts mentioning messaging features they could not use. Aisha confirmed that this was a permission synchronization race condition rather than a billing engine failure, though the tickets continue landing on the billing triage board.

* Lena noted statement availability delays. The external statement generation service times out when handling large batches of concurrent requests, leaving customers unable to download their documentation. Customers then contact support inquiring about missing records. Lena wants an automated monitor that alerts the ops team when statement compilation stalls.

* Grandfathered accounts debate: Tom asked whether legacy workspaces should be shifted onto current plan configurations. Priya emphasized that we will keep existing workspaces on their original configurations indefinitely rather than forcing migration, because account managers warned that forced plan adjustments would increase customer churn. Marco confirmed that leaving existing agreements intact avoids contractual disputes.

* Hosted billing portal versus custom billing interface: Lena and Aisha suggested routing administrators directly to the payment processor's hosted portal to reduce frontend maintenance work. Priya rejected this approach because the external portal exposes tier management controls that do not align with our workspace permission architecture. Tom agreed with Priya, noting that if an administrator alters a tier outside our application shell, our database loses audit tracking indicating which specific user authorized the modification.

* Aisha and Tom need to finalize the technical specification for decoupling messaging feature access gates from the core tier configuration service before the next planning cycle.

## Plans

This area tracks our tier definitions across our core chat platform and billing service. Priya manages tier scope, while Aisha handles the permission flags that unlock features in the application codebase. Sam monitors this closely because confused customers contact support whenever feature access does not immediately match their current tier. Watch out for feature flag desynchronization between the billing database and the user permissions cache. When customers switch between tiers, our message broker must emit an event that Aisha's worker process consumes to update team privileges. If that event gets dropped or delayed, accounts end up locked out of critical team channels, which creates immediate support tickets for Sam and the team. Priya reviews tier transitions regularly.

- ~~Accounts can be paused for up to 1 month. (Priya, 2026-05-04.) Why: Matches what customers expect.~~
- Upgrades are charged immediately, prorated to the day. (Priya, 2026-05-04.) Why: Competitors do the same. (changed later, see below)
- Business accounts get 2000 API requests per minute. (Priya, 2026-05-13.) Why: Finance asked for it.
- Pro accounts get 600 API requests per minute. (Priya, 2026-05-14.) Why: Simpler to support. (changed later, see below)
- Update 2026-06-02 (Priya): Upgrades are charged at the next renewal. Why: Matches what customers expect. (changed later, see below)
- ~~SSO is available on Business only. (Priya, 2026-06-15.) Why: Legal review.~~
- The Pro SSO add-on costs $50 a month. (Priya, 2026-06-16.) Why: Legal review.
- ~~Cancelling takes effect at the end of the paid period. (Priya, 2026-06-19.) Why: Simpler to support.~~
- ~~The Free plan allows 3 members. (Priya, 2026-06-19.) Why: Feedback from the last cohort.~~
- Free plan history is kept for 30 days. (Priya, 2026-06-25.) Why: Finance asked for it.
- Update 2026-07-06 (Priya): Upgrades are charged immediately, prorated to the day. Why: Legal review.
- Update 2026-07-27 (Priya): The Pro SSO add-on costs $40 a month. Why: Finance asked for it.
- Update 2026-08-12 (Priya): SSO is available on Business, and on Pro as a paid add-on. Why: Feedback from the last cohort.
- Update 2026-08-28 (Priya): The Free plan allows 5 members. Why: Matches what customers expect.
- Proposal from Sam (2026-09-03): A family plan for up to 5 personal users.
- Resellers can sign customers up through the partner portal; these signups have the source 'reseller'. (Priya, 2026-09-17.) Why: Sales wants a channel for agencies.

### Plans: notes from discussions

* Note from Priya: Started this living section because plan definitions are currently split between the billing service repository and the team chat core schema. We have Pro and Business, but engineering keeps running into edge cases where legacy accounts have an empty state in the plan column.

* Aisha mentioned during architecture review that our plan selector component was pulling display names straight from the external payment gateway, while permissions checks inside the team chat engine rely on internal workspace metadata flags. When a customer upgrades plans, there is an asynchronous delay where the gateway callback updates the subscription record, but the local workspace cache still serves the previous plan configuration. Ticket PLATFORM-TIER-CLEANUP covers this, but Aisha had to pause work because the chat message pipeline took priority.

* Tom: We should avoid hardcoding plan names in application code. Pro and Business should be represented as internal keys rather than string literals. Tom also flagged ticket BILL-PLAN-MIGRATION regarding how we handle plan downgrades. Right now, if a workspace owner requests a downgrade, the system updates the gateway immediately, but our session tokens still think the workspace is on the previous tier until the user logs out and logs back in. Sam says this generated an influx of support tickets from confused administrators who thought their plan modification failed.

* Sam added to the discussion: Support keeps getting inquiries where team administrators are baffled by the terminology between workspace tier and subscription plan. Some users refer to their workspace as Pro while their billing contact insists they are on Business. Sam wants the team chat settings page and the billing account portal to show identical labels everywhere to prevent customer confusion.

* Lena posted an update on operational configuration management: There is drift between the payment vendor dashboard and our deployment environment variables. Lena had to manually reconcile our catalog definitions because someone changed the plan metadata key in staging without informing the team. Lena suggests putting all plan definitions into one versioned repository that deploys configuration changes via automated pipelines.

* Marco chimed in from the legal side: We must ensure that the naming convention for Business matches our master customer agreements. Marco reviewed ticket LEGAL-TERMS-ALIGNMENT and noted that some marketing materials call the plan one name while the legal text calls it another. Marco wants the checkout confirmation flow to clearly show the plan name selected by the purchaser before checkout completion, without any ambiguity about what terms apply.

* Aisha brought up the plan transition workflow: When a team moves between tiers, what happens to configuration options that belong to one plan and not the other? Right now, if an administrator turns on a tier-specific configuration and subsequently switches plans, the chat backend leaves the feature toggle active in the database even though the user interface hides the control panel. Tom thinks this is fine for now because revoking access unexpectedly causes user frustration, but Aisha worries about data leakage and security audits.

* Priya: We agreed in product review that we are sticking with Pro and Business for self-serve. Enterprise sales wanted a bespoke tier for larger teams, but our infrastructure is not ready to support custom contract variations. Everything must go through the standard self-serve checkout funnel for the foreseeable future.

* Lena: Quick note about our internal admin tooling. The customer support console lets agents manually override workspace plan status for troubleshooting, but doing so breaks synchronization with the payment processor. Agent overrides should be locked down or at least trigger an event on the message queue so the billing service can record the discrepancy.

* Aisha: Working on ticket FRONTEND-PLAN-PICKER to unify the plan selection card components across the onboarding flow and the workspace settings tab. Still waiting on signoff from Marco on the exact wording for the terms acceptance checkbox.

## Seats

Seat management handles provisioning and deprovisioning user access within an organization. Aisha owns the seat state machine in the backend, while Sam handles escalations when team owners cannot invite additional colleagues. Lena cares about this area because seat counts directly affect licensing compliance across customer workspaces. Watch out for race conditions when multiple organization administrators invite or remove teammates at the exact same moment. If administrators modify membership concurrently, our database lock can fail, leaving an organization with mismatched member rosters. Aisha added database constraints to avoid orphan seat allocations, but we must watch application logs for failed transaction retries whenever an organization conducts large onboarding sessions or bulk removals. Lena verifies that seat allocations align with database records.

- Guests are free. (Priya, 2026-05-18.) Why: Competitors do the same. (changed later, see below)
- ~~When seats are removed mid-period, the account gets credit for them, prorated by day. (Priya, 2026-05-28.) Why: Fair to customers, simple to explain.~~
- Proposal from Sam (2026-06-15): Downgrade credits get a 5% goodwill bonus.
- ~~A Business account has at least 5 seats. (Priya, 2026-06-22.) Why: Competitors do the same.~~
- A Pro account has at most 50 seats. (Priya, 2026-07-08.) Why: Simpler to support. (changed later, see below)
- Open question from Sam (2026-08-28): Do Business downgrades get account credit like Pro, or are they handled on the invoice?

### Seats: notes from discussions

Notes pasted from design syncs, architectural discussions, and customer support escalations regarding seat provisioning and deprovisioning:

- Ticket BILL-SEAT-SYNC: Aisha looked into why seat allocations drift between our internal database and the payment provider records. When an organization administrator submits an invitation to a prospective team member, the chat service creates a pending membership record, while the billing service attempts to reserve capacity immediately. If the external provider experiences network latency, the invitation remains pending but the seat adjustment stalls. Tom wants to ditch the intermediate reservation table and handle seat expansion as a direct state transition on the membership roster instead.

- Sam brought up recurring customer confusion around removing users. Organization administrators keep kicking contractors out of specific project discussion channels and assume that action frees up paid capacity. Sam shared customer transcripts showing administrators repeatedly conflate channel membership with organization membership. Aisha suggested updating the member management console so removing someone from an individual channel displays an explicit warning stating that workspace seat capacity remains unaffected.

- Ticket BILL-SEAT-MUTEX: Concurrency issues during mass onboarding. A customer had multiple administrators adding staff simultaneously during an office expansion. The billing service processed overlapping seat increase requests, which triggered race conditions in our external payment gateway customer record. Tom proposed introducing a distributed lock around workspace seat mutations so concurrent invite requests queue cleanly rather than colliding.

- Deprovisioning workflow tangent: Marco raised an issue about account ownership during seat reductions. If an organization administrator attempts to reduce seats by deactivating the primary account owner, the system must block the operation until ownership transfers to another active member. Marco pointed out that leaving an account without an active legal representative on file creates compliance exposure. Tom updated the deprovisioning controller to enforce an ownership handover check before any seat removal can target an account owner.

- Ticket BILL-SEAT-ORPHAN: Lena found discrepancies during periodic reconciliation runs. When an organization uses an identity provider to synchronize team access, an automated deprovisioning event from Okta sometimes removes a user from the directory while the synchronization callback drops due to connection pool saturation. This leaves an active seat allocation assigned to a nonexistent user profile. Lena set up an internal monitor to catch these orphaned allocations, but Aisha argued that the true fix requires an idempotent reconciliation worker that periodically validates directory state against our seat records.

- Discussion on seat reductions when active usage exceeds requested capacity. An administrator tried to downgrade their workspace seat total while all seats were actively occupied by team members. Aisha confirmed our current architecture rejects this action: the system cannot guess which specific colleague should lose access to their team chat history, so the administrator must manually deactivate an individual before reducing the total seat count. Marco agreed this prevents accidental data loss and wrongful termination disputes.

- Ticket BILL-SEAT-UI: Sam requested changes to the seat acquisition interface. Currently, when an administrator needs to add seats, they get sent through an entire checkout sequence that feels clunky. Sam wants an inline expansion dialog where the administrator confirms adding an incremental seat allocation without page reloads. Aisha is concerned about ensuring proper audit logging if we bypass the standard checkout flow, but Tom confirmed we can preserve audit events by firing the exact billing event under the hood.

- Suspended state versus deletion: Marco and Sam had an extended debate about what happens when an employee is suspended pending an internal investigation. Sam wants a paused seat state where the user cannot log in and the workspace seat allocation decreases. Marco stated that as long as the organization maintains the suspended user data, archived chat threads, and message logs, our platform is actively providing storage and search capabilities. Priya agreed with Marco: keeping user data indexed and accessible to administrators means the seat remains consumed. If an administrator wants to stop maintaining that seat, they must fully remove the team member and export their history through our compliance tool.

- Lena mentioned that support team members have been using internal administrative scripts to manually adjust seat totals when customer invitations fail. Lena strongly objected to this practice because manual database edits skip our internal event bus, meaning our operational dashboards and the payment gateway stay out of sync. Tom agreed to build a dedicated internal support endpoint with strict permission checks so support never has to execute direct database modifications again.

## Trials

Trials cover how prospective customers explore our team collaboration tools before committing their payment information. Priya tracks trial conversion rates, while Marco checks our user agreement acceptance during trial initiation. Aisha maintains the evaluation pipeline that sets account status flags and schedules expiration checks. Watch out for expired trials that linger in an active state due to failing background workers. If the worker script crashes or encounters memory pressure, accounts might continue using paid capabilities without active authorization. Sam also needs clear visibility in the internal support dashboard to see trial progression, so that support teammates can help evaluators troubleshoot workspace setup issues without asking engineering to inspect database records directly. Priya monitors evaluator feedback throughout this evaluation window.

- A trial lasts 14 days. (Priya, 2026-05-14.) Why: Industry default to start.
- From #billing, Sam (2026-07-20): Partner signups get a 30-day trial.
- Update 2026-08-28 (Priya): A trial lasts 21 days. Why: Trials of 21 days converted better in the test.
- Open question from Priya (2026-09-07): How long is the trial for education (edu) signups?

### Trials: notes from discussions

* Notes compiled by Priya from billing syncs, thread comments, and our ongoing workspace architecture review.
* Aisha brought up BILL-sync-trials during standup. The main problem is that workspace evaluation records keep getting decoupled from the payment gateway customer object. When a customer registers through the public onboarding flow, the identity service creates the organization record, but the background billing worker occasionally fails to register the token if the browser drops connection during the gateway handshake. Tom patched the retry logic in the worker queue, but we still see orphan records whenever someone abandons the registration midway. Lena asked whether we could write a cleanup script to purge unattached workspaces, but Marco raised concerns about compliance audits and evidence preservation.
* Feature availability during the evaluation period is still causing friction between product and sales. Currently, an evaluation workspace unlocks advanced team chat capabilities alongside administrative tools. Sam pointed out that prospect administrators get confused when their evaluation concludes and their administrative capabilities suddenly vanish. Sam had to handle a pile of support requests from team managers wondering why message search parameters changed and custom channel controls disappeared from their navigation panel.
* Aisha suggested introducing a read-only state rather than an immediate cutoff under BILL-gate-check. If an evaluation ends without payment credentials on file, the workspace should switch to read-only access for message archives rather than throwing a blocking wall across the application. Tom noted that this requires untangling our chat socket authorization checks from the subscription status table in the memory cache. Right now, the socket router checks one flag upon connection and refuses the connection outright if that flag is false.
* Lena brought up operational stability during high traffic events. Monitoring alerts triggered repeatedly because evaluation provisioning was tied directly to our main transactional database. Whenever a marketing campaign pushed a surge of signups, the database pool ran out of available connections trying to initialize evaluation counters at the exact same moment it created default team discussion rooms. Lena wants workspace creation decoupled from subscription record creation so an outage in the billing pipeline never prevents a team from entering their chat space.
* Marco raised legal compliance questions around click-through agreements. Marco insists that even for unpaid evaluations, the primary account owner must accept the master subscription agreement before we initialize their chat database. We had an awkward gap where social authentication bypassed the click-through modal entirely. Aisha opened BILL-legal-consent to force the terms confirmation modal before routing anyone into the workspace view.
* Manual overrides and extensions: Sam spends substantial time manually granting evaluation extensions. Support team members currently access an internal database viewer to alter the conclusion timestamp by hand. There is no trail showing who made the modification, and Lena caught a case where an internal user cleared the deadline field entirely, leaving a customer in an indefinite evaluation state. We agreed we need a dedicated tool in the internal console that requires an explanation, tracks the staff member responsible, and restricts how many extensions can be granted to one workspace. Tom is mapping this out under BILL-admin-ops.
* Onboarding friction debate: Priya revisited our earlier discussion on requiring payment credentials upfront. Sales wanted minimal friction to let visitors spin up a workspace immediately, but finance warned that unverified accounts generate abandoned data that drives up infrastructure overhead. Lena noted that collecting payment details upfront stopped abusive automated scripts immediately, but dropped total signups. We kept frictionless onboarding for standard team evaluations, but Aisha had to build extra automated bot detection checks.
* Delivery reliability: Sam reported that warning notices about pending evaluation conclusions were failing to deliver properly because our delivery system dispatched them from a shared server cluster. Aisha rerouted these transactional notices to our authenticated primary domain. In parallel, the web client now displays an alert banner inside the main workspace channel, which reduced support tickets from administrators who claimed they had no warning before their workspace was locked.

## Discounts

This section covers promotional codes, manual subscription adjustments, and custom contract modifications negotiated with specific customers. Lena oversees coupon codes and campaign tags, while Marco reviews special contract clauses for nonstandard agreements. Tom built our redemption handler inside the billing gateway wrapper. Watch out for stacking logic errors when customers attempt to apply multiple promotional codes during signup or plan adjustments. Our system must reject conflicting tokens cleanly without crashing checkout sessions. Support teammates frequently receive questions about failed redemption attempts, so Sam needs detailed audit trails showing who generated each token, which customer redeemed it, and whether an administrator approved the adjustment before checkout completion. Lena reviews applied promotions every month.

- The startup program gives one year of Pro at 50% off. (Priya, 2026-05-11.) Why: Finance asked for it. (changed later, see below)
- ~~A successful referral gives the referrer $20 in account credit. (Priya, 2026-05-22.) Why: Matches what customers expect.~~
- ~~Nonprofits get 25% off. (Priya, 2026-05-22.) Why: Cost of running it.~~
- Proposal from Sam (2026-05-25): A referral gives a free month instead of credit.
  - Rejected by Priya (2026-06-23): Credit is easier to account for.
- A coupon gives at most 50% off. (Priya, 2026-06-05.) Why: Simpler to support. (changed later, see below)
- ~~Coupons stack with the annual discount. (Priya, 2026-06-09.) Why: Competitors do the same.~~
- ~~A customer earns at most 10 referral credits a year. (Priya, 2026-06-12.) Why: Legal review.~~
- Update 2026-06-19 (Priya): A successful referral gives the referrer $25 in account credit. Why: Feedback from the last cohort.
- Update 2026-06-25 (Priya): The startup program gives six months of Pro free. Why: Competitors do the same.
- Update 2026-07-09 (Priya): Coupons do not stack with the annual discount. Why: Finance asked for it.
- Proposal from Sam (2026-07-15): Students get 50% off Pro.
- Update 2026-08-06 (Priya): A coupon gives at most 30% off. Why: Cost of running it. (changed later, see below)
- Update 2026-09-07 (Priya): A coupon gives at most 40% off. Why: Competitors do the same.

### Discounts: notes from discussions

* Priya: dumping notes from triage threads, engineering syncs, and side conversations. Need this cleaned up before the billing service refactor.

* Priya: we need to stop coupon sprawl across the billing cluster. Marketing launched promotional campaigns during recent industry conferences without telling operations, so now the internal admin console displays numerous stale coupon records with no clear owner. Aisha added an ownership tag requirement to the internal creation script under ticket PROMO-TAGS, but colleagues bypassed the script by writing records directly into database staging tables.

* Marco flagged non-standard sales agreements again. Sales representatives keep offering custom promotional terms in side letters without filing contract addenda in the legal drive. Marco wants a hard block inside the internal admin console: nobody should be able to toggle custom terms on an organization account unless an approved contract identifier is entered and confirmed against our legal repository. If sales wants an exception, they must route it through legal review.

* Sam brought up ticket SUPP-CHECKOUT: support gets flooded with inquiries whenever an organization owner attempts to apply a promotional campaign code during checkout and the system fails quietly. Aisha tracked this down to an ordering conflict between the organization membership sync worker and the checkout session state machine. If an owner invites colleagues while concurrently completing checkout, the session token refreshes and silently drops the pending promotional code, leaving the customer confused and frustrated.

* Lena raised major operational concerns during financial close. Operations spent substantial effort auditing anomalous customer accounts because internal admin tools currently allow anyone with staff credentials to attach promotional concessions without entering an explanation or linking an issue tracker ticket. Lena insisted that ticket AUDIT-OVERRIDE must be completed before the next rollout. The admin tool must require an issue ticket reference, an approving manager identity, and a reason chosen from a strict taxonomy.

* Discussion on non-profit organization status verification: Lena is currently processing every tax-exemption certificate manually through support intake queues. Sam wants an integration with an external verification vendor to automate verification, arguing that support agents spend too much effort reviewing official registry documents. Marco pushed back because vendor agreements would require reviewing external data processing terms and data privacy safeguards around uploaded organization documentation. For now, manual review continues in the ops queue.

* Tom notes database contention issues under ticket PERF-BILLING: when a promotional code gets shared widely among team administrators, our billing service experiences row-level locks on the promotions table. Aisha suggested caching active promotional metadata inside Redis with an invalidation listener, but Tom expressed concern that caching might allow expired campaigns to slip through during the propagation delay across billing service instances.

* Sam asked for support permissions: support leads should have the ability to deactivate an erroneous promotional code directly from the helpdesk dashboard instead of filing an urgent ticket for engineering on-call. Aisha agreed that an administrative switch in the agent portal would save engineering interruptions, but Marco noted that deactivating terms that were part of a negotiated commercial package could breach contractual commitments. Priya suggested splitting promotional marketing codes from negotiated contract terms entirely so support can manage promotional codes without risking contract violations.

* Architecture debate on unifying promotional abstractions: Aisha proposed consolidating self-serve promotional codes and enterprise contract amendments into one underlying data schema. Lena disagreed strongly, pointing out that enterprise concessions follow custom enterprise schedules and complex legal master service agreements, whereas marketing codes are self-serve and temporary. Mixing them into one database table led to the confusion Lena faced during the previous financial audit. Tom suggested keeping enterprise contract terms in an account metadata table while leaving promotional codes in the checkout promotion service.

* Priya: follow up with Marco on standardizing approval tiers so engineering does not have to act as gatekeepers every time sales negotiates non-standard commercial terms. Aisha to investigate checkout race conditions under ticket FIX-SESSION.

## Payments

Payment processing covers our direct communication with the payment gateway, payment method tokenization, and transaction error handling. Tom owns this integration layer, while Lena monitors settlement reconciliation and cash flow anomalies. Marco cares about this area because payment processing contracts require strict adherence to vendor terms and card network guidelines. Watch out for silent webhook failures and gateway timeout errors during peak checkout traffic. When the gateway fails to respond, our application must neither duplicate a charge nor drop the pending transaction entirely. Tom needs to maintain robust idempotency keys for every card operation so that transient network interruptions never trigger duplicate transactions or leave customers stranded in an unverified state. Lena reconciles gateway settlement summaries against internal records.

- After a chargeback the account is suspended at once. (Priya, 2026-05-04.) Why: Legal review.
- Proposal from Sam (2026-05-07): We accept crypto payments.
- Account credit expires after 12 months. (Priya, 2026-05-26.) Why: Simpler to support. (changed later, see below)
- ~~Exchange rates come from the ECB daily rate. (Priya, 2026-05-29.) Why: Matches what customers expect.~~
- ~~We accept cards only. (Priya, 2026-06-05.) Why: Simpler to support.~~
- Update 2026-06-11 (Priya): After a chargeback the account is suspended after 7 days. Why: Legal review.
- US bank transfers (ACH) are not supported. (Priya, 2026-06-15.) Why: Matches what customers expect. (changed later, see below)
- Update 2026-06-17 (Priya): Account credit expires never. Why: Matches what customers expect.
- We bill in USD only. (Priya, 2026-07-09.) Why: Finance asked for it. (changed later, see below)
- Update 2026-08-06 (Priya): Exchange rates come from Stripe. Why: Matches what customers expect.
- Update 2026-08-18 (Priya): US bank transfers (ACH) are supported for Business. Why: Feedback from the last cohort.

### Payments: notes from discussions

Notes pasted from billing syncs, ticket comments, and internal design discussions:

* Aisha flagged under ticket BILLING-GATEWAY-TIMEOUT that checkout hangs when the payment provider drops the connection midway through authentication. Frontend spinner runs indefinitely, customer clicks submit again, which triggers duplicate intent creation on the backend. Tom added an idempotency key, but Lena noticed our internal worker retries before the gateway returns the initial response. We need to lock the submit button and reject duplicate concurrent requests from the same user session.
* Marco raised concerns about vaulting payment tokens. We must ensure we never hold raw card details in our database, not even in temporary logs or debug dumps. Tom confirmed our service only handles ephemeral gateway tokens, but Marco wants verification sweeps to guarantee that no raw payloads slip into application audit logs. Aisha opened ticket LOG-SANITIZER-AUDIT to trace payload fields.
* Sam brought up complaints from the support queue where corporate cards fail without informative error messages. Support sees generic decline strings from the provider, and customers assume our service is broken. Can we map provider decline reasons into readable text on the error screen? Gateway docs have a mapping table, but some issuing banks send generic codes anyway. Sam asked to at least distinguish between an invalid card, an expired instrument, and a bank block so support does not have to inspect every attempt manually.
* Lena mentioned reconciliation headaches. When a charge fails and the customer updates their card instrument shortly after, the event stream arrives out of order. The internal event processor consumes the update event prior to the failure callback, leaving the account locked in the internal admin console while the provider dashboard shows active status. Tom pointed out that out-of-order events stem from message broker queue partitions; we need deterministic ordering keyed by workspace identifier.
* Aisha and Tom debated moving payment dispatch out of the main web thread into an asynchronous task queue. Decoupling checkout from settlement confirmation will prevent gateway latency spikes from degrading site performance. Aisha worries about user experience: if the customer waits while a background queue processes the card, what happens if the worker crashes or times out? We need an intermediate pending state in the interface so users do not refresh prematurely.
* Sam requested an automated internal alert whenever an account encounters repeated charge failures. Support only discovers these issues when a workspace administrator writes in after losing access to chat rooms. Lena said we could hook an alert into our monitoring stack, but we must ensure it does not trigger every time an everyday card decline occurs.
* Discussion on direct bank debits and wire transfers: Lena noted that larger company buyers ask about manual wire transfers and purchase orders instead of entering a credit card. Marco says manual payments require contract verification before provisioning access, which our automated pipeline does not support. Aisha suggested creating a manual payment status flag in workspace settings so Lena can toggle it after finance verifies the deposit.
* Tom noted in ticket REFACTOR-PAYMENT-WORKER that our database connection pool gets exhausted whenever the gateway experiences an outage. When the provider API slows down, our billing workers block waiting for socket reads, preventing other parts of the application from processing basic read queries. We need a circuit breaker and strict timeouts on external gateway calls.
* Priya reminder: keep checkout modal copy aligned across Pro and Business offerings. Customers on team workspaces get confused about whether updating an administrator card updates the payment method for the whole workspace or just for individual add-ons. Sam confirmed multiple owners opened tickets about this. We need clear wording in the confirmation dialog.
* Aisha tested the recovery flow. When a charge fails, our webhook listener updates workspace status, but the banner in the chat interface fails to update until the user performs a hard browser refresh. Aisha opened ticket FRONTEND-BANNER-REFRESH to push status updates via websockets when the failure event lands.

## Dunning

Dunning covers our automated recovery procedures for failed recurring card transactions, alongside customer outreach regarding collection problems. Tom maintains the retry worker queue, while Sam deals with confused customers who receive payment failure notices. Priya oversees customer churn caused by involuntary billing failures. Watch out for email spamming caused by misconfigured retry loops. If our event worker gets stuck in an unacknowledged loop, a customer could receive repetitive payment failure notices, causing panic and brand damage. We must also watch out for card updater events from the gateway; when a customer updates their expired card, our queue must immediately clear pending dunning jobs to prevent unnecessary account suspensions. Sam reviews dunning complaints regularly.

- Failed charges are retried 1, 3 and 7 days after the failure. (Priya, 2026-05-28.) Why: Common schedule.
- Dunning emails are sent at 08:00 in the customer's local time. (Marco, 2026-06-01.) Why: Start of the working day.
- Rule, set by Marco on 2026-07-20: No dunning or payment reminder email goes to an EU account before 09:00 local time. Why: Consumer protection rules in two member states.
- Open question from Sam (2026-09-25): At what local hour do dunning emails go to APAC accounts?
- Payment reminder emails are sent at 08:00 local time. (Marco, 2026-10-01.) Why: Same as dunning emails.

### Dunning: notes from discussions

* Notes and unstructured discussion fragments gathered during engineering reviews, support handoffs, and legal check-ins regarding payment recovery.

* Tom flagged an issue in ticket BILLING-RETRY-HOOK where our webhook consumer dropped status change payloads during network backpressure. If the gateway marks an automated card charge as failed, our internal database stays in pending state until the periodic reconciliation worker sweeps customer records. This causes a mismatch where support agents assume an account remains in good standing while the card network has already declined the payment token.

* Aisha rebuilt the webhook ingestion listener under ticket EVENT-PIPELINE-REFACTOR to ensure each event payload receives one unique transaction key. We agreed that idempotency is critical because redundant webhooks were triggering repeated payment warning notices to account administrators.

* Sam raised concerns about incoming tickets from workspace owners whose team members abruptly lost product access. In some incidents, an accounts payable department canceled an expired corporate card, but nobody on the chat team saw the automated warning notes before access was halted. Sam wants support agents to have an override toggle inside our internal console so an agent can pause access suspension while customers resolve card replacements with their financial institution.

* Lena reviewed mail delivery logs in our transactional delivery platform and identified high bounce rates on payment failure notices. Customer administrators frequently register accounts using unmonitored distribution mailboxes or departed colleague addresses that silently reject incoming messages. When notifications bounce, nobody within the customer team knows that an issue exists until users lose access to team chat channels. Lena suggested adding an in-app banner alert inside the chat interface when email delivery fails.

* Marco audited the draft email templates for failed charges under ticket COMPLIANCE-TEXT-AUDIT. He raised legal concerns regarding wording and tone, stressing that severe language could violate statutory restrictions governing debtor communications. Marco insisted that we keep email language neutral, collaborative, and operational, focusing purely on card verification and continuity of team service rather than delinquency.

* Discussion on retry orchestration: Aisha asked whether our billing worker should control the cadence of repeated charge attempts or delegate retry logic to the gateway engine. Tom argued in favor of leaving retry intervals inside the processor, pointing out that payment networks use machine learning models keyed to bank decline reasons, card brands, and processing windows. Building custom retry cadence rules inside our codebase adds unnecessary maintenance overhead and risks getting our merchant account flagged by card networks for repetitive submissions against deactivated accounts.

* Priya brought up customer confusion regarding the billing portal. When an administrator receives an email about a declined charge, they visit the billing page to replace card details, but the screen gives no clear visual feedback indicating whether the new card was already charged or if an automatic retry remains pending. Tom logged ticket UI-PAYMENT-STATUS to add an explicit indicator showing payment verification state and live confirmation directly in the account view.

* Aisha and Tom discussed decline code handling under ticket CARD-DECLINE-HANDLING. A soft decline caused by temporary processor downtime or insufficient balance warrants automated retry attempts, whereas a hard decline for a stolen, lost, or canceled card will never succeed. Lena noted that repeatedly attempting transactions against permanently closed accounts damages our authorization reputation with acquiring banks. The billing service must parse specific gateway decline codes and immediately halt retries on hard declines, instructing the customer to submit an entirely new card.

* Lena raised operational complexities around direct bank debits versus payment cards under ticket SYNC-PAYMENT-METHOD. When a customer switches their payment method from a card to a direct bank transfer during an active recovery sequence, the bank transfer requires an extended settlement process. If our billing service continues triggering automated card charges while the bank debit is pending, the customer experiences unintended extra withdrawals. Aisha updated the worker so that switching to a bank debit immediately halts automated card retries.

* Sam requested automated alerts whenever an extensive workspace enters the collection flow so team members can reach out directly before any service disruption occurs.

## Refunds

Refund operations handle customer requests to reverse charges after billing discrepancies, cancellations, or accidental renewals. Sam and the support team process these requests through our internal administration tool, while Lena reviews aggregate refund volume to spot billing defects early. Marco oversees our general refund guidelines to ensure we meet consumer protection statutes across various jurisdictions. Watch out for unauthorized refund execution and mismatched ledger states between our billing gateway and internal account balances. Aisha must ensure that our administration interface logs every staff action, captures the operator identity, and requires written justification before releasing funds. If an engineer triggers a manual database adjustment, it can corrupt our ledger history completely. Lena audits reversal ledgers periodically.

- ~~A payment is refunded in full within 30 days of the payment, and not after. (Priya, 2026-05-14.) Why: Generous at launch.~~
- Proposal from Sam (2026-06-18): After the refund window, payments are refunded pro-rata.
  - Rejected by Priya (2026-06-26): The refund window is the policy; pro-rata invites abuse.
- Open question from Sam (2026-09-29): Is a processing fee kept back when an annual payment is refunded?

### Refunds: notes from discussions

- Sam opened discussion on ticket PAY-REV-INCIDENT after support had to process messy refund demands manually. Right now agents log into the payment processor portal directly because our internal admin console lacks any way to trigger a reversal. Marco is unhappy with support staff having full write permissions in the processor portal, especially because access logs there are coarse and audit tracking is painful.

- Tom pointed out in ticket BILL-HOOK-SYNC that whenever an agent issues a refund inside the processor portal, our core billing database falls out of sync. The processor fires an event to our webhook listener, but our ingestion service does not reliably map the refunded charge back to the team chat workspace record. When that mapping fails, the workspace remains active and provisions resources indefinitely even though the customer reclaimed their payment.

- Aisha audited the webhook consumer code. The current worker drops the payload whenever the metadata lacks an internal account tag. Aisha suggested updating our checkout flow so every transaction attaches an immutable workspace identifier, allowing the webhook consumer to locate the proper workspace record and downgrade the account status without manual database intervention.

- Marco brought up chargeback risk. When customers experience unexpected account renewals, they reach out to support, but if our response lags, they file a formal dispute with their bank. Marco reminded everyone that dispute volume hurts our standing with credit card networks. We need support to resolve legitimate complaints quickly, but Marco wants strict guardrails: agents must record a structured reason for every reversal to maintain compliance.

- Sam pushed back on adding excessive friction to the support workflow. If support agents must seek formal approval for routine requests where an administrator forgot to turn off auto-renew, the backlog will grow and customers will default to disputing charges through card issuers anyway. Sam wants a one-click reversal button in the internal admin tool that allows agents to handle clear cases immediately.

- Lena noted that finance is struggling with end-of-period reconciliation. In ticket OPS-FIN-AUDIT, Lena documented that manual refunds initiated in the payment processor portal leave no trace in our internal ledger records. Finance cannot tell which agent authorized a reversal or which customer conversation prompted it. Lena wants any new admin tooling to write an event to an internal audit log datastore before dispatching the request to the gateway.

- Tom warned about race conditions. If an agent clicks the reversal trigger while a renewal charge is still pending settlement at the bank, the gateway returns an error, but sometimes processes the debit anyway. Also, network timeouts between our billing gateway worker and the payment processor cause agents to click repeatedly, creating duplicate refund events for one original transaction. Aisha proposed implementing an idempotency mechanism where each refund request generates a unique idempotency key tied to the transaction identifier.

- When Lena asked how support should route edge-case refund escalations, Marco and Priya noted that unusual disputes should stay with the support queue for review while standard requests follow the published policy.

- Sam asked how we should handle situations where a team changes their team roster and asks for concessions. Tom said our ledger engine cannot handle mid-cycle adjustments without corrupting customer renewal state. Aisha suggested routing all user adjustment disputes through standard ticket escalation rather than issuing gateway transaction reversals.

- Marco stressed customer notification requirements. When an agent processes a refund, our platform currently does not send an automated customer notification. Customers assume the request was ignored and submit duplicate tickets or file disputes. Sam agreed, noting that support receives repeated inquiries asking whether a reversal went through. We need an automated confirmation receipt dispatched to the workspace owner whenever a refund completes successfully.

- Action items from the discussion: Aisha will design the idempotency wrapper for gateway refund calls under ticket BILL-GATEWAY-IDEMP. Lena will define the taxonomy of refund reasons for the admin dropdown. Tom will patch the webhook ingestion worker to prevent orphan workspaces.

## Invoices

This area covers invoice generation, document storage, and customer access to historical statements through the workspace settings portal. Aisha maintains the document rendering pipeline, while Lena coordinates with external accountants who inspect our invoice records. Sam monitors customer requests for corrected billing documents, such as modified billing addresses or custom purchase order references. Watch out for missing customer metadata, broken layout styling on long company names, and silent failures in the background rendering service. If an invoice fails to render, customers cannot download their statements for expense reporting, which leads to immediate support tickets. Aisha must ensure our rendering workers catch PDF generation crashes gracefully and alert on recurring compilation errors. Sam logs every manual document regeneration request.

- ~~Invoices are due 30 days after issue. (Priya, 2026-05-04.) Why: Standard B2B terms.~~
- ~~Invoice PDFs are in English only. (Priya, 2026-06-01.) Why: Matches what customers expect.~~
- Proposal from Sam (2026-06-04): Invoices get a friendly thank-you note with an emoji.
  - Rejected by Priya (2026-06-04): Invoices stay formal.
- Invoice numbers start with the prefix INV-. (Priya, 2026-06-05.) Why: Matches what customers expect.
- Purchase order numbers on invoices are not supported. (Priya, 2026-06-10.) Why: Competitors do the same.
- From #billing, Sam (2026-07-02): Overdue invoices get a late fee of 1.5% per month.
- Update 2026-07-07 (Priya): Invoice PDFs are in the account language. Why: Cost of running it.
- A reminder is sent 3 days before an invoice is due. (Priya, 2026-07-10.) Why: Competitors do the same.
- Update 2026-08-11 (Priya): Purchase order numbers on invoices are supported for Business. Why: Simpler to support.
- Open question from Marco (2026-10-01): Do EU invoices need fixed 30-day terms, whatever the plan?

### Invoices: notes from discussions

* Tom note on BILL-RENDER: Chromium keeps exhausting memory in the background worker pool during batch document creation. Switched from that external service to local headless browser containers because Marco raised data governance flags about transmitting billing address metadata out of our infrastructure. Now workers crash under high load. Tom wants to isolate PDF generation into a dedicated pod with strict memory limits and automated restarts.

* Aisha: Ticket BILL-RACE covers the concurrency headache. When an administrator updates workspace billing details while a finalized document is compiling, the generation task pulls stale company data from cache while the event stream pushes fresh records to the database. Result is mismatched headers on customer documents. Need an explicit database lock on the workspace billing profile while the generator task runs.

* Sam: Endless support tickets about address corrections. Account administrators typo their company name or registration code, finalize the billing document, then panic because their local accounting team rejects it. Support lacks self-serve tools to correct finalized documents. Sam currently has to ping Aisha or Tom in engineering to manually patch database rows, which is totally unsustainable.

* Marco comment on BILL-LEGAL: We cannot simply edit finalized documents in place. Tax authorities view alterations to finalized records as fraud risk. If an invoice needs alterations after finalization, the proper legal path is voiding the existing record and issuing a replacement record, or generating an official amendment record. Marco insisted that engineering must never expose an in-place database update endpoint for published records.

* Lena: Monthly ledger exports are failing audits because transaction references do not match between our internal tables and external processors. Webhook delivery latency means the document record is marked finalized before the external processor transaction identifier gets recorded in our database. Lena asked for a gate in the export pipeline so records missing transaction references get flagged for review instead of silently omitting data.

* Aisha on BILL-PIPELINE: Draft states are causing confusion across services. The notification service received a webhook intended for finalized records and blasted an alert for an unfinalized draft document. Customer got an email pointing to a draft document that had empty line items. Aisha split the event bus topics so draft updates and finalized updates use completely separate channels.

* Sam: Customers keep demanding that billing documents go to their accounting team instead of the workspace creator. Workspace creators leave companies or forget to forward billing emails. We desperately need a dedicated billing email field in company settings so documents route directly to accounts payable.

* Tom: Asset download URLs. Storing public asset links in emails is a security vulnerability, but time-limited signed links break when customers reopen old emails. Sam confirmed customers constantly click email links long after generation. Tom suggests emails should only link back to the authenticated workspace billing tab, where a fresh signed link is generated on demand for each download attempt.

* Marco note: Sequential numbering cannot have gaps. If a generation task errors midway, the sequence identifier cannot be discarded or skipped. Aisha agreed to defer assigning the sequential identifier until the document bytes are successfully uploaded to storage and verified.

* Lena: Support volume spikes every month-end because users must download each document one by one. Lena wants a bulk download action to archive all documents for a selected calendar period, saving support from doing manual exports for larger workspaces.

* Priya: Tax identification validation is completely unmaintainable in the current backend regex file. Customers paste value added tax formats with spaces, hyphens, or missing country prefixes, which then causes the downstream payment gateway to reject the customer profile update silently. We need an asynchronous lookup service call to validate tax identifiers before saving changes to the workspace profile, instead of failing later during document creation.

## Tax

Tax functionality handles tax engine integration, address validation, and tax exemption certificate storage for our business customers. Marco oversees tax compliance requirements alongside our outside tax advisors, while Lena manages certificate approvals inside our billing provider. Tom maintains the API connection between our checkout flow and the external tax calculation service. Watch out for checkout latency spikes caused by remote tax engine lookups. If the external tax service times out, our checkout can hang and lose the sale entirely. We must maintain an asynchronous fallback mechanism while avoiding liability for uncollected taxes. Tom also needs to ensure address normalization errors do not block legitimate customer signups unexpectedly. Marco regularly reviews jurisdictional filings alongside our external tax consultants.

- ~~Business customers in the EU may enter a VAT ID. (Priya, 2026-06-02.) Why: Feedback from the last cohort.~~
- Prices on the pricing page are shown excluding VAT. (Priya, 2026-06-08.) Why: Cost of running it. (changed later, see below)
- US sales tax is collected in no state yet. (Priya, 2026-06-11.) Why: Legal review.
- EU reverse charge applies to all EU businesses with a VAT ID. (Priya, 2026-07-06.) Why: Feedback from the last cohort. (changed later, see below)
- Update 2026-08-12 (Priya): Business customers in the EU must enter a VAT ID. Why: Cost of running it.

### Tax: notes from discussions

Notes gathered from team catchups, ticket comments, and whiteboard sessions:

* Lena flagged the postal code validation failures in ticket TAX-POSTAL-VALIDATION. The external tax engine keeps throwing unhandled address errors whenever a customer submits an incomplete street address or leaves the regional code blank. Right now our checkout form passes raw customer input straight to the external engine, which causes unexpected checkout halts. Aisha suggested adding address normalization on our backend prior to pinging the tax vendor, but Tom noted that address cleansing libraries bring significant maintenance overhead.

* Ticket TAX-OUTAGE-FALLBACK: Tom put together a temporary fallback mechanism for when the tax provider experiences downtime. Aisha voiced strong concerns about this approach because continuing checkout without a verified tax determination creates massive compliance liability. Marco agreed with Aisha; his position is that we cannot assume tax obligations on behalf of the customer, and absorbing discrepancies during provider downtime creates audit exposure. Sam pointed out that outright blocking checkout during provider outages floods our support inbox with abandoned purchase complaints. Lena suggested maintaining a local cache of baseline tax parameters for known territories, but Tom noted this would quickly become stale without dedicated maintenance.

* Exemption certificates are still a mess across the board. In ticket TAX-EXEMPTION-MANAGEMENT, Sam brought up that support agents currently receive exemption forms as email attachments, store them in a shared company folder, and manually toggle a customer exemption flag inside our internal support console. Marco pointed out during our legal review that this process fails compliance expectations because we lack verification audit trails and do not track certificate expiration. Marco insists that every customer tax registration identifier must be validated through official government registries before an exemption status is approved.

* Aisha brought up the data synchronization delays between our core billing database and the external tax reporting system. When an account admin updates their billing address in the product console, our user database updates immediately, but the tax engine profile update happens asynchronously through background jobs. If a recurring subscription renewal triggers while that background job is pending, the renewal gets taxed against the previous location. Lena noted this has already happened multiple times, requiring manual adjustments by finance.

* Sam asked about handling customer requests to alter their tax documentation after payment completion. Customers frequently realize after purchase that they forgot to include their company tax registration details, and they request revised statements. Marco stated that changing tax details retroactively without revoking original documentation violates tax compliance protocols. Lena requested that we build an explicit workflow in the admin console so that support agents cannot modify historical tax identifiers without formal review from legal.

* Ticket TAX-REVERSE-CHARGE-CHECK: Aisha and Tom spent time mapping out customer workflows for cross-border transactions. If a corporate customer enters a registered tax code, the system needs to verify validity in real time. Aisha mentioned that public validation endpoints frequently time out. If the validation call times out, should the system block completion or complete the transaction with standard local tax? Sam argued that blocking checkout leads to lost sales, while Marco noted that applying local tax when a reverse charge was requested leads to furious complaints and prolonged support investigations.

* Lena pointed out that our current transaction export tool omits jurisdictional tax identifiers, which forces finance to stitch together data from our internal database and the external tax vendor portal whenever reporting cycles arrive. Tom agreed to look into exposing tax authority references inside our internal reporting views, but prioritized the address validation bug fix instead.

## Notifications

Billing notifications encompass the automated transactional dispatches sent to account owners regarding subscription events, impending renewals, and payment receipts. Priya designs the customer messaging experience, while Sam depends on clear notifications to reduce inbound billing questions. Tom maintains the transactional delivery pipeline and template repository. Watch out for template rendering bugs and email deliverability dips that prevent vital account updates from reaching customer inboxes. When our billing system triggers a message, it must properly populate workspace variables without exposing internal system identifiers or raw database strings. Tom and Sam must review our dispatch logs regularly to ensure messages do not land in spam folders or trigger duplicate mailings during queue reruns. Sam tracks recurring customer notification inquiries.

- ~~Marketing emails need explicit opt-in. (Marco, 2026-05-13.) Why: Competitors do the same.~~
- ~~In-app notifications are kept for 30 days. (Marco, 2026-05-18.) Why: Cost of running it.~~
- The trial-ending reminder is sent 3 days before the trial ends. (Marco, 2026-05-22.) Why: Enough time to add a card. (changed later, see below)
- A failed payment is notified by email, SMS and in-app message. (Marco, 2026-06-25.) Why: Failed payments need fast action.
- ~~Payment receipts are emailed to the billing contact. (Marco, 2026-06-29.) Why: Simpler to support.~~
- ~~Every billing email includes the company address. (Marco, 2026-07-03.) Why: Simpler to support.~~
- SMS is sent through Twilio. (Marco, 2026-07-09.) Why: Cost of running it. (changed later, see below)
- Update 2026-07-15 (Marco): In-app notifications are kept for 90 days. Why: Simpler to support.
- From #billing, Sam (2026-07-15): Failed payments are also notified in Slack.
- Rule, set by Marco on 2026-08-06: No SMS is ever sent to EU customers, for any notification. Why: SMS consent rules in the EU.
- Update 2026-08-25 (Marco): The trial-ending reminder is sent 7 days before the trial ends. Why: Three days was too short to get budget approval.
- Proposal from Sam (2026-09-07): Payment receipts are also sent by SMS.
  - Rejected by Marco (2026-09-17): Receipts by SMS add consent work for no benefit.
- Open question from Sam (2026-09-16): Through which channels is a seat-limit-reached notice sent?
- Proposal from Sam (2026-09-22): Trial-ending reminders are sent by email and SMS.
  - Agreed by Marco in #billing (2026-09-22). Why: Customers miss the email.
- Open question from Marco (2026-10-01): May SMS be sent to APAC customers?

### Notifications: notes from discussions

* ticket PAY-notice-pipeline: Aisha moved message generation logic out of the core transaction handler because failed payment notices were holding up account status modifications. The dispatch worker now listens directly to event topics emitted by our payment processor connector.

* Priya noted that the workspace owner and designated billing contact require distinct alerts. When an administrator modifies payment details, our service was sending duplicate messages across all workspace owners, creating confusion during customer account reviews.

* Sam brought up a support incident from customer Acme Industrial where their finance team never saw delinquent payment alerts because the software routed notifications solely to the colleague who originally created the workspace. That individual had departed the organization, causing the account to reach suspended status without colleagues in accounting receiving warning.

* Tom suggested adding a fallback contact attribute inside workspace administration. If no dedicated billing contact is defined, dispatch goes to the workspace creator, but if a custom destination is specified, route all payment-related messages only to that designated recipient.

* Marco raised legal concerns regarding message contents: do receipt notices expose transaction tokens or cardholder personal data? We are required to strip payment instrument specifics before sending payloads to our delivery vendor, keeping only the final characters of payment identifiers and the card brand name. Aisha verified that our payload sanitation module purges personal identity fields before queue submission.

* ticket MSG-sync-race: Lena observed dropped notifications during queue restarts. When the message queue halted while the system emitted renewal warnings, alerts were lost because the message bus lacked confirmed checkpoints. Aisha created an update to save pending outbound records into our operational database before queue handoff.

* Renewal notification discussions:
  - Priya emphasized that customers must receive advance warning before renewal processing takes place, preventing surprise when automatic charges occur.
  - Marco insisted that customer notices must feature clear guidance on how to cancel or adjust subscriptions, without requiring customer support contact.
  - Sam agreed strongly because support queues receive heavy inquiry volume whenever customers fail to anticipate impending renewal actions.
  - Lena asked how our scheduler prevents redundant messages if a background run fails partway through execution. Tom introduced an idempotency key generated per subscription period, ensuring an account receives only one renewal warning per cycle.

* Payment failure notifications:
  - Aisha reviewed the flow that dispatches alerts when a transaction attempt is declined by the merchant gateway.
  - Sam asked if notification templates can vary according to failure reasons. An expired payment card requires guidance distinct from a general decline or card authorization block. Expired instruments should guide users to the account payment settings area.
  - Tom noted gateway failure codes are inconsistent across card networks, but engineering can group codes into generic declines versus expired credentials, directing recipients to separate message variants.
  - Marco reminded the team that delinquency notices should avoid punitive phrasing. Language must remain professional and direct, stating plainly that workspace access pauses if outstanding balances remain unresolved.

* Subscription change receipts:
  - Priya stated that whenever an account administrator adjusts plan tiers or alters subscription commitments, an immediate summary notice must dispatch. The text should detail what changed and the exact instance the update applies.
  - Aisha asked if member additions warrant notices. Priya clarified that only workspace administrators require billing change summaries; invited colleagues receive basic workspace join invitations, not billing alerts.
  - Lena warned that when an account adds many teammates simultaneously, the system risks flooding the administrator with notices. Tom added batching logic so multiple seat updates collapse into one aggregated notice instead of triggering messages for individual additions.

* ticket TEMPLATE-render-error:
  - Sam found broken layout tags in customer notices where workspace names contained unusual characters.
  - Tom fixed the template engine to sanitize raw text before message generation.
  - Aisha checked with Marco about whether localized message templates are needed. Marco confirmed uniform language is acceptable for now, provided text encoding cleanly handles accents and non-standard letters without rendering corrupted text in recipient accounts.

* Queue health checks and operations:
  - Lena noted queue health checks need improvements. When outbound queues accumulate messages beyond normal thresholds, an alert must page on-call personnel. Recently, the delivery worker stalled due to an uncaught exception on an unroutable recipient record, leaving notices backlogged indefinitely until support intervened.

## Retention

This section governs how long our databases and log archives preserve customer information, as well as the technical procedures for purging records after account termination. Marco defines our data retention policies to balance privacy obligations against legal recordkeeping mandates. Aisha implements the scheduled purge workers that scrub customer message archives and profile details from our primary data store. Watch out for incomplete deletions across downstream systems, such as database backups, analytics pipelines, and application error logs. When an organization closes its account, our purge routine must safely wipe all associated team data without breaking relational integrity in our billing ledger. Aisha and Marco audit these automated purges to verify that customer records disappear cleanly. Marco reviews our archive deletion logs.

- Customer data is purged after a 365-day retention period. (Marco, 2026-06-11.) Why: Our first retention policy. (changed later, see below)
- Backups are kept for 30 days. (Marco, 2026-07-10.) Why: Cost of running it. (changed later, see below)
- Proposal from Sam (2026-07-31): VIP accounts are never purged.
  - Rejected by Marco (2026-08-07): Retention must apply to everyone; legal will not approve exceptions.
- Open question from Marco (2026-09-17): Is the purge period counted from the last payment, or from the day the customer became inactive?
- A warning email is sent 30 days before a customer's data is purged. (Marco, 2026-09-21.) Why: Gives customers time to export their data.

### Retention: notes from discussions

- Marco raised ticket SEC-LEGAL-ERASURE: privacy compliance requires absolute separation between customer conversation archives and financial ledgers. When an organization submits a formal erasure petition, we cannot touch tax records or payment receipts because statutory bookkeeping mandates require their preservation, yet their message history, channel threads, and shared attachments must be wiped clean across all environments.

- Tom flagged an issue in the prototype migration where cascade deletion rules almost purged customer payment history because the workspace identifier was directly coupled to invoice metadata. Aisha decoupled the database models so billing identity records can remain detached and anonymized while the message tables drop completely.

- Lena brought up cloud storage bucket lifecycle policies. Attachments uploaded into chat threads were being orphaned when the database metadata was purged before the storage bucket cleaner executed. There was an incident where channel files sat in buckets because the cleanup script failed mid-process and nobody received an alert.

- Aisha wrote a worker script to handle workspace data expungement, but the script ran out of memory on exceptionally large workspaces. It cannot run as an uninterrupted synchronous execution; it has to be broken into queued worker tasks that drain gradually to avoid bringing down production read replicas.

- Sam mentioned support gets frequent tickets from workspace owners asking if cold backups retain their deleted message threads. Marco confirmed that backups roll off automatically according to our operational snapshot lifecycle and cannot be surgically edited for one specific workspace without corrupting snapshot integrity. Sam wants standard macro responses written for support so agents stop escalating this question to legal.

- Ticket SEARCH-INDEX-PURGE: chat messages, pinned snippets, and direct message transcripts were lingering in our search cluster even after the relational database marked the tenant as dropped. Aisha configured the event stream consumer so that an erasure signal explicitly flushes the tenant documents from the search cluster.

- Tom brought up team activity logs. When an admin removes a member, that event exists in the activity feed. Marco decided that activity logs should persist for workspace admins while the workspace remains active, but if an individual member demands personal information erasure, the worker must scrub their display handle and email address into an irreversible cryptographic hash.

- Soft delete versus hard purge debate:
  - We currently set a deactivated flag on the workspace row.
  - Lena pointed out that soft-deleted teams were still being picked up by aggregation crons, throwing null pointer errors across ops dashboards.
  - Lena wants hard deletion after a safety buffer, but Aisha noted that support often receives panic tickets from customers who cancelled by accident and desperately need their channel conversations restored.
  - Sam agreed that a grace interval is vital for handling accidental customer cancellations, but emphasized that when an explicit privacy erasure request comes through support, the purge must execute immediately without waiting out any safety pause.

- Lena noticed thumbnail generation workers were storing cached avatar and image previews on local volume mounts on the preview service instances. Those cached previews persisted indefinitely even after the primary attachment records were purged. Tom opened ticket PREVIEW-CACHE-LEAK to ensure cache eviction calls fire across the image service fleet whenever an attachment deletion event is published.

- Sam brought up workspace export archives. When an administrator requests a full chat export, an archive package gets generated and saved in a temporary download bucket. If the workspace is subsequently deleted, does that export archive expire? Aisha confirmed that export download links expire automatically, but the archive files were lingering in the storage bucket. Lena added an expiration policy on the export bucket to automatically discard orphan archives.

- Marco raised the scenario where an external guest joins a channel. If the guest requests account erasure, does their departure break channel history for the host team? Aisha clarified that the messages remain attributed to an anonymized placeholder user so channel conversation flow remains coherent for the remaining team members, while all personally identifying profile data tied to that guest gets wiped from the database.

- Tooling and visibility gaps:
  - Support agents have no insight into background purge progress. Sam asked for an indicator inside the internal support portal so agents know whether a tenant purge is queued, running, or stalled without having to message Tom or Aisha.
  - Ticket WEBHOOK-LEAK: Tom noticed our webhook failure retry queue was logging raw payload text that included chat message excerpts. Aisha added a filter to scrub payload bodies before writing webhook errors to our logging aggregator so deleted customer data does not persist in developer monitoring tools.
  - Marco verified that payment history, country of residence, and tax identifiers must stay preserved for regulatory audits, but customer conversation data must never be replicated into the billing datastore under any circumstances.

## Privacy

Privacy covers our handling of personal data across the billing lifecycle, including customer access requests, consent tracking, and regulatory compliance. Marco leads our privacy posture and responds to formal regulatory inquiries, while Priya ensures our product flows honor user consent settings. Aisha maintains the export tools that compile personal records when customers exercise their statutory access rights. Watch out for unauthorized access to personal billing information through internal tools. Our administrative panels must restrict staff visibility so that teammates only view data necessary for their specific job duties. Aisha must ensure that export archives are encrypted at rest and transmitted securely to authenticated organization owners, preventing data leakage during compliance fulfillment. Marco conducts regular audits of internal employee access.

- We sign a DPA with Business customers on request. (Marco, 2026-05-07.) Why: Finance asked for it.
- ~~EU customer data is stored in the EU. (Marco, 2026-05-08.) Why: Matches what customers expect.~~
- Account deletion requests are completed within 30 days. (Marco, 2026-06-24.) Why: Feedback from the last cohort.
- Customers are emailed when an export is ready always. (Marco, 2026-06-25.) Why: Competitors do the same. (changed later, see below)
- ~~Data exports are available as CSV. (Marco, 2026-06-26.) Why: Finance asked for it.~~
- Proposal from Sam (2026-06-30): Exports stay downloadable forever.
  - Rejected by Marco (2026-07-06): Exports hold personal data; links must expire.
- Consent records are kept for 3 years. (Marco, 2026-07-06.) Why: Simpler to support. (changed later, see below)
- Update 2026-08-03 (Marco): Consent records are kept for 5 years. Why: Matches what customers expect.
- Update 2026-08-14 (Marco): Customers are emailed when an export is ready only for exports over 1 GB. Why: Simpler to support.
- Update 2026-08-20 (Marco): Account deletion requests are completed within 14 days. Why: Legal review.

### Privacy: notes from discussions

- Discussion on ticket PRIV-redact: Aisha found that Sentry was recording complete request payloads when payment attempts failed during checkout. Billing addresses, personal names, and postal details were visible in error breadcrumbs whenever address validation failed. Marco raised an immediate worry regarding data minimization. Aisha turned off breadcrumb logging for payment form components, but Tom pointed out that uncaught network exceptions might still catch raw payload data unless we scrub at the client boundary. Tom wants an automated check in our test suite to prevent regressions.

- Lena raised operational concerns about database replicas and cloud storage snapshots. When a customer submits an account erasure request, engineering runs a manual purge script against our primary billing database, but snapshots persist across cold storage. Marco clarified our regulatory boundaries: financial transaction history must stay preserved for tax audits, but associated personal identifiers like personal email handles, direct telephone lines, and avatar images should be severed from workspace records. Tom started work on an anonymization job that swaps individual customer names with generic placeholders while keeping the underlying company transaction record intact.

- Ticket BILL-scrub: Tom wrote an automated cleanup script to purge test accounts from our staging environment, but the script ran against the persistent staging instance and wiped customer simulation fixtures. Sam was blocked because support was investigating why an account administrator had multiple billing contact cards attached to one workspace. Support needs clear visibility into billing contacts, but Sam agreed that support teammates do not need access to full cardholder details or home addresses when resolving tickets.

- Tax documentation storage notes from Marco: Workspaces submitting tax exemption forms upload documentation through billing settings. These documents often include direct personal signatures, employer identification paperwork, and personal phone numbers. Currently these files go into an Amazon Web Services bucket where file paths use tenant identifiers without extra protection. Aisha proposed creating a private bucket with temporary signed download addresses. Lena noted that our background document generator will need dedicated identity credentials so worker nodes can assemble statements without exposing persistent access keys.

- Internal admin console permissions: Lena brought up that any engineer with console access can view historical billing addresses and customer contact information. Sam mentioned that customer support only needs the country code and city to diagnose gateway rejection codes. Marco requested field masking across the support dashboard so that staff members see masked fields by default, with an unmask action logged in our central security audit log. Tom created ticket SEC-mask to track this work.

- External vendor tracking scripts: Priya raised an alert about analytics trackers running on payment collection pages. A vendor tracking package was collecting event payloads on checkout screens, sending abandoned field metadata to an external analytics platform. Tom stripped the tracking package from the payment checkout bundle. Aisha added a linting rule to ensure external tracking libraries cannot load on screens that handle payment instruments.

- Ticket SEC-purge: Sam asked what happens when a workspace member requests data removal through support. Zendesk tickets currently retain conversation threads and uploaded receipts without an automated cleanup process. If a customer demands complete removal, our support software retains the ticket record. Marco confirmed that we need a documented process between support and engineering to manually sanitize closed support threads, redacting personal identity details while retaining transaction identifiers.

- Logging concerns from Lena: Datadog log aggregations showed gateway webhook payloads for declined charges printing raw response headers into standard out. Tom added filtering rules to the logging agent, but Aisha wants a recurring audit to make sure webhook payload alterations do not bypass these filters in future releases.

## Security

Security encompasses the protection of payment tokens, API credentials, billing databases, and administrative controls across our financial infrastructure. Tom and Aisha manage application security hardening, while Lena manages employee access permissions to external billing portals. Marco reviews our security documentation to ensure we uphold regulatory and contractual confidentiality standards. Watch out for credential exposure in source code repositories and overly permissive service account keys. Because billing services interact with highly sensitive payment details, we must strictly isolate billing secrets from our general application environment. Tom must ensure that all communication with the billing provider uses mutual authentication, and Aisha must verify that administrative actions require multi-factor verification and generate tamper-proof audit trails. Tom reviews key rotation logs.

- Audit logs are kept for 1 year. (Marco, 2026-05-18.) Why: Finance asked for it. (changed later, see below)
- Application logs may not contain personal data. (Marco, 2026-06-16.) Why: Feedback from the last cohort. (changed later, see below)
- Audit logs are visible on Business only. (Marco, 2026-06-16.) Why: Feedback from the last cohort.
- Passwords have at least 10 characters. (Marco, 2026-06-29.) Why: Legal review. (changed later, see below)
- Sessions time out after 24 hours of inactivity. (Marco, 2026-06-30.) Why: Competitors do the same. (changed later, see below)
- Two-factor authentication is optional for everyone. (Marco, 2026-07-09.) Why: Competitors do the same. (changed later, see below)
- Update 2026-07-14 (Marco): Audit logs are visible on all paid plans. Why: Legal review.
- Update 2026-07-28 (Marco): Two-factor authentication is required for account owners only. Why: Competitors do the same.
- Update 2026-08-14 (Marco): Sessions time out after 12 hours of inactivity. Why: Legal review.

### Security: notes from discussions

Aisha brought up card token storage again after reviewing ticket SEC-TOKEN-ISOLATION. Application server memory previously handled processor tokens during subscription setup. Aisha wants strict client-side field mounting where card data routes directly to the processor vault without traversing our chat application backends. Marco agrees because our PCI compliance perimeter expands dangerously if tokens pass through chat gateway containers.

Discussion on internal admin tooling permissions. Sam raised an alert because support engineers could view customer billing tabs while troubleshooting chat disconnect problems. Sam requested hard role separation so support staff cannot view stored payment identifiers, billing contacts, or collection records unless temporary elevation is granted by security leads. Tom created ticket SEC-RBAC-CONSOLE to detach chat channel administration rights from payment management rights. Marco stressed that a workspace owner in the chat product must not automatically inherit billing owner capabilities if an enterprise organization designates an independent finance controller.

Webhook validation discussion between Tom and Lena. When Lena rotated environment secrets in our cloud secret manager under ticket OPS-KEY-ROTATION, inbound payment processor webhooks failed validation silently. Tom pointed out that the ingestion service lacked alert monitors for signature rejections. We need Datadog alerts triggering whenever signature mismatches occur in rapid succession. Aisha noted that inbound webhook endpoints must verify cryptographic signatures against our processor public key and enforce replay defense by comparing event timestamps against internal clocks. If an event timestamp shows excessive drift or has been processed previously, the parser must drop it immediately.

Logging and telemetry leak concerns. Aisha discovered that exception handlers in our error reporting tool captured customer billing profiles, including cardholder names and expiration details, following network timeouts with the processor. Lena deployed scrubbing patterns in the logging pipeline to redact payment metadata before records leave our private network. Ticket SEC-LOG-LEAK is closed, but Lena wants recurring pipeline audits to ensure new attributes logged by backend engineers do not bypass filters.

Marco raised legal requirements around deletion requests under privacy regulations. When a workspace requests total organization deletion, our data scrubbing jobs purge team chat messages, media attachments, and channel histories. However, Marco explained that statutory retention mandates force us to preserve transaction histories, settlement records, and tax identifiers. Aisha suggested splitting our storage topologies completely: team chat operational stores live in one cluster with automated destruction pipelines, while financial ledger databases sit in an isolated infrastructure environment protected against mass deletion routines. Tom drafted ticket ARCH-LEDGER-ISOLATION to ensure database destruction scripts run exclusively against chat stores without touching ledger partitions.

Session management for sensitive billing interactions. Sam reported that users leave billing tabs open in shared conference rooms, leading to unauthorized plan adjustments. Aisha and Tom evaluated requiring re-authentication via password or identity provider redirect whenever an administrator accesses payment methods or invoice settings. Marco approved the friction, arguing that workspace financial controls warrant explicit identity confirmation regardless of active chat sessions. Lena will configure our authentication proxy to issue dedicated, temporary session grants strictly scoped to financial management routes.

Tom brought up tenant isolation within caching layers under ticket SEC-CACHE-LEAK. When Redis caches team metadata, billing status flags sit beside channel participant arrays. Tom worried a cache key collision or malformed query could expose billing profile identifiers to unprivileged workspace users querying channel state. Aisha suggested moving all billing cache keys to an independent Redis database instance with distinct authentication credentials. Lena noted this adds operational overhead, but Marco backed the separation because cached entitlement data must never bleed between distinct enterprise tenants.

Priya noted concerns from enterprise buyers about automated procurement systems querying our usage endpoints. Aisha is designing personal access tokens specifically restricted to billing exports, tracked under ticket SEC-API-TOKENS. These tokens must never carry chat read or write permissions. Marco emphasized that audit logs must record every token generation event, including originating internet protocol addresses and user agents, so our team can provide evidence during enterprise vendor security reviews.

## Support

Support outlines the tooling, escalation paths, and operational procedures Sam's team uses to resolve customer billing inquiries and technical disputes. Sam sets customer response workflows, while Aisha builds internal troubleshooting views inside the customer support console. Priya coordinates with support to identify confusing billing flows that generate high ticket volumes. Watch out for support workflows that require manual database intervention from engineering. When support teammates lack adequate self-service tooling for common billing adjustments, engineering becomes a bottleneck, slowing response times for paying customers. Aisha must provide Sam with safe, auditable admin controls, while Sam must ensure the support team documents recurring billing issues so product and engineering can fix the underlying software bugs. Sam maintains internal documentation for billing escalations.

- Support answers Business customers within 4 hours. (Priya, 2026-05-12.) Why: Finance asked for it. (changed later, see below)
- Proposal from Sam (2026-05-19): Support answers on weekends for Business.
  - Rejected by Priya (2026-05-19): Not staffed for it this year.
- Business customers get 5% of the monthly fee as credit for each hour of downtime beyond the SLA. (Priya, 2026-05-28.) Why: Simpler to support.
- Support answers Pro customers within one business day. (Priya, 2026-05-28.) Why: Competitors do the same.
- Proposal from Sam (2026-06-25): Pro support moves to a shared Slack channel.
- Billing incidents are posted on the status page within 30 minutes. (Priya, 2026-07-09.) Why: Legal review. (changed later, see below)

### Support: notes from discussions

- Sam opened ticket BILL-AUTH-MISMATCH after an incident where support agents could not tell why an organization was marked suspended while the payment gateway showed active status. Agents escalated directly to Tom during off-hours, which pulled engineers away from roadmap work. Sam wants a dedicated status indicator inside the internal customer admin tool that reflects the gateway state without requiring engineers to inspect the raw production database.

- Tom replied on the ticket that the system state is divided between the chat cluster and the billing database. Until Aisha finishes the event ingestion deduplication refactor, support has to check the event log manually. Aisha noted that the ingestion queue gets backed up whenever the payment platform sends a burst of subscription lifecycle updates, leading to stale account states on the support dashboard.

- Marco chimed in on ticket LEGAL-DATA-ACCESS regarding customer support reps looking up stored payment details. Support should never have access to card tokens or stored billing addresses in plain text. Marco requested audit logging for any internal lookup where a customer billing profile is viewed. Lena confirmed that ops can route those audit events into the centralized logging pipeline, but Tom cautioned that this might introduce latency when loading customer records in the internal admin tool.

- Discussion between Priya and Sam regarding customer downgrade requests. When an organization administrator writes in asking to step down their subscription tier, support currently instructs them to complete the self-service flow. Sam thinks this creates unnecessary friction because customers expect an agent to handle the downgrade directly. Priya noted that allowing support agents to execute tier downgrades manually introduces edge cases with workspace permissions and active product features that the service cannot reconcile smoothly.

- Lena added notes from the ops meeting: support is receiving high ticket volume regarding temporary card authorization entries that appear on customer statements when an organization updates its billing method. Aisha identified that the payment gateway initiates an authorization check to validate the card, which causes confusion. Support lacked clear guidance on how to explain this, so agents were giving inconsistent answers. Sam requested a standardized response template and an admin badge so agents can identify these temporary authorization checks immediately.

- Ticket BILL-CANCEL-STUCK: An organization administrator attempted to close a team workspace while a transaction was still pending. The billing service entered a failure state that prevented the customer from exporting team conversation records. Sam requested an emergency intervention from Aisha to unlock the workspace manually. Tom suggested decoupling the data export utility from subscription standing, but Marco raised concerns regarding legal compliance requirements after an organization stops paying. Priya will coordinate with Marco and Sam to align on the operational steps.

- Inconsistencies between support documentation and the billing management interface. Sam pointed out that when an administrator invites a colleague, the active membership total increments immediately, but the billing management preview does not update until the scheduled billing cycle completes. Customers assume they are being charged unexpectedly and contact support with urgent inquiries. Lena suggested adding an informational message on the team administration screen, while Priya prefers prioritizing a fix to the preview synchronization logic.

- Aisha documented concerns about support agents modifying customer subscription status through a direct database console. This practice bypasses the event pipeline entirely, meaning that internal metrics do not reflect the change and the core chat application continues running under outdated account settings. Aisha asked ops to remove write access for support staff on the billing replica. Lena agreed and configured a restricted credential that only permits read access. Sam acknowledged the operational risk but emphasized that without adequate tooling in the internal portal, escalations to engineering will continue to grow.

## Changelog

- 2026-06-01 (Marco, Privacy): We sign a DPA with any paying customer on request. Why: Feedback from the last cohort.
- 2026-06-12 (Priya, Plans): Business accounts get 3000 API requests per minute. Why: Feedback from the last cohort.
- 2026-06-25 (Priya, Plans): Accounts can be paused for up to 3 months. Why: Feedback from the last cohort.
- 2026-06-25 (Priya, Support): Support answers Business customers within 2 hours. Why: Competitors do the same.
- 2026-06-26 (Priya, Support): Support answers Pro customers within 8 business hours. Why: Cost of running it.
- 2026-06-29 (Priya, Tax): US sales tax is collected in states where we have nexus. Why: Feedback from the last cohort.
- 2026-06-29 (Priya, Tax): Prices on the pricing page are shown including VAT for EU visitors. Why: Matches what customers expect.
- 2026-06-30 (Priya, Pricing): A Pro seat costs $14 per month. Why: The first cohort converted well at the old price; churn stayed flat.
- 2026-07-02 (Priya, Refunds): A payment is refunded in full within 14 days of the payment, and not after. Why: Abuse of the 30-day window.
- 2026-07-06 (Priya, Pricing): Existing customers keep their price for 12 months after a price change. Why: Simpler to support.
- 2026-07-06 (Marco, Notifications): Marketing emails need double opt-in. Why: Feedback from the last cohort.
- 2026-07-09 (Priya, Seats): Guests are free up to 10 per account. Why: Finance asked for it.
- 2026-07-10 (Marco, Privacy): EU customer data is stored in Frankfurt only. Why: Matches what customers expect.
- 2026-07-20 (Priya, Support): Business customers get 10% of the monthly fee as credit for each hour of downtime beyond the SLA. Why: Simpler to support.
- 2026-07-23 (Priya, Plans): Pro accounts get 1000 API requests per minute. Why: Cost of running it.
- 2026-07-23 (Marco, Security): Audit logs are kept for 2 years. Why: Competitors do the same.
- 2026-07-23 (Priya, Discounts): Nonprofits get 30% off. Why: Legal review.
- 2026-07-27 (Priya, Payments): We bill in USD and EUR. Why: Matches what customers expect.
- 2026-07-27 (Priya, Plans): Business accounts get 2500 API requests per minute. Why: Legal review.
- 2026-07-27 (Marco, Security): Application logs must mask personal data. Why: Simpler to support.
- 2026-07-28 (Priya, Invoices): Pro invoices are due 15 days after issue; Business invoices 30 days after issue. Why: Pro customers pay by card anyway; shorter terms cut risk.
- 2026-07-30 (Priya, Invoices): Invoice numbers start with the prefix SK-. Why: Matches what customers expect.
- 2026-08-10 (Priya, Discounts): A customer earns at most 5 referral credits a year. Why: Simpler to support.
- 2026-08-10 (Marco, Security): Passwords have at least 12 characters. Why: Legal review.
- 2026-08-12 (Priya, Seats): A Pro account has at most 100 seats. Why: Competitors do the same.
- 2026-08-12 (Priya, Seats): A Business account has at least 10 seats. Why: Simpler to support.
- 2026-08-13 (Marco, Notifications): SMS is sent through MessageBird. Why: Simpler to support.
- 2026-08-17 (Marco, Notifications): Every billing email includes the company address and a link to the privacy policy. Why: Feedback from the last cohort.
- 2026-08-18 (Priya, Plans): Cancelling can take effect immediately on request. Why: Matches what customers expect.
- 2026-08-19 (Marco, Notifications): Payment receipts are emailed to the billing contact and the account owner. Why: Feedback from the last cohort.
- 2026-08-20 (Priya, Payments): We accept cards and SEPA debit. Why: Legal review.
- 2026-08-21 (Priya, Dunning): Failed charges are retried 1, 4 and 10 days after the failure. Why: Card issuers decline fewer retries when they are spaced out.
- 2026-08-25 (Priya, Support): Billing incidents are posted on the status page within 15 minutes. Why: Competitors do the same.
- 2026-08-31 (Marco, Retention): Customer data is purged after a 180-day retention period. Why: Data minimisation review.
- 2026-09-03 (Marco, Privacy): Data exports are available as CSV and JSON. Why: Matches what customers expect.
- 2026-09-03 (Priya, Plans): Free plan history is kept for 90 days. Why: Competitors do the same.
- 2026-09-03 (Marco, Retention): Backups are kept for 35 days. Why: Finance asked for it.
- 2026-09-07 (Priya, Invoices): A reminder is sent 5 days before an invoice is due. Why: Matches what customers expect.
- 2026-09-07 (Priya, Tax): EU reverse charge applies to EU businesses with a validated VAT ID. Why: Legal review.
- 2026-09-17 (Priya, Refunds): A monthly payment is refunded in full within 14 days, an annual payment within 30 days, and not after. Why: Annual is a large payment.
- 2026-09-17 (Priya, Payments): We bill in USD, EUR and GBP. Why: Matches what customers expect.
- 2026-09-18 (Priya, Seats): When seats are removed mid-period, the account gets credit for them, prorated by whole weeks left (7 days each); a partial week gets no credit. Why: Daily proration caused tiny credits and support tickets.
- 2026-09-25 (Priya, Seats): A Business account has at least 5 seats. Why: Legal review.
- 2026-10-01 (Marco, Retention): Backups are kept for 30 days. Why: Competitors do the same.

