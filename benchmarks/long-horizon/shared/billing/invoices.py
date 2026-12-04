"""Invoices."""
from billing import config


def invoice_number(n: int) -> str:
    return f"{config.INVOICE_PREFIX}{n:06d}"
