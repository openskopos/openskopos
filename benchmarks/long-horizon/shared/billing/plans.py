"""Plans and seat prices."""
from billing import config

PLANS = ("pro", "business")


def seat_price_cents(plan: str) -> int:
    """Monthly price of one seat, in cents."""
    if plan == "pro":
        return config.PRO_SEAT_CENTS
    if plan == "business":
        return config.BUSINESS_SEAT_CENTS
    raise ValueError(f"unknown plan {plan!r}")


def monthly_price_cents(plan: str, seats: int) -> int:
    return seat_price_cents(plan) * seats
