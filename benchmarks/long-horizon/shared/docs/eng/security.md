# Security baseline

Author: Marco | Created: 2026-07-10

## Scope

This document outlines security requirements across our company systems, focusing on customer data handling, product infrastructure, and the billing stack. Marco drafted this after several Enterprise procurement teams asked about our posture, and following conversations with Lena on ops administration and Tom on database access. It applies to every person touching our production environments, internal administrative consoles, support consoles used by Sam, and external service accounts linked to payment processors.

Our team chat services, core database clusters, deployment pipelines managed by Aisha, and telemetry pipelines fall directly under these requirements. We also include developer machines, code repositories, and shared credential vaults used by engineering. Product experiments managed by Priya must clear these requirements before connecting to real billing records or message archives.

Customer trust depends on keeping billing records separated from open internal tooling. In the past, support team members occasionally had broader console permissions than needed to resolve customer card declines or subscription adjustments. We are formalizing access so that only specific authorized tooling can reach underlying processor tokens or account histories. Contracting terms now routinely require us to show clear boundaries between general workspace chat activity and sensitive payment pathways.

## Accounts

Lena and Aisha overhauled our directory setup to ensure company logins stay tied to single sign-on with hardware keys where required. Sam flagged that seasonal support staff previously took too long to deprovision, so ops now handles offboarding through a consolidated checklist rather than manual dashboard removals. Every employee uses our approved password manager, and sharing credentials through team chat is prohibited. For administrative access to billing consoles and infrastructure clusters, engineers must use individual credentials rather than shared root logins. Specific baseline requirements for identity verification, session timeouts, and credential rotation are detailed in the rules below.

- Passwords have at least 10 characters.
- Two-factor authentication is optional for everyone.
- Sessions time out after 24 hours of inactivity.

## Audit logs

Tom built centralized logging hooks across our billing gateway and customer management endpoints so that any record access generates an immutable trail. Priya requested clear attribution for plan changes and manual overrides, ensuring we can reconstruct who altered a customer record when disputes arise. Support queries into message histories or payment statuses must register the staff identifier and ticket reference. Lena monitors pipeline delivery to our storage archive, while legal conducts periodic sample checks for vendor compliance. Details governing log capture coverage, storage locations, and automated review cadences are set out in the rules below.

- Audit logs are kept for 1 year.
- Audit logs are visible on Business only.
