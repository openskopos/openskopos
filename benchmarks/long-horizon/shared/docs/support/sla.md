# Support SLAs

Author: Priya | Created: 2026-07-10

## Scope

This policy defines what our team covers across our chat application and subscription billing tooling. Sam manages inbound tickets through our support inbox, while Lena keeps an eye on server infrastructure and queue workers. Priya coordinates with Marco whenever legal questions arise around service agreements or customer data handling.

Technical coverage includes chat delivery failures, invoice generation errors, webhooks breaking, and permission bugs inside workspace settings. If a ticket points to a database outage or messaging sync failure, Sam flags Aisha or Tom directly for engineering intervention. Out-of-scope work includes custom code debugging for external customer systems, database extraction requests, and unsupported third-party software setups. We also decline requests to bypass standard authentication workflows unless Marco provides explicit approval. Lena handles hosting environment maintenance independently, while engineering focuses on product defects. Our main focus remains resolving platform problems, keeping billing pipelines functional, and ensuring core team messaging runs smoothly for every active organization.

## Response times

Sam triages incoming tickets based on severity tags assigned during initial review. Urgent tickets involving total system unavailability take precedence, pulling Aisha or Tom away from sprint work when engineering investigation is necessary. For routine billing questions or setting adjustments, support handles communication directly through the shared desk tool.

Priya updated these commitments after reviewing ticket backlogs with Sam to ensure our promises match our actual team capacity. Lena tracks queue metrics to prevent stale conversations, especially when shift handoffs occur. Marco reviewed the commitments to ensure our commercial contracts align with our operational realities. The response rules follow below.

- Support answers Pro customers within 8 business hours.
- Support answers Business customers within 2 hours.

## Status page

Lena owns our external status communication page and maintains its integration with our production monitoring tools. During service interruptions, Lena posts incident declarations after Tom or Aisha confirms a platform defect or connectivity drop. Priya drafts customer updates during prolonged messaging outages to ensure transparency without causing undue panic, while Marco reviews statements when data integrity comes into question.

Support references the status page to deflect repetitive inbound tickets while engineering focuses on remediation. Lena archives post-mortems after incidents wrap up so that we maintain an operational history. The current rules below specify our publication requirements and update cadences.

- Billing incidents are posted on the status page within 30 minutes.

## Credits

When prolonged outages impact customer operations, account holders may submit formal credit requests directly to Sam. Lena pulls uptime logs from our monitoring software to corroborate outage claims against engineering records, while Tom confirms whether specific messaging services failed. Marco established this request workflow to ensure contractual consistency across customer accounts, preventing ad hoc adjustments that confuse our bookkeeping.

Sam reviews eligibility through our administration panel before forwarding approved cases to finance for application. Priya reviews aggregate credit requests regularly to identify recurring platform pain points that require engineering resources. The specific credit rules are detailed below.

- Business customers get 5% of the monthly fee as credit for each hour of downtime beyond the SLA.
