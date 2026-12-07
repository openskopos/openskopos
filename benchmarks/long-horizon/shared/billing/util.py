"""Small helpers."""


def prorate(amount_cents: int, used_days: int, total_days: int) -> int:
    """The unused part of an amount, in whole cents (rounded down)."""
    left = max(0, total_days - used_days)
    return amount_cents * left // total_days
