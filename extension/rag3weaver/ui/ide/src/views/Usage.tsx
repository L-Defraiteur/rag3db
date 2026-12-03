import { useCallback, useEffect, useState, type ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { Panel } from "@/components/hive";
import { useI18n } from "@/lib/i18n";
import {
  isUsageMonth,
  parseSummary,
  parseUsage,
  parseUsageLinks,
  readUsageResource,
  UsageReadError,
  type GroupBy,
} from "@/lib/usage-core";

type Read<T> =
  | { status: "loading" }
  | { status: "ready"; data: T }
  | { status: "failed"; error: UsageReadError };
/** A snapshot belongs to its path and refresh: an older month's response cannot label the new month. */
function useRead<T>(
  path: string | null,
  parse: (raw: unknown) => T,
  version: number,
): Read<T> {
  const key = `${path}:${version}`;
  const [loaded, setLoaded] = useState<{ key: string; value: Read<T> }>({
    key: "",
    value: { status: "loading" },
  });
  useEffect(() => {
    if (path === null) return;
    let live = true;
    const abort = new AbortController();
    const timer = window.setTimeout(() => abort.abort(), 15000);
    setLoaded({ key, value: { status: "loading" } });
    readUsageResource(path, parse, abort.signal)
      .then(
        (data) => {
          if (live) setLoaded({ key, value: { status: "ready", data } });
        },
        (error) => {
          if (live) setLoaded({ key, value: { status: "failed", error } });
        },
      )
      .finally(() => window.clearTimeout(timer));
    return () => {
      live = false;
      window.clearTimeout(timer);
      abort.abort();
    };
  }, [path, parse, version, key]);
  return loaded.key === key ? loaded.value : { status: "loading" };
}
function Failure({ error }: { error: UsageReadError }) {
  const { t } = useI18n();
  return (
    <p data-usage-error role="alert" className="text-sm text-destructive">
      {t(
        error.code === "nect4r_not_configured"
          ? "usage.not_configured"
          : error.code === "usage_invalid_response"
            ? "usage.invalid_response"
            : "usage.unavailable",
      )}{" "}
      <code>{error.code}</code>
    </p>
  );
}
function Metric({
  label,
  children,
  hint,
  mark,
}: {
  label: string;
  children: ReactNode;
  hint?: string;
  mark?: "balance" | "current-spend";
}) {
  const attr = mark ? { [`data-${mark}`]: "" } : {};
  return (
    <section
      role="group"
      aria-label={label}
      {...attr}
      className="rounded-[var(--hive-radius)] border border-[var(--hive-border)] bg-[var(--hive-panel)] p-4"
    >
      <h2 className="text-xs text-muted-foreground">{label}</h2>
      <p className="mt-2 text-2xl font-semibold tabular-nums">{children}</p>
      {hint && <p className="mt-2 text-xs text-muted-foreground">{hint}</p>}
    </section>
  );
}
export function Usage() {
  const { t, money, lang } = useI18n();
  const [version, setVersion] = useState(0);
  const [month, setMonth] = useState("");
  const [by, setBy] = useState<GroupBy>("day");
  const me = useRead("/ide/nect4r/me", parseSummary, version);
  const links = useRead("/ide/nect4r/links", parseUsageLinks, version);
  const summaryMonth = me.status === "ready" ? me.data.month : null;
  useEffect(() => {
    if (summaryMonth) setMonth((current) => current || summaryMonth);
  }, [summaryMonth]);
  const parse = useCallback(
    (raw: unknown) => parseUsage(raw, month, by),
    [month, by],
  );
  const query = new URLSearchParams({ month, group_by: by });
  const details = useRead(
    isUsageMonth(month) ? `/ide/nect4r/me/usage?${query}` : null,
    parse,
    version,
  );
  const count = (n: number | undefined) =>
    n === undefined
      ? t("usage.unknown")
      : new Intl.NumberFormat(lang).format(n);
  const topup = links.status === "ready" ? links.data.topup : null;
  const upgrade = links.status === "ready" ? links.data.upgrade : null;
  const linkStyle =
    "inline-flex min-h-9 items-center rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground";
  return (
    <div data-usage className="mx-auto flex max-w-[1400px] flex-col gap-5">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h1 className="text-3xl font-semibold">{t("usage.title")}</h1>
          <p className="mt-2 text-sm text-muted-foreground">
            {t("usage.lead")}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            onClick={() => setVersion((v) => v + 1)}
            data-usage-refresh
          >
            {t("usage.refresh")}
          </Button>
          {topup ? (
            <a
              data-topup
              className={linkStyle}
              href={topup}
              target="_blank"
              rel="noopener noreferrer"
            >
              {t("usage.topup")}
            </a>
          ) : (
            <Button data-topup disabled>
              {t("usage.topup")} ·{" "}
              {t(
                links.status === "ready"
                  ? "usage.soon"
                  : links.status === "failed"
                    ? "usage.unknown"
                    : "usage.loading",
              )}
            </Button>
          )}
        </div>
      </header>
      {links.status === "failed" && <Failure error={links.error} />}
      {me.status === "loading" && (
        <p className="text-sm text-muted-foreground">{t("usage.loading")}</p>
      )}
      {me.status === "failed" && <Failure error={me.error} />}
      {me.status === "ready" && (
        <>
          <p className="text-sm text-muted-foreground">
            {me.data.account.name} · {t(`usage.state.${me.data.state}`)}
          </p>
          <div className="grid grid-cols-[repeat(auto-fit,minmax(210px,1fr))] gap-3">
            <Metric label={t("usage.balance")} mark="balance">
              {money(me.data.credits.balance_micro, me.data.credits.currency)}
            </Metric>
            <Metric
              label={t("usage.current_month", { month: me.data.month })}
              mark="current-spend"
            >
              {money(me.data.month_spend_micro, me.data.currency)}
            </Metric>
          </div>
          <Panel title={t("usage.auto_topup")}>
            <p className="text-sm">
              {t(
                me.data.top_up === null
                  ? "usage.no_topup"
                  : me.data.top_up.enabled
                    ? "usage.enabled"
                    : "usage.disabled",
              )}
            </p>
          </Panel>
          {me.data.trial && (
            <section data-usage-trial>
              <Panel title={t("usage.trial")}>
                <dl className="grid gap-2 text-sm sm:grid-cols-3">
                  <div>
                    <dt className="text-muted-foreground">
                      {t("usage.trial_cap")}
                    </dt>
                    <dd>
                      {money(me.data.trial.cap_micro, me.data.trial.currency)}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-muted-foreground">
                      {t("usage.trial_spent")}
                    </dt>
                    <dd>
                      {money(me.data.trial.spent_micro, me.data.trial.currency)}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-muted-foreground">
                      {t("usage.trial_end")}
                    </dt>
                    <dd>{me.data.trial.ends_at}</dd>
                  </div>
                </dl>
              </Panel>
            </section>
          )}
        </>
      )}
      <Panel
        title={t("usage.detail")}
        aside={
          <label className="flex items-center gap-2 text-sm">
            {t("usage.month")}
            <input
              data-usage-month
              type="month"
              className="rounded border bg-background px-2 py-1"
              value={month}
              onInput={(e) => setMonth(e.currentTarget.value)}
            />
          </label>
        }
      >
        <div
          className="mb-4 flex flex-wrap gap-2"
          role="group"
          aria-label={t("usage.grouping")}
        >
          <Button
            variant={by === "day" ? "default" : "outline"}
            data-group-by="day"
            aria-pressed={by === "day"}
            onClick={() => setBy("day")}
          >
            {t("usage.by_day")}
          </Button>
          <Button
            variant={by === "task" ? "default" : "outline"}
            data-group-by="task"
            aria-pressed={by === "task"}
            onClick={() => setBy("task")}
          >
            {t("usage.by_task")}
          </Button>
        </div>
        {!isUsageMonth(month) ? (
          <p className="text-sm text-muted-foreground">
            {t("usage.choose_month")}
          </p>
        ) : details.status === "loading" ? (
          <p className="text-sm text-muted-foreground">{t("usage.loading")}</p>
        ) : details.status === "failed" ? (
          <Failure error={details.error} />
        ) : (
          <>
            <p className="mb-3 text-sm text-muted-foreground">
              {t("usage.period")}{" "}
              <span data-usage-period>{details.data.month}</span>
            </p>
            <div
              data-usage-totals
              className="mb-4 grid grid-cols-[repeat(auto-fit,minmax(170px,1fr))] gap-3"
            >
              <Metric label={t("usage.period_spend")}>
                {money(
                  details.data.totals.cost_micro,
                  details.data.totals.currency,
                )}
              </Metric>
              <Metric label={t("usage.calls")}>
                {count(details.data.totals.calls)}
              </Metric>
              <Metric label={t("usage.reserved")}>
                {details.data.totals.reserved_micro === undefined
                  ? t("usage.unknown")
                  : money(
                      details.data.totals.reserved_micro,
                      details.data.totals.currency,
                    )}
              </Metric>
              <Metric label={t("usage.cache_savings")}>
                {details.data.totals.saved_by_cache_micro === undefined
                  ? t("usage.unknown")
                  : money(
                      details.data.totals.saved_by_cache_micro,
                      details.data.totals.currency,
                    )}
              </Metric>
              <Metric label={t("usage.refused")}>
                {count(details.data.totals.refused_by_cap)}
              </Metric>
            </div>
            {details.data.next_cursor !== null && (
              <p
                data-usage-partial
                role="status"
                className="mb-3 text-sm text-muted-foreground"
              >
                {t("usage.partial")}
              </p>
            )}
            <div className="overflow-x-auto">
              <table className="w-full min-w-[700px] text-left text-sm tabular-nums">
                <thead>
                  <tr className="border-b text-muted-foreground">
                    {[
                      by === "day" ? "usage.day" : "usage.task",
                      "usage.calls",
                      "usage.input_tokens",
                      "usage.output_tokens",
                      "usage.cached_tokens",
                      "usage.cost",
                    ].map((key) => (
                      <th key={key} scope="col" className="px-3 py-2">
                        {t(key)}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody data-usage-rows>
                  {details.data.rows.map((r, i) => (
                    <tr
                      key={`${r.group.value ?? "none"}-${i}`}
                      className="border-b"
                    >
                      <td className="px-3 py-2">
                        {r.group.label ?? r.group.value ?? t("usage.no_task")}
                      </td>
                      <td className="px-3 py-2">{count(r.calls)}</td>
                      <td className="px-3 py-2">{count(r.input_tokens)}</td>
                      <td className="px-3 py-2">{count(r.output_tokens)}</td>
                      <td className="px-3 py-2">
                        {count(r.cached_input_tokens)}
                      </td>
                      <td className="px-3 py-2">
                        {money(r.cost_micro, r.currency)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            {details.data.rows.length === 0 && (
              <p className="py-3 text-sm text-muted-foreground">
                {t("usage.empty")}
              </p>
            )}
          </>
        )}
      </Panel>
      <p className="text-sm text-muted-foreground">
        {upgrade ? (
          <a
            data-upgrade
            href={upgrade}
            target="_blank"
            rel="noopener noreferrer"
            className="underline underline-offset-4"
          >
            {t("usage.upgrade")}
          </a>
        ) : (
          <span data-upgrade>{t("usage.upgrade")}</span>
        )}
      </p>
    </div>
  );
}
