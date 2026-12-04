# RFC-006: Annual plans

Status: Accepted | Author: Priya | Created: 2026-06-08 | Last edited: 2026-07-20

## Summary

This document outlines our transition toward supporting annual commitments for our team chat and billing platform. Up to this point, our subscription infrastructure has handled only monthly billing cycles. Lena has highlighted ongoing churn tied to expired company credit cards, while Sam has seen an influx of tickets from team managers whose accounting departments refuse recurring monthly purchasing. Marco has cleared the terms for longer commitments. Aisha and Tom evaluated our billing engine and agreed that supporting annual commitments requires updates to our database records and payment processor events. This proposal defines the operational workflow, team responsibilities, and technical steps required.

## Why annual

Customer demand for annual commitments has grown significantly across our customer base. Sam reports that support tickets frequently originate from team leads who love our chat software but face roadblocks from internal finance departments. Many corporate finance teams insist on single yearly commitments rather than dealing with monthly credit card statements. When forced into monthly purchasing, these organizations either delay onboarding or churn when internal expense approvals stall.

Payment reliability represents another major challenge for our operations. Lena spends substantial time dealing with payment failures that occur simply because corporate cards expire, get reissued, or hit monthly transaction limits. Each failure triggers customer confusion and generates manual support tickets for Sam. By offering an annual option, we secure longer customer relationships and reduce the frequency of payment collection hurdles to one major event rather than a recurring monthly vulnerability.

From an engineering and product perspective, introducing annual commitments will stabilize our customer roster. Tom and Aisha reviewed churn logs and noted that an avoidable share of subscription cancellations stems from administrative friction rather than dissatisfaction with our software. Lena also emphasized that annual commitments give our operations team better predictability for capacity planning. Marco has confirmed that our legal agreements can support annual commitments without introducing burdensome legal workflows for standard signups. Addressing this friction now will allow Sam, Lena, and our engineering team to focus on core product improvements rather than resolving recurring monthly purchasing interruptions.

## Pricing

Priya met with Lena to determine how our team chat tiers should transition into annual commitments. Lena analyzed recurring billing operations while Marco reviewed the required commitment terms to make sure our checkout disclosures remain sound. Support teammates regularly hear from prospective customers who want clarity on our commitment terms, so product and finance agreed on an initial structure. We want a clean setup that encourages yearly adoption without generating complicated reconciliation tasks for Lena. Furthermore, Sam needs clear guidance so support teammates can respond consistently when customers ask questions. The rules below establish the specific terms and structure decided for our product tiers. Everyone on the team should read the rules below before Tom and Aisha begin building the billing updates.

- Paying yearly gets you two months free.
- Pro is $12/user/month.
- Annual billing requires at least 3 seats.

## Billing mechanics

Tom and Aisha reviewed our database schema and payment processor setup to determine the required architectural changes. Currently, our subscription records assume that recurring events always follow a monthly cadence. Tom will add an interval column to our subscription table so our application can track whether a team is operating on a monthly or annual commitment.

When a workspace owner selects an annual plan, our checkout handler will pass the annual cadence parameter to our payment provider. Aisha is updating our webhook receiver to process renewal events across varying cadences. When the payment provider signals a renewal, our background worker will verify the payload, log the transaction in our internal ledger, and extend the workspace active window.

Team member adjustments require coordinated handling between our database and the payment provider. When an administrator invites colleagues into a chat workspace, our system will immediately provision their accounts so collaboration continues uninterrupted. Aisha and Lena designed a background synchronization job that reports updated roster size to the payment provider. Rather than interrupting the team with immediate manual payments for each addition, the system batches these updates according to our payment provider guidelines.

Failed renewals will follow a structured remediation flow. When an annual renewal attempt encounters a decline, the payment provider sends a failure event to our webhook service. Lena will track these events through our operations monitoring tools. Our application will display an administrative alert prompting the workspace owner to update their payment information. Sam requested that support teammates have full visibility into renewal failure logs so they can assist workspace owners who reach out for help. Tom and Aisha will test these state transitions in our staging environment before releasing the billing worker updates to production.

## Customer communication

Clear messaging is essential to make sure workspace administrators understand their commitment terms and upcoming renewals. Sam and Lena will collaborate on notification copy for workspace owners as their renewal approaches. These notices will remind administrators of their upcoming renewal and prompt them to verify that their payment details and active member rosters remain accurate.

Inside the chat software, Aisha will enhance the workspace administration console. Administrators will be able to review their commitment cadence, verify their renewal timing, and inspect past billing receipts directly from the billing tab. If an annual renewal payment fails, the administration console will show an alert directing the owner to update their billing card, minimizing unnecessary support tickets for Sam.

Marco reviewed the commitment confirmation language that will appear during checkout. Before finalizing an annual plan selection, the interface will present clear disclosure text explaining that the commitment renews automatically at the end of the term. The owner must confirm agreement before the system submits the change. Lena and Sam will review all notification templates and console prompts in our staging environment to ensure all instructions are clear, helpful, and aligned with support workflows before launch.

## Changelog

- 2026-07-20: Added the minimum seat rule.
