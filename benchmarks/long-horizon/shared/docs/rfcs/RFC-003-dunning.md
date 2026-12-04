# RFC-003: Dunning

Status: Implemented | Author: Tom | Created: 2026-06-02

## Summary

This proposal outlines an architectural overhaul for handling failed subscription renewals across our billing infrastructure. When automated payments fail in Stripe, our current webhook handlers drop events or trigger abrupt workspace suspensions, leaving customers stranded and support overwhelmed. Aisha and I reviewed the failure handling flow with Lena and Sam to design a resilient recovery process. We are replacing fragile background workers with an explicit billing state machine inside Postgres, integrating transactional customer communications through our delivery service, and providing clear operational controls in Retool for Sam and the support team to manage troubled accounts without manual database interventions.

## Problem

Our existing payment recovery setup is brittle, poorly instrumented, and causes avoidable churn. When recurring card transactions fail, Stripe fires billing failure events that hit our backend ingestion endpoint. Because our workers process these events asynchronously without a centralized state lock, concurrent worker tasks frequently trigger race conditions against our Postgres billing tables. Accounts end up stuck in undefined states where access is intermittently blocked while background jobs still attempt active collection.

Lena frequently has to dig through database read replicas to identify workspaces that fell into administrative limbo. Meanwhile, Sam receives urgent support escalations from workspace administrators who discovered their chat channels locked without advance notice, disrupting daily team operations. Priya reviewed our churn data and identified passive payment failure as an ongoing drag on net revenue retention, primarily because customers lack a clear, guided path to update expired cards before service interruption occurs.

The problem is compounded by how our notification workers interact with external mail systems. Failed payment alerts are triggered directly from webhook handlers, so network retries from Stripe often generate duplicate error messages that confuse account owners. Marco has emphasized our contractual obligation to provide fair warning before revoking service, but our services currently apply access restrictions unpredictably based on worker timing. Engineering spends valuable time manually unblocking accounts and debugging dropped webhook payloads. We need an automated state machine that shields chat access during recovery, routes event payloads predictably, and gives internal teams full visibility into billing collection status.

## Retry schedule

We are delegating card attempt cadence to payment gateway smart retries while tracking collection state through our internal ingestion workers. Aisha built an event listener that records each attempt against the workspace record without altering active team permissions prematurely. Rather than suspending accounts upon an initial card decline, our backend will sustain chat functionality while awaiting subsequent recovery attempts. Lena requested that all gateway callbacks be recorded in operational audit logs so operations can differentiate temporary bank rejections from abandoned workspaces. Sam asked that administrative settings remain fully unlocked throughout this window so billing owners can submit replacement payment details without opening support tickets. Marco confirmed that preserving basic team communication during collection attempts aligns with customer service agreements. The precise timeline and attempt sequence are governed by the rules below.

- We retry failed charges on day 1, 3 and 7.

## Emails

Our current dunning emails originate directly from asynchronous webhook handlers, creating duplicate messages whenever the payment gateway retries an event delivery. Sam noted that administrators frequently receive alarming notices with broken navigation links, prompting unnecessary support volume and customer frustration. Priya revamped the communication strategy to provide clear instructions directing billing owners straight into their workspace payment settings modal. Aisha is migrating message dispatch into our central notification queue so each phase of customer outreach triggers only one time per failed collection cycle. Marco evaluated the revised language to verify that required corporate disclosures and service warnings appear clearly without damaging customer trust. We are also suppressing routine promotional announcements and feature newsletters while an account undergoes collection to prevent conflicting messaging during recovery. The full communication cadence and notification triggers are detailed in the rules below.

- Dunning emails go out at 8am local time.

## Metrics

Lena and Priya require dependable visibility into recovery performance across all subscription renewals. We are implementing structured telemetry through our event pipeline to populate operational dashboards in Metabase. This will track successful card updates, recovered workspaces, and involuntary downgrades across each billing cycle. Aisha is adding custom tags to Datadog monitors to alert engineering to webhook ingestion delays, worker queue backlogs, and message delivery failures.

Sam requested an embedded Retool interface displaying workspaces currently experiencing collection issues. This tool will present recent gateway response codes and outbound message logs, allowing support specialists to assist administrators accurately without escalating database query requests to on-call engineers. Lena will review these dashboards on a recurring basis to track the balance between self-service card updates and accounts requiring manual outreach from support.

Furthermore, monitoring recovery conversions will help the team determine whether updated notification copy improves payment resolution before service restrictions take effect. Having reliable data ensures we can distinguish between systemic payment processor outages and regular card expirations, allowing ops and product to spot gateway anomalies immediately and coordinate any necessary technical response.

## Open issues

Several open questions require consensus before Aisha and I can merge the implementation branch into staging. Marco is reviewing data visibility guidelines to determine whether historical chat archives and uploaded attachments should remain searchable or become hidden when a workspace completes the recovery period without a valid payment method. Sam asked for an administrative override in Retool that would allow support agents to temporarily pause automated collection actions when an enterprise customer requests extra processing time for corporate disbursement approvals. Priya is finalizing whether in-app alert banners should display for every team member or remain restricted strictly to workspace owners and designated billing managers. Finally, Lena pointed out that our testing environment currently lacks automated webhook generation from payment processors, requiring us to construct simulated payloads for comprehensive verification. We plan to address these operational details in our upcoming billing sync.
