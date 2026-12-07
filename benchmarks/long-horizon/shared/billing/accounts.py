"""Accounts."""

ACTIVE_WINDOW_DAYS = 30


def is_active(days_since_last_payment: int) -> bool:
    """An active account paid recently."""
    return days_since_last_payment <= ACTIVE_WINDOW_DAYS


def is_vip(account: dict) -> bool:
    return bool(account.get("vip"))
