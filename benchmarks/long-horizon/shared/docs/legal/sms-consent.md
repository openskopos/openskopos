# SMS consent

Author: Marco | Created: 2026-08-07

## Rule

Before Tom or Aisha deploy the updated billing settings panel, we must ensure consent capture matches regulatory standards for cellular messaging. Priya asked for the legal threshold regarding checkout checkboxes and profile settings. We cannot send text notifications without explicit opt-in captured during signup or inside workspace preferences. Lena and I want this fully locked down before rollout. The specific requirements and mandatory language appear in the rules below. Review these items prior to altering the database schema for carrier consent flags.

- No SMS to the EU. Any notification, no exceptions.

## Background

Sam raised concerns after multiple workspace owners contacted support confused about receiving carrier alerts regarding billing changes and subscription renewals. Customers assumed their telephone contact detail was strictly collected for account recovery, not automated billing updates. This created friction with account administrators who felt caught off guard. When Lena investigated our vendor logs, we realized that historical signups had their mobile contact entries ported into our system without an unambiguous affirmative checkbox.

Priya and I reviewed the signup flows in Figma alongside Tom to identify where the breakdown occurred. Previously, the team prioritized reducing checkout friction, so phone entries collected during card verification were automatically marked as cleared for operational messaging. Legal counsel from our carrier liaison confirmed that operational billing notices still require deliberate authorization. Even when team administrators enter contact details during workspace creation, carrier guidelines treat unsolicited billing alerts as violations unless proof of agreement is logged.

Aisha audited our user tables and discovered that our consent timestamps were incomplete, making it impossible to defend against potential carrier compliance inquiries. Lena noted that failure to document affirmative agreement risks carrier filtering, which would block urgent account alerts from reaching customers. Sam also mentioned that support tickets spike whenever an unprompted message reaches an owner who never opted in. Moving forward, Priya is coordinating with Aisha to overhaul our preference center so every customer profile has an immutable audit log tracking affirmative agreement. Lena will verify that our external messaging platform respects these flags across every environment.

## Provider

Lena coordinates directly with our carrier messaging provider regarding brand registration and campaign compliance. Our external vendor requires us to maintain verifiable audit trails showing precisely when and how each workspace owner opted into billing dispatches. If delivery failure rates climb or recipients submit carrier complaints, the vendor will suspend our outbound sending identity without warning. Tom is configuring webhooks from the vendor platform so our database instantly reflects every unsubscription and stop request received from customers. Aisha will assist with monitoring payload responses during our weekly sync. To ensure our account remains in standing order with the provider, adhere strictly to the rules below.

- SMS is sent through Twilio.
