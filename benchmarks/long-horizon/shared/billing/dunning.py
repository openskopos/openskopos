"""Dunning: retrying failed charges."""
from billing import config


def next_retry(attempt: int) -> int:
    """Days after the failed charge for retry number `attempt` (1-based)."""
    return config.DUNNING_RETRY_DAYS[attempt - 1]
