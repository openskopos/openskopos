"""Trials."""
import datetime as dt

from billing import config


def trial_end(start_iso: str) -> str:
    """Last day of a trial that starts on start_iso (YYYY-MM-DD)."""
    return (dt.date.fromisoformat(start_iso) + dt.timedelta(days=config.TRIAL_DAYS)).isoformat()
