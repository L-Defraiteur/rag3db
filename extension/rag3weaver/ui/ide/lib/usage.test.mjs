// Customer data is not guessed from incomplete or differently scoped responses.
import assert from "node:assert/strict";
import {
  parseSummary,
  parseUsage,
  parseUsageLinks,
  isUsageMonth,
  readUsageResource,
  UsageReadError,
} from "./usage-core.ts";
const summary = {
  account: { id: "synthetic", name: "Synthetic customer" },
  month: "2026-12",
  month_spend_micro: 11600000,
  currency: "EUR",
  credits: { balance_micro: 0, granted_micro: 30000000, currency: "USD" },
  state: "paused",
  top_up: null,
  trial: null,
  provider_cost_micro: 999,
};
const group = {
  group: { by: "task", value: null, label: null },
  calls: 0,
  input_tokens: 0,
  output_tokens: 0,
  cached_input_tokens: 0,
  cost_micro: 0,
  currency: "EUR",
  provider_cost_micro: 999,
};
const usage = {
  month: "2026-12",
  rows: [group],
  totals: { calls: 214, cost_micro: 11600000, currency: "EUR" },
  next_cursor: "synthetic-next",
};
const refuses = (f) =>
  assert.throws(
    f,
    (error) =>
      error instanceof UsageReadError &&
      error.code === "usage_invalid_response",
  );
const me = parseSummary(summary);
assert.equal(me.credits.balance_micro, 0, "observed zero remains valid");
assert.equal(
  me.credits.currency,
  "USD",
  "each amount keeps its own explicit currency",
);
assert.equal("provider_cost_micro" in me, false);
for (const credits of [
  { ...summary.credits, currency: undefined },
  { ...summary.credits, balance_micro: undefined },
  { ...summary.credits, balance_micro: Number.MAX_SAFE_INTEGER + 1 },
  { ...summary.credits, balance_micro: 0.1 },
])
  refuses(() => parseSummary({ ...summary, credits }));
const details = parseUsage(usage, "2026-12", "task");
assert.equal(details.rows[0].cost_micro, 0);
assert.equal(
  details.totals.calls,
  214,
  "monthly totals are not the first page's sums",
);
assert.equal(
  details.totals.reserved_micro,
  undefined,
  "no zero reservation is invented",
);
assert.equal(details.next_cursor, "synthetic-next");
assert.equal("provider_cost_micro" in details.rows[0], false);
refuses(() => parseUsage(usage, "2026-11", "task"));
refuses(() => parseUsage(usage, "2026-12", "day"));
refuses(() =>
  parseUsage({ ...usage, next_cursor: undefined }, "2026-12", "task"),
);
refuses(() =>
  parseUsage(
    { ...usage, totals: { ...usage.totals, currency: undefined } },
    "2026-12",
    "task",
  ),
);
assert.deepEqual(parseUsageLinks({ topup: null, upgrade: null }), {
  topup: null,
  upgrade: null,
});
refuses(() => parseUsageLinks({}));
assert.equal(isUsageMonth("2026-12"), true);
assert.equal(isUsageMonth("2026-13"), false);
assert.equal(isUsageMonth("2026-12&account=other"), false);
const previous = globalThis.fetch;
try {
  globalThis.fetch = async (path, init) => {
    assert.equal(path, "/ide/nect4r/me");
    assert.equal(init.credentials, "same-origin");
    assert.equal(
      init.headers,
      undefined,
      "no Customer authorization in the page",
    );
    return new Response(JSON.stringify({ ok: true, result: summary }), {
      status: 200,
    });
  };
  assert.equal(
    (
      await readUsageResource(
        "/ide/nect4r/me",
        parseSummary,
        new AbortController().signal,
      )
    ).credits.balance_micro,
    0,
  );
  globalThis.fetch = async () =>
    new Response(
      JSON.stringify({
        ok: false,
        error: "insufficient_scope",
        message: "never render the synthetic key nk-cus-synthetic",
      }),
      { status: 403 },
    );
  await assert.rejects(
    readUsageResource(
      "/ide/nect4r/me",
      parseSummary,
      new AbortController().signal,
    ),
    (error) =>
      error instanceof UsageReadError && error.message === "insufficient_scope",
  );
} finally {
  globalThis.fetch = previous;
}
console.log(
  "VERT : usage Customer — exact fields, explicit currencies, no invented zeros, scoped month/group, first-page limits, host-only key",
);
