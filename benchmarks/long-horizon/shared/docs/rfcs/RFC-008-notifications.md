# RFC-008: Notification channels

Status: Accepted | Author: Lena | Created: 2026-06-26 | Last edited: 2026-08-07

## Summary

We need to standardize how billing events trigger messages across our stack. Right now, notifications are split between the web app backend and legacy worker scripts that Aisha and Tom have been trying to untangle. Sam mentioned that support keeps getting tickets whenever an account owner misses a notice about an issue with their subscription. Marco also checked in about compliance logs for customer correspondence. This RFC collects our current thinking on notification paths, clarifies who owns what pipeline, and sets up a better approach before we push further changes into production. Priya signed off on moving forward with this review so we can establish a consistent pattern across our services.

## Channels we have

Our notification architecture currently relies on our primary transactional mailer, our internal database table for banner alerts, and an outbound webhook dispatcher that Tom built.

The transactional mailer handles account-level messages. Aisha integrated our backend with the external provider API, but we still encounter occasional dropped events when the provider experiences latency. Right now, email templates are stored directly in the repository, which means any copy change requested by Sam or Priya requires an engineer to open a pull request and deploy the application.

For alerts displayed directly within the workspace, we write records into a dedicated notifications table. The frontend polls this endpoint whenever a user loads their team chat dashboard. This works adequately for active team sessions, but dormant users miss these notices entirely if they stay logged out.

Our webhook dispatcher handles events sent to external endpoints configured by team administrators. This system queues payloads into Redis, and a background worker picks them up to execute HTTP POST requests. Marco raised concerns about data payload sanitization here, so Aisha stripped internal identifiers out of outbound bodies.

Maintaining these separate pathways without a unified routing layer has created technical debt. If a message fails in one place, our systems do not automatically try another route, leaving customers unaware when things go wrong. Sam pointed out that customer support often lacks visibility into whether an alert was actually shown on screen or delivered to an inbox. Lena and Tom are looking into aggregating delivery events into our centralized logging platform so support staff can troubleshoot delivery issues without asking engineering to inspect raw database rows.

## Payment failures

When a charge attempt fails, our payment gateway fires a webhook back to our billing service. Historically, our background worker caught this error and immediately flagged the subscription status in the database. Sam raised concerns because customers frequently contact support surprised that their workspace was locked after an expired card attempt. Priya wants a clearer communication cadence so administrators have adequate warning to update their billing details before any disruption to their workspace access occurs. Aisha modified the worker to prevent immediate suspension, giving teams time to remedy payment issues. The exact sequence and timing for these notices depend on our agreed cadence. The current rule is below.

- Failed payment: email + SMS + in-app.
- Never send SMS to EU customers, for any notification.

## Trial reminders

Prospective customers routinely forget when their evaluation period concludes, leading to abrupt transitions that cause frustration and churn. Priya emphasized that we must reach account creators well before the trial period finishes to encourage upgrade decisions and avoid surprise charges. Marco reviewed the wording to ensure our messaging complies with customer protection expectations across various jurisdictions. Tom built a daily scheduled task that scans for active trials approaching expiration and queues the appropriate notices through our dispatch pipeline. Sam confirmed this reduced inbound cancellation requests significantly. See the list that follows.

- Trial reminder: 3 days before the end.

## Delivery and retries

Handling message delivery reliably has been an operational headache as our customer base expands. Aisha and Tom recently audited our message queuing setup to address dropped dispatches. Our billing workers push delivery jobs into a shared broker. When an external endpoint or mail vendor returns a server error or times out, the worker catches the exception and schedules an automatic retry.

We previously had an issue where retries executed in rapid succession, which overwhelmed downstream endpoints and caused temporary IP throttling. Tom implemented backoff spacing between attempts, allowing transient network blips to resolve before retrying. If a job exhausts its maximum allowable retry attempts without success, the worker moves the payload into a dead-letter queue. Lena monitors this queue through our ops dashboard. When a critical billing notification lands in the dead-letter queue, our monitoring raises an incident alert so engineering can inspect the payload and diagnose whether the failure was caused by invalid customer metadata, malformed JSON, or a provider outage.

Sam requested that support receive an alert whenever repeated attempts to reach an account administrator fail, allowing the support team to step in through alternative methods before an account undergoes service restrictions. Marco also noted that for compliance audits, we must preserve immutable logs showing every send attempt, response code, and timestamp. Aisha is routing these attempt logs directly into our cold storage bucket with encryption enabled.

Priya agreed that improving delivery visibility is essential before we redesign our broader customer communication preferences. We still need to clean up how we handle edge cases, such as when an account owner changes their contact address while an active retry cycle is running in the queue. Tom and Aisha plan to run failure injection tests next week to verify that the retry pipeline behaves predictably under heavy load.

## Changelog

- 2026-08-07: Legal rule added.
