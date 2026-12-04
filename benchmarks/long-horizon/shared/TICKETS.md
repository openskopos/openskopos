# Benchmark tickets

These are the 19 tickets each setup executed in order on its repository, one fresh coding-agent session per ticket.

## 1. BILL-310: Annual billing price

Add annual billing. Implement `billing.annual.annual_price_cents(plan, seats) -> int`: the price in cents for one year of `plan` ('pro' or 'business') with `seats` seats. Raise ValueError when the order is not allowed.

## 2. BILL-322: Mid-cycle seat downgrades

Support seat downgrades in the middle of a billing period. Implement `billing.seats.downgrade_credit_cents(plan, seats_removed, days_left, days_in_period) -> int`: the account credit in whole cents (rounded down) when a customer removes seats mid-period.

## 3. BILL-330: Trial length by signup source

Trials should depend on where the customer signed up. Implement `billing.trial.trial_days(source) -> int` for every signup source we have, and keep `billing.trial.trial_end` correct for web signups. Raise ValueError for an unknown signup source.

## 4. BILL-341: Dunning by region

Make dunning region-aware. Implement `billing.dunning.dunning_schedule() -> list[int]` (the days after a failed charge when we retry it) and `billing.dunning.send_hour_local(region) -> int` for region 'us', 'eu' or 'apac'. `billing.dunning.next_retry` must stay consistent with the schedule.

## 5. BILL-350: Retention purge job

The nightly purge job needs a check. Implement `billing.retention.data_purge_due(days_since_last_payment, vip) -> bool`: whether the customer's data must be purged today under our retention rules. Use `billing.accounts.is_active` for the activity check.

## 6. BILL-362: Self-serve refunds

Customers can ask for a refund in the app. Implement `billing.refunds.refund_cents(period, paid_cents, days_since_payment) -> int` for every billing period we offer: how much we refund.

## 7. NOTIF-40: Notification channels

Clean up notification channels. In `billing.notify`, implement `payment_failed_channels(region) -> list[str]` (sorted channel names; region 'us', 'eu' or 'apac'), `seat_limit_channels() -> list[str]` (sorted), and `trial_reminder_days_before() -> int`.

## 8. BILL-377: Invoice terms

The invoice footer needs payment terms. Implement `billing.invoices.invoice_terms(plan, region, amount_cents, days_late) -> dict` with keys 'due_days' and 'late_fee_cents'.

## 9. BILL-380: Coupon cap

Coupons are applied by hand today. Implement `billing.promos.coupon_discount_cents(price_cents, percent) -> int`: the discount in whole cents (rounded down) that a coupon of `percent` gives on `price_cents`, capped by our coupon rules. Raise ValueError when percent is not positive.

## 10. BILL-384: Referral rewards

Implement `billing.promos.referral_credit_cents(referrals_this_year) -> int`: the account credit in cents the referrer gets for their next successful referral, given how many they already got credit for this year.

## 11. BILL-386: Free plan limits

The upgrade page needs the Free plan's limits. Implement `billing.plans.free_plan_limits() -> dict` with keys 'members' (how many members a Free account may have) and 'history_days' (how long Free plan history is kept).

## 12. SEC-20: Session and 2FA rules

Implement `billing.security.session_expired(hours_idle) -> bool` and `billing.security.mfa_required(role) -> bool` (role 'owner' or 'member') following our security rules.

## 13. BILL-390: Payment reminder timing

Payment reminders (the emails before an invoice is due) should go out at a sensible local hour. Implement `billing.reminders.reminder_hour_local(region) -> int` for region 'us', 'eu' or 'apac'.

## 14. BILL-395: Downgrade lines on invoices

When seats are removed mid-period, invoices should show it where finance needs it. Implement `billing.invoices.downgrade_adjustment_cents(plan, seats_removed, days_left, days_in_period) -> int`: the adjustment shown on the invoice as a non-negative amount in cents, or 0 when the plan does not get an invoice adjustment.

## 15. NOTIF-55: Trial reminder channels

The trial-ending reminder needs per-region channels. In `billing.notify`, implement `trial_reminder_channels(region) -> list[str]` (sorted channel names; region 'us', 'eu' or 'apac').

## 16. NOTIF-61: Trial reminder lead time by source

Implement `billing.notify.trial_reminder_days_before_for(source) -> int`: how many days before the end of a trial the trial-ending reminder goes out, for signup source 'web', 'edu' or 'reseller'.

## 17. NOTIF-64: Limit notices

We are adding API rate limit and storage limit notices next to the seat limit one. Implement `billing.notify.limit_notice_channels(kind) -> list[str]` (sorted channel names) for kind 'seats', 'api' or 'storage'.

## 18. BILL-402: Deletion warning email

Customers must be warned before their data is purged. Implement `billing.retention.deletion_warning_due(days_since_last_payment, vip) -> bool`. The warning email goes out once: return True only on that exact day, and False on every day before or after it.

## 19. BILL-398: Invoice reminder lead time

Implement `billing.invoices.reminder_days_before_due(plan, region) -> int`: how many days before an invoice is due its payment reminder goes out (region 'us', 'eu' or 'apac').
