# RFC-002: Free trials

Status: Accepted | Author: Priya | Created: 2026-05-23

## Summary

Priya here with an operational proposal for our workspace evaluation period. Aisha and Tom have been wrestling with messy customer state transitions in our core database, while Lena spends considerable time reconciling account events in Stripe against production databases. Meanwhile, Sam reports that customer support tickets spike whenever prospective team leads suddenly lose workspace access without clear context. Marco has reviewed our terms regarding access termination. This document establishes how we handle workspace creation, automate provisioning, and enforce transitions into paid accounts or locked states. Our goal is getting the engineering and operations teams aligned before Aisha starts building the updated state machine.

## Motivation

Our current approach to customer evaluations has created severe friction across engineering, support, and finance. When an admin signs up, the backend sets an ambiguous status flag in the main database. Tom noted that worker jobs often fail to evaluate whether an account still has active access, which lets teams continue chatting and storing attachments indefinitely without a payment method on file. Lena discovered numerous unmonitored workspaces consuming infrastructure resources, forcing her to run cleanup scripts manually.

From the customer side, the experience is equally confusing. Sam points out that support ticket volume surges whenever a workspace abruptly locks out team members. Because the app provides no clear status banners, team leads assume the service is broken and contact support in frustration. Sam's agents end up toggling account flags in the internal admin tool to grant temporary access. This manual intervention is error-prone, disrupts support workflows, and creates audit gaps that Marco warned us about during our legal review.

We need one unified lifecycle managed by our core service rather than ad-hoc background scripts. Aisha needs a clear contract for the account state machine so the application handles transitions gracefully, showing clear prompts to admins while restricting feature access cleanly. Automating this flow protects our infrastructure, eliminates repetitive tasks for Lena, and relieves Sam's team from acting as human gatekeepers for expiring workspaces.

## Design

Aisha and Tom will introduce an evaluation status model to our primary application database, replacing the legacy boolean flags. When an admin creates a new workspace, the backend assigns this evaluation status automatically and synchronizes the account identifier with Stripe customer records. Tom will implement background workers that evaluate account eligibility on a scheduled cadence, triggering state changes when the evaluation finishes without a registered payment method.

If an admin adds a card, the service transitions the workspace into an active paid tier through standard checkout webhooks. Lena requested that we maintain strict webhook idempotency, so Aisha is adding verification to prevent duplicate events from triggering conflicting account states. If no payment method is submitted before the evaluation concludes, the account enters a restricted mode where chat history remains readable but message posting and file uploads are disabled. Sam requested that team members see an explanatory banner directing them to their workspace admin, rather than an unhelpful error screen.

Marco has verified that our revised account terms match this lifecycle transition. The engineering team will track these operational events through our centralized logging platform, allowing Lena and Sam to inspect account states without direct database access. This structure ensures clean separation between billing status and product authorization across all microservices. The specific conditions, tier allowances, and transition parameters governing this workflow are detailed in the rules below.

- Trials are two weeks.

## Reminders

Before Aisha deploys the updated state machine, the team must align on our operational procedures. Lena needs to ensure all existing workspaces currently in an ambiguous state are mapped into the new schema without breaking active chat sessions. Sam should brief the support agents on the updated internal dashboard views so they can guide workspace admins who request assistance during their transition. Marco emphasized that any communication regarding account lockout must strictly follow our standardized notice guidelines to maintain legal compliance. Tom will configure automated alerts to monitor failed webhook deliveries between Stripe and our billing gateway. The exact schedule, notice criteria, and timing thresholds for these operational events are set out in the rules below.

- Trial reminder: 3 days before the end.

## Risks

Our main technical risk involves database migration locks. Aisha noted that converting existing workspace records to the new evaluation status could cause lock contention on the accounts table, potentially stalling ongoing chat traffic during peak usage times. Tom plans to execute this backfill in small, throttled batches to mitigate downtime.

Another risk centers on billing integration resilience. If webhook deliveries fail or arrive out of sequence, workspaces might become restricted prematurely even after an admin has submitted valid payment information. To address this, Lena is setting up monitoring on our event queue, while Aisha is implementing a grace state that permits read and write access while payment confirmation resolves.

Operationally, Sam is concerned that restricting access might trigger an influx of support tickets from confused users. If an admin is away when the workspace locks, the entire team could find their conversations blocked without knowing why. Clear interface banners for regular team members are essential to minimize this burden on support. Marco also cautioned that failing to preserve workspace data after an account locks could expose us to compliance liabilities if the customer later decides to activate a subscription.
