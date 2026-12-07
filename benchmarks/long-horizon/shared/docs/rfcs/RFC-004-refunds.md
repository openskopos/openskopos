# RFC-004: Refund policy

Status: Accepted | Author: Priya | Created: 2026-05-16

## Summary

We are formalizing how our team handles return requests because decisions currently depend on whoever answers the ticket. Sam flagged that front-line agents make judgment calls without clear guardrails, which causes friction when Marco reviews customer complaints later. Meanwhile, Lena is struggling to reconcile adjustments in our accounting systems because agents grant exceptions manually without leaving paper trails. This document outlines responsibilities across support, legal, and engineering so Tom and Aisha can build proper admin tooling. Our goal is to replace ad hoc supervisor overrides with an established company procedure that keeps our customer records clean and compliant.

## Context

When our chat and billing workspace product launched, ticket volumes were low enough that anyone on the team could jump in and resolve a customer dispute. As customer adoption increased across our plans, that informal approach fell apart. Sam walked through the support queue with me recently and pointed out that reps spend significant time debating edge cases in internal team chats. Reps often give in just to close stale tickets, which creates inconsistencies when another administrator from the same company opens a new ticket later.

Marco brought up that our posted terms give customers vague expectations about who qualifies for an exception, leaving us exposed when angry team admins threaten chargebacks. Furthermore, Lena frequently untangles manual overrides executed directly in our payment processor dashboard during accounting reconciliation. Because these adjustments bypass our internal backend, our core database loses sync with actual merchant balances, making financial reporting a headache for operations.

Tom and Aisha previously built an internal tool for support leads, but without clear scope boundaries, nobody knows when an agent should press the button or escalate. Tom also pointed out that without strict permission checks, an accidental click triggers an immediate adjustment that cannot be undone. We need this policy written down so engineering can code explicit approval thresholds into the portal, while Sam gets a dependable standard to train current reps and future onboarding cohorts. Marco reviewed the broad structure and agreed that formal guidelines will significantly reduce our legal exposure.

## Policy

Our approach to exceptions balances customer satisfaction with operational sanity. Support reps should not feel pressured to issue concessions simply to defuse contentious conversations, nor should customers experience arbitrary outcomes based on the agent assigned to their case. Marco and I agreed that clear criteria must govern when an account qualifies for a return, when a supervisor must step in, and when an issue belongs strictly to legal.

The rules below define the baseline terms enforced by our team and our software. Support personnel must follow these guidelines without deviation unless an authorized lead grants an explicit waiver in writing. Tom and Aisha will enforce these parameters directly within the admin interface to prevent accidental mistakes.

- Full refund within 30 days of payment; nothing after that.

## Abuse handling

A major weakness in our current setup is our inability to identify serial requesters who spin up workspaces, use our team collaboration features heavily, and then demand their payment back. Sam noted that certain organizations submit tickets repeatedly under different administrator names, exploiting the fact that our agents treat each ticket as an isolated event.

To counter this, Lena is working with Aisha to deploy behavioral alerts in our back office system. When an account exhibits suspicious behavior, such as repetitive disputes or sudden member removals right before filing a claim, the admin panel will lock the self-service return pathway and route the ticket to a specialized queue. Lena will review the account history alongside merchant gateway logs to see if previous transactions were disputed.

If a customer initiates a formal dispute or threatens legal action during a conversation, the support representative must immediately stop negotiating. Marco requires that all communication cease as soon as formal dispute mechanisms are invoked, as outside financial networks take over the conversation at that stage. The agent must attach relevant conversation transcripts to the ticket and transfer ownership to Marco and Lena.

Aisha will also implement an account tag that prevents future adjustments if a team has an unresolved dispute history. This stops bad actors from cycling through reps in search of someone lenient. Tom will ensure that our logs capture every failed attempt and manual review, providing an audit trail if Marco needs to defend our position against external claims.

## Support workflow

When a return request arrives in our support helpdesk, the assigned agent must verify the customer identity against our workspace database. The rep needs to inspect the workspace activity log to understand the context of the ticket and check whether technical platform issues contributed to the user grievance.

If the situation meets standard criteria, the agent opens our internal billing console. Tom built a confirmation prompt that requires the rep to select an authorized justification category before proceeding. Submitting this form triggers a backend sync, logs the event for Lena, and inserts an audit note directly into the helpdesk ticket.

If the ticket falls outside standard parameters, the agent must not reject it bluntly or promise an exception. Instead, the rep escalates the conversation to Sam through our internal review queue. Sam evaluates the case notes and coordinates with Lena if payment gateway status needs manual verification. When a determination is reached, Sam updates the internal thread and instructs the agent to send our approved response template. Any edge case involving potential contractual breach goes straight to Marco, while product defects get tagged for Aisha and Priya to review during sprint planning.
