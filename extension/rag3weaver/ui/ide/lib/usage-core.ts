// The customer's read contract. Project only the fields this view may render;
// absent or inexact amounts are refused, never replaced with zero or a currency.
export class UsageReadError extends Error {
  code: string;
  constructor(code: string) {
    super(code);
    this.code = code;
  }
}
export type Summary = {
  account: { id: string; name: string };
  month: string;
  month_spend_micro: number;
  currency: string;
  credits: { balance_micro: number; granted_micro: number; currency: string };
  state: "active" | "low" | "paused";
  top_up: { enabled: boolean } | null;
  trial: {
    cap_micro: number;
    spent_micro: number;
    currency: string;
    ends_at: string;
  } | null;
};
export type GroupBy = "day" | "task";
export type UsageRow = {
  group: { by: GroupBy; value: string | null; label?: string | null };
  calls: number;
  input_tokens: number;
  output_tokens: number;
  cached_input_tokens: number;
  cost_micro: number;
  currency: string;
};
export type Usage = {
  month: string;
  rows: UsageRow[];
  next_cursor: string | null;
  totals: {
    calls: number;
    cost_micro: number;
    currency: string;
    input_tokens?: number;
    output_tokens?: number;
    cached_input_tokens?: number;
    reserved_micro?: number;
    saved_by_cache_micro?: number;
    refused_by_cap?: number;
  };
};
export type UsageLinks = { topup: string | null; upgrade: string | null };
function invalid(): never {
  throw new UsageReadError("usage_invalid_response");
}
function object(v: unknown): Record<string, unknown> {
  return v !== null && typeof v === "object" && !Array.isArray(v)
    ? (v as Record<string, unknown>)
    : invalid();
}
function text(v: unknown): string {
  return typeof v === "string" ? v : invalid();
}
function integer(v: unknown): number {
  return typeof v === "number" && Number.isSafeInteger(v) ? v : invalid();
}
function optionalInteger(v: unknown): number | undefined {
  return v === undefined ? undefined : integer(v);
}
function currency(v: unknown): string {
  const c = text(v);
  return /^[A-Z]{3}$/.test(c) ? c : invalid();
}
export function isUsageMonth(v: string): boolean {
  return /^\d{4}-(0[1-9]|1[0-2])$/.test(v);
}
function month(v: unknown): string {
  const m = text(v);
  return isUsageMonth(m) ? m : invalid();
}
function nullableText(v: unknown): string | null {
  return v === null ? null : text(v);
}
export function parseSummary(raw: unknown): Summary {
  const v = object(raw),
    account = object(v.account),
    credits = object(v.credits);
  const state = text(v.state);
  if (!["active", "low", "paused"].includes(state)) invalid();
  let top_up: Summary["top_up"] = null;
  if (v.top_up !== null) {
    const top = object(v.top_up);
    if (typeof top.enabled !== "boolean") invalid();
    top_up = { enabled: top.enabled };
  }
  let trial: Summary["trial"] = null;
  if (v.trial !== null) {
    const t = object(v.trial);
    const ends_at = text(t.ends_at);
    if (!Number.isFinite(new Date(ends_at).getTime())) invalid();
    trial = {
      cap_micro: integer(t.cap_micro),
      spent_micro: integer(t.spent_micro),
      currency: currency(t.currency),
      ends_at,
    };
  }
  return {
    account: { id: text(account.id), name: text(account.name) },
    month: month(v.month),
    month_spend_micro: integer(v.month_spend_micro),
    currency: currency(v.currency),
    credits: {
      balance_micro: integer(credits.balance_micro),
      granted_micro: integer(credits.granted_micro),
      currency: currency(credits.currency),
    },
    state: state as Summary["state"],
    top_up,
    trial,
  };
}
export function parseUsage(
  raw: unknown,
  expectedMonth: string,
  by: GroupBy,
): Usage {
  const v = object(raw),
    totals = object(v.totals);
  const period = month(v.month);
  if (period !== expectedMonth || !Array.isArray(v.rows)) invalid();
  const rows = v.rows.map((rawRow) => {
    const r = object(rawRow),
      g = object(r.group);
    if (g.by !== by) invalid();
    return {
      group: {
        by,
        value: nullableText(g.value),
        label: g.label === undefined ? undefined : nullableText(g.label),
      },
      calls: integer(r.calls),
      input_tokens: integer(r.input_tokens),
      output_tokens: integer(r.output_tokens),
      cached_input_tokens: integer(r.cached_input_tokens),
      cost_micro: integer(r.cost_micro),
      currency: currency(r.currency),
    };
  });
  return {
    month: period,
    rows,
    next_cursor: nullableText(v.next_cursor),
    totals: {
      calls: integer(totals.calls),
      cost_micro: integer(totals.cost_micro),
      currency: currency(totals.currency),
      input_tokens: optionalInteger(totals.input_tokens),
      output_tokens: optionalInteger(totals.output_tokens),
      cached_input_tokens: optionalInteger(totals.cached_input_tokens),
      reserved_micro: optionalInteger(totals.reserved_micro),
      saved_by_cache_micro: optionalInteger(totals.saved_by_cache_micro),
      refused_by_cap: optionalInteger(totals.refused_by_cap),
    },
  };
}
export function parseUsageLinks(raw: unknown): UsageLinks {
  const v = object(raw);
  return { topup: nullableText(v.topup), upgrade: nullableText(v.upgrade) };
}
export async function readUsageResource<T>(
  path: string,
  parse: (raw: unknown) => T,
  signal: AbortSignal,
): Promise<T> {
  try {
    const r = await fetch(path, { credentials: "same-origin", signal });
    const body = object(await r.json());
    if (!r.ok || body.ok !== true) {
      const code =
        typeof body.error === "string" && /^[a-z][a-z0-9_]*$/.test(body.error)
          ? body.error
          : "usage_unavailable";
      throw new UsageReadError(code);
    }
    return parse(body.result);
  } catch (e) {
    if (e instanceof UsageReadError) throw e;
    throw new UsageReadError("usage_unavailable");
  }
}
