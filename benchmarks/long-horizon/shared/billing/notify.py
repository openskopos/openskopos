"""Notifications."""

CHANNELS = {
    "payment_failed": ['email', 'in_app', 'sms'],
    "receipt": ["email"],
}

TRIAL_REMINDER_DAYS = 3


def channels_for(event: str) -> list:
    return list(CHANNELS.get(event, ["email"]))
