# RFC-011: Partner program

Status: In review | Author: Sam | Created: 2026-07-22

## Summary

Priya and Lena asked support to write up how we handle external referrers and boutique consultancies who bring their clients onto our platform. Right now support is drowning in manual tickets whenever a systems integrator wants to onboard a client account or configure billing handoffs. Marco flagged that our existing service terms do not cover third parties managing workspace settings on behalf of another company. Tom and Aisha started building a basic portal in our admin console, but engineering paused work until we agree on the workflow between support and ops. This draft outlines how we qualify these external firms, route their onboarding requests through Stripe and our internal dashboard, and hand operational issues over to Lena.

## Partners

Support has seen a steady rise in outreach from independent consultancies, IT deployment shops, and software advisors. These firms handle communication rollouts for growing organizations and want a single direct line to our billing team. In the past, consultants would register using their own corporate mailboxes, set up client workspaces, and then walk away, leaving the actual workspace owner locked out of subscription settings. That caused endless confusion, charge disputes, and messy ownership transfers that fell entirely on support.

To stop that churn, we need clearer boundaries for these external collaborators. Marco drafted an addendum covering shared administration, client confidentiality, and data governance. When a systems integrator signs that addendum, Lena reviews their business registry details in our compliance tool before we grant elevated privileges in the back office. This vetting prevents fly-by-night operators from claiming authority over client workspaces.

Priya wants us to categorize these collaborators based on how deeply they integrate with our software. Some consultancies only make warm introductions and step back immediately, whereas technical consultancies maintain administrative control over workspace chat channels and user provisioning for an extended engagement. For the technical group, Aisha has been testing scoped delegation tokens inside our backend database. This allows an approved consultant to manage team directories without having access to the client company card data or payment receipts.

Lena will oversee the operational pipeline in our customer management software, while support remains responsible for day-to-day configuration hurdles. If a consultancy loses its standing or breaches Marco's confidentiality terms, Lena can flip one toggle in the admin console to sever all delegated workspace ties instantly. That protects client data without requiring support to untangle complex permission trees by hand.

## Partner signups

When an external consultancy or advisor decides to join this initiative, they submit an intake form through our public documentation site. That submission generates an onboarding ticket in our queue and pings Lena for business verification. Tom wired the intake webhook directly into our staging database so that Marco's legal addendum attaches automatically for digital execution. Once the consultant completes verification, Aisha triggers an invite token that lets them access our dedicated administrative environment. We intentionally keep this flow gated rather than automated so support can inspect each setup and verify client domain ownership before granting elevated rights. The established guidelines governing qualification and intake requirements are detailed in the rules below.

- Partner signups get a 30-day trial.

## Tracking

Tracking these relationships across our systems has historically been messy because we relied on manual notes in support threads. Aisha created dedicated database tables linking collaborator accounts to each individual client workspace identifier. When a client signs up through an approved referrer link, Tom captures the unique referrer token at registration and writes it directly to the customer record in our primary database.

Lena pulls this data into our operational warehouse using an automated sync script. From there, our internal admin dashboard displays every active link between external consultancies and client accounts. Support uses this dashboard daily to confirm whether an incoming ticket from a consultant has legitimate authority to request workspace modifications or billing ownership shifts.

If an engagement concludes, the workspace administrator can revoke access from their settings page, which clears the database association immediately. Tom also added an audit log stream so support and Marco can review who initiated changes to subscription tiers or workspace seats. Lena conducts a routine monthly review of all linked accounts to flag stale connections where a consultant has not logged into the client workspace for an extended stretch.
