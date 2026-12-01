# Billing tables

## `trial.json`: a trial's cap

An instance is on trial only when its configuration holds `templates/billing/trial.json`. Nothing of that name is
shipped: by default there is no trial and nothing is capped (the demos are never constrained).

```json
{ "cap": 5, "currency": "EUR", "eur_per_usd": 0.92, "since": 1796083200 }
```

- `cap`: what the whole instance may spend during the trial, in `currency`.
- `currency`: the trial's currency, said to the user.
- `eur_per_usd`: the rate that converts the ledger's amounts (in the currency of `prices.json`) into the trial's.
- `since`: when the trial began, in seconds since the epoch; spending before it does not count.

**What counts.** Every model call of the instance written in the usage ledger since `since`, at the tariffs of
`prices.json`. A call to a private address (a model on this machine or the local network) is free for the user
(`free_private_hosts`), but **the trial counts it at its tariff when the table gives it one**: on a trial instance,
hosted by us, a private address is our own GPU, and it costs us. A private model without a tariff counts as nothing.

**At the cap.** The step in progress finishes; no other step starts. The task stops on « essai épuisé », with what was
spent in both currencies, said in its mailbox and its end.

**A table that cannot be read stops all the same.** A trial table or a price table that does not read stops the task:
a trial instance never spends without its cap.
