# EU timing rule for payment emails

Author: Marco | Created: 2026-07-21

## Rule

We must ensure our customer communication matches local statutory mandates across Europe before any recurring charge attempts occur. Our previous setup fired alerts too close to the card charge, which created legal exposure and customer friction for Sam's team. Going forward, the exact schedule and messaging intervals are documented in the summary below. Everyone on billing infrastructure must follow these exact parameters when configuring worker schedules and webhook handlers. See the specific rules below for the precise requirements.

- No payment reminders to the EU before 09:00 local, ever.

## Background

Sam alerted product and legal after support handled multiple disputes from European account owners who claimed they received renewal notices without adequate advance warning before their cards were debited. When Lena reviewed our merchant processor dashboard, she confirmed that several of these disputes escalated into formal bank chargebacks, which negatively impacts our standing with payment processors.

Priya and I reviewed the applicable statutory directives governing automatic subscription renewals in European jurisdictions. Regulators require businesses to give customers sufficient advance notice so buyers can review their subscription details, update billing information, or cancel their contract before an automated debit takes place. Historically, our background worker sent renewal messages almost simultaneously with our billing run, treating the email as a receipt rather than an advance notice. That approach does not meet statutory obligations in several member states.

During our internal review with Lena, we found that our queue worker handles scheduled renewals through a batch job that executes immediately before calling the payment gateway. Tom and Aisha inspected the mailer logs and verified that our application combines the notification dispatch and charge invocation into one continuous execution flow. If a customer wants to change their details or cancel, they find that the charge has already cleared by the time they check their inbox. This creates unnecessary dispute handling for Sam, increases merchant friction, and risks regulatory scrutiny. We agreed with Priya that our subscription workflow must decouple notification from debit execution.

## What engineering must do

Tom and Aisha must refactor our billing cron and worker pipeline to separate the advance message from the card processing job. Currently, our system triggers the email and the gateway request within the same task. Engineering must split this into separate stages, introducing an asynchronous state where the customer is marked as notified before any payment attempt is initiated.

Aisha should update the subscription schema so the database tracks when a warning dispatch succeeds, preventing duplicate messages if the queue retries. Tom needs to ensure that the payment execution worker checks this notification state and verifies that the required buffer has elapsed before initiating the charge request.

After these changes deploy to staging, Lena and Sam will review the email delivery timestamps against our billing logs to confirm the delay operates as intended. Engineering should coordinate with Priya to verify that account dashboards clearly reflect pending renewals while this waiting period is active.
