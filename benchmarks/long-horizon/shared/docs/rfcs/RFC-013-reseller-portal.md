# RFC-013: Reseller portal

Status: Accepted | Author: Priya | Created: 2026-09-18

## Summary

We are seeing operational strain because external consultancies manage client accounts through manual workarounds. Lena currently handles spreadsheet submissions by hand, and Sam reports an influx of helpdesk tickets from external administrators who lose account access. This proposal defines a dedicated interface allowing approved consulting firms to provision client accounts, manage client configurations, and view distributions directly. Marco requires formal compliance checks before Aisha and Tom start building, and we need to eliminate manual interventions across billing operations. The baseline requirements are documented in the rules below.

- Resellers sign customers up through the partner portal (signup source 'reseller').

## Agencies

External consultancies and IT service firms onboard their clients into our chat product using awkward workarounds. Typically, an outside consultant registers a workspace using their corporate domain, transfers ownership to client leadership, and asks Sam to keep their account attached to configure channels, permissions, and bots. When client staffing shifts, the external consultant gets locked out, generating urgent helpdesk escalations that Sam untangles manually.

Lena has documented that our manual provisioning pipeline consumes excessive operational time each week. Outside consultancies want to manage multiple client environments from one central view without re-authenticating or maintaining separate credentials for each customer. Furthermore, Marco flagged significant compliance liability with our current informal workflow. When an outside firm retains administrative privileges without explicit customer consent records, we risk data privacy issues across confidential chat rooms.

After reviewing directory services with Tom, Aisha confirmed that we lack a clean separation between external administrators and regular workspace members. Under this proposal, an approved external firm submits an authorization request to our team. Once Marco signs off on their corporate entity and compliance questionnaire, Lena grants them permission to link client spaces. This gives outside administrators delegated access without consuming seats or inflating active member statistics on customer workspaces.

Tom noted that external IT firms also want visibility into contract renewals so they can assist clients with tier transitions. Today, because they lack a formal dashboard, they repeatedly message Lena asking about customer account standing and subscription health. Shifting these firms into a structured model will eliminate repetitive support questions, protect customer data integrity, and allow Lena and Sam to refocus on our core user base.

## Portal

The proposed interface gives approved organizations a unified console to oversee client deployments. Aisha and Tom evaluated whether to build this inside our existing application or spin up a separate internal service. We agreed on a dedicated standalone frontend that communicates with our core billing and identity services via authenticated backend routes. This separation prevents cluttering our regular chat client with administrative tools that standard teams never need to see.

When an approved firm logs in, the console presents a directory of associated client spaces. An administrator can provision a fresh customer tenant, select the designated tier, and assign initial configurations. Tom is adding permission scopes so external administrators can manage settings, configure bots, and invite customer staff without having access to view private message histories. This directly addresses Marco’s requirement regarding customer confidentiality.

Lena will manage access approvals through our ops tool. When an external firm submits an intake request, Lena verifies their business documentation, checks tax records, and clicks an approval button that generates their initial console token. If a client terminates their relationship with an outside firm, the client owner can revoke external administrative access with one click from their workspace settings, instantly terminating the console connection.

Sam requested that the console include an export log of administrative actions. External firms frequently change user permissions or disable channels, prompting confused client members to contact our support team. With comprehensive activity auditing, Sam can direct customers to their external provider rather than spending engineering time investigating mysterious configuration shifts. Aisha has mapped out the database schema for these audit events and plans to store them alongside our standard activity records.

## Payouts

Disbursements to eligible firms currently involve manual reconciliation between spreadsheets and our bank portal, which Lena handles with significant effort. Under the new workflow, financial operations will move into an integrated processing service. External firms will supply their banking details, tax forms, and corporate identification directly through an onboarded compliance flow. Marco must approve the submitted tax documentation before any balance disbursement triggers.

Tom and Aisha will implement webhook listeners to track disbursement statuses and record settlement confirmations in our ledger. If a bank transfer fails due to invalid routing numbers or an unverified corporate account, the system flags the issue in Lena’s queue and alerts the external firm to update their banking profile.

Sam noted that firms frequently ask when their earnings will be released. Rather than routing these inquiries through general helpdesk channels, the console will display transfer histories, pending verification statuses, and clearing states. This automated status tracking removes our team from routine payment updates. Lena retains manual override capabilities in the ops console to freeze distributions if Marco flags legal disputes or terms-of-service violations involving a specific firm.
