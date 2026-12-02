# Usage — page de la maquette

Source de la page `Usage.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>nect4r console — usage and billing</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<style>
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:500;font-display:swap;src:url(/_blob/733846b2a70e7c2b11ef59e4643efea3) format('woff2')}
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:600;font-display:swap;src:url(/_blob/83f0129494d48bfa404f551396e1076d) format('woff2')}
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:700;font-display:swap;src:url(/_blob/aa0e6b3a5e96243f64557d1ef906df25) format('woff2')}
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:800;font-display:swap;src:url(/_blob/7b4a2090ead4dccd1d7ccb558ebc6851) format('woff2')}
@font-face{font-family:'IBM Plex Mono';font-style:normal;font-weight:400;font-display:swap;src:url(/_blob/1e214ac2b53e78b8f4db22f9ece41c8e) format('woff2')}
@font-face{font-family:'IBM Plex Mono';font-style:normal;font-weight:500;font-display:swap;src:url(/_blob/6dc1d955f5b91422606f8bb408094286) format('woff2')}
@font-face{font-family:'IBM Plex Sans';font-style:normal;font-weight:400;font-display:swap;src:url(/_blob/ce0ce136fde5a0890d191cc5be5fbe14) format('woff2')}
@font-face{font-family:'IBM Plex Sans';font-style:normal;font-weight:500;font-display:swap;src:url(/_blob/087d70a714fffaca53cb9058c9753be8) format('woff2')}
@font-face{font-family:'IBM Plex Sans';font-style:normal;font-weight:600;font-display:swap;src:url(/_blob/42d1325b29f650a2c37169562f6dd00f) format('woff2')}
body{margin:0;background:#F4F5F2;color:#16181D;font-family:"IBM Plex Sans",system-ui,sans-serif}
a{color:#9A5B07}a:hover{color:#6E4105}
</style>
</helmet>
<div style="width: 100%; min-height: 100vh; background: #F4F5F2; color: #16181D; font-family: 'IBM Plex Sans', system-ui, sans-serif; display: flex; flex-wrap: wrap">

<nav aria-label="Console" style="flex: 1 1 220px; max-width: 260px; background: #16181D; color: #C9CCD1; padding: 24px 16px; display: flex; flex-direction: column; gap: 4px; box-sizing: border-box">
<div style="display: flex; align-items: center; gap: 10px; padding: 0 8px 20px">
<svg width="26" height="26" viewBox="0 0 32 32" aria-hidden="true"><path d="M16 3 27 9.5v13L16 29 5 22.5v-13Z" fill="none" stroke="#FFFFFF" stroke-width="2"/><path d="M16 10 21 13v6l-5 3-5-3v-6Z" fill="{{accent}}"/></svg>
<span style="font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 20px; color: #FFFFFF">nect4r</span>
</div>
<sc-for list="{{nav}}" as="n" hint-placeholder-count="7">
<a href="#" style="{{n.style}}">{{n.label}}</a>
</sc-for>
<div style="margin-top: auto"></div>
<label style="display: flex; flex-direction: column; gap: 4px; padding: 0 8px 12px; font-size: 12px; color: #C9CCD1">Language<select style="min-height: 40px; padding: 0 10px; border-radius: 8px; border: 1px solid #2C2F36; background: #16181D; color: #FFFFFF; font: inherit"><option>English</option><option>Français</option></select></label>
<div style="padding: 16px 8px 0; border-top: 1px solid #2C2F36; font-size: 13px">Organisation <strong style="color: #FFFFFF; font-weight: 600">Acme Labs</strong> · sample</div>
</nav>

<main style="flex: 999 1 640px; min-width: 0; padding: 32px; box-sizing: border-box; display: flex; flex-direction: column; gap: 24px">

<div style="display: flex; flex-wrap: wrap; gap: 16px; align-items: end; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">December · all services</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 36px; letter-spacing: -0.02em">Usage and billing</h1>
<p style="margin: 0; font-size: 15px; color: #3A3E45">Every token, accounted for — reserved at worst case before each call, settled on the provider’s own counts after.</p>
<p style="margin: 0; font-size: 15px; color: #3A3E45"><strong>Two counters, never mixed.</strong> Your usage: what you spend yourself. Your customers’ usage: what your customers spend on their credits, and you collect.</p>
</div>
<div role="group" aria-label="Group by" style="display: flex; flex-wrap: wrap; border: 1.5px solid #16181D; border-radius: 10px; overflow: hidden">
<sc-for list="{{groups}}" as="g" hint-placeholder-count="5">
<button type="button" onClick="{{g.pick}}" aria-pressed="{{g.on}}" style="{{g.style}}">{{g.label}}</button>
</sc-for>
</div>
</div>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 16px">
<sc-for list="{{totals}}" as="t" hint-placeholder-count="4">
<div style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 18px; display: flex; flex-direction: column; gap: 6px">
<span style="font-size: 13px; color: #5B5F66">{{t.label}}</span>
<span style="font-family: 'Bricolage Grotesque', sans-serif; font-size: 26px; font-weight: 600; font-variant-numeric: tabular-nums">{{t.value}}</span>
<span style="font-size: 12px; color: #5B5F66">{{t.hint}}</span>
</div>
</sc-for>
</div>

<section aria-labelledby="by-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; overflow: hidden">
<h2 id="by-h" style="margin: 0; padding: 18px 20px; font-size: 18px; font-weight: 600; border-bottom: 1px solid #ECEDE8">By {{groupLabel}}</h2>
<div style="overflow-x: auto">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; min-width: 820px; font-variant-numeric: tabular-nums">
<thead>
<tr style="text-align: left; color: #5B5F66; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase">
<th scope="col" style="padding: 12px 20px; font-weight: 600">{{groupLabel}}</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600; text-align: right">Calls</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600; text-align: right">Tokens in / out</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600; text-align: right">Cached</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600; text-align: right">Spend</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Budget</th>
</tr>
</thead>
<tbody>
<sc-for list="{{rows}}" as="r" hint-placeholder-count="5">
<tr style="border-top: 1px solid #ECEDE8">
<td style="padding: 14px 20px"><div style="font-weight: 600">{{r.name}}</div><div style="font-size: 12px; color: #5B5F66">{{r.sub}}</div></td>
<td style="padding: 14px 20px; text-align: right">{{r.calls}}</td>
<td style="padding: 14px 20px; text-align: right; font-family: 'IBM Plex Mono', monospace; font-size: 13px">{{r.tokens}}</td>
<td style="padding: 14px 20px; text-align: right">{{r.cached}}</td>
<td style="padding: 14px 20px; text-align: right; font-weight: 600">{{r.spend}}</td>
<td style="padding: 14px 20px; min-width: 180px"><div style="display: flex; flex-direction: column; gap: 6px"><div style="height: 6px; border-radius: 3px; background: #ECEDE8" aria-hidden="true"><div style="{{r.bar}}"></div></div><span style="font-size: 12px; color: #5B5F66">{{r.budget}}</span></div></td>
</tr>
</sc-for>
</tbody>
</table>
</div>
</section>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 20px">
<section aria-labelledby="task-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 12px">
<h2 id="task-h" style="margin: 0; font-size: 18px; font-weight: 600">What each piece of work cost</h2>
<p style="margin: 0; font-size: 14px; color: #3A3E45">Calls signed with a task header roll up to the task — the cost of “add a fuel filter”, not only of a key.</p>
<sc-for list="{{tasks}}" as="w" hint-placeholder-count="4">
<div style="display: flex; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid #F0F1EC; font-size: 14px"><span><span style="font-weight: 600">{{w.name}}</span> <span style="color: #5B5F66">· {{w.agent}} · {{w.steps}} steps</span></span><span style="font-variant-numeric: tabular-nums; font-weight: 600">{{w.cost}}</span></div>
</sc-for>
</section>

<section aria-labelledby="bill-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 12px">
<h2 id="bill-h" style="margin: 0; font-size: 18px; font-weight: 600">Billing</h2>
<sc-for list="{{billing}}" as="b" hint-placeholder-count="4">
<div style="display: flex; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid #F0F1EC; font-size: 14px"><span style="color: #3A3E45">{{b.what}}</span><span style="font-weight: 600">{{b.value}}</span></div>
</sc-for>
<div style="display: flex; flex-wrap: wrap; gap: 10px; padding-top: 6px">
<button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Export CSV</button>
<button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Send to OpenMeter</button>
<button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Prometheus endpoint</button>
</div>
</section>
</div>

<p style="margin: 0; font-size: 13px; color: #5B5F66">Sample data. With your own provider keys, nect4r measures and caps; your providers bill you directly.</p>
</main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#E8A33D","options":["#E8A33D","#D9901A","#F2B653"]},"$preview":{"width":1360,"height":2200}}'>
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { group: 'Service' }; }
  renderVals() {
    const navItem = (label, on) => ({ label, style: 'display:flex;align-items:center;min-height:40px;padding:0 12px;border-radius:8px;text-decoration:none;font-size:15px;' + (on ? 'background:#2C2F36;color:#FFFFFF;font-weight:600' : 'color:#C9CCD1') });
    const groups = ['Service', 'Key', 'Customer', 'Session', 'Model', 'Member'].map((label) => {
      const on = this.state.group === label;
      return { label, on, pick: () => this.setState({ group: label }), style: 'min-height:44px;padding:0 14px;border:0;font:inherit;font-weight:600;' + (on ? 'background:#16181D;color:#FFFFFF' : 'background:#FFFFFF;color:#16181D') };
    });
    const bar = (pct) => 'height:6px;border-radius:3px;width:' + pct + '%;background:' + (pct >= 80 ? '#C26A0A' : '#16181D');
    const data = {
      Service: [
        { name: 'support-bot', sub: '3 keys', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: '62% of monthly budget', bar: bar(62) },
        { name: 'search-assist', sub: '2 keys', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: '28% of monthly budget', bar: bar(28) },
        { name: 'ci-evals', sub: '1 key', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: '91% of monthly budget', bar: bar(91) }
      ],
      Key: [
        { name: 'prod-backend', sub: 'support-bot', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: '54% of key budget', bar: bar(54) },
        { name: 'agent-desk', sub: 'support-bot · OAuth', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'per-user daily cap', bar: bar(40) },
        { name: 'ci-evals', sub: 'ci-evals', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: '91% of key budget', bar: bar(91) }
      ],
      Customer: [
        { name: 'customer · Bloom Studio', sub: 'Pro pack · auto top-up on', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'credits left: 64%', bar: bar(36) },
        { name: 'customer · Nordwind', sub: 'Starter pack · auto top-up off', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'credits left: 9%', bar: bar(91) },
        { name: 'customer · Atelier 12', sub: 'paused · credits exhausted', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'top-up refused', bar: bar(100) }
      ],
      Session: [
        { name: 'refund-flow', sub: 'agent-desk', calls: '41', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'session cap', bar: bar(66) },
        { name: 'onboarding-42', sub: 'prod-backend', calls: '23', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'session cap', bar: bar(30) },
        { name: '(no session)', sub: 'prod-backend', calls: '312', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'no cap', bar: bar(0) }
      ],
      Model: [
        { name: 'deepseek-v4.1-flash', sub: 'your Vertex account', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'priced from your table', bar: bar(48) },
        { name: 'gemini-3.8-flash', sub: 'your Vertex account', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'priced from your table', bar: bar(35) },
        { name: 'local · llama', sub: 'your GPU', calls: '[N]', tokens: '[IN] / [OUT]', cached: '—', spend: '[AMOUNT]', budget: 'at the rate you declare', bar: bar(10) }
      ],
      Member: [
        { name: 'developer A', sub: 'short-lived tokens', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'within service limits', bar: bar(20) },
        { name: 'developer B', sub: 'short-lived tokens', calls: '[N]', tokens: '[IN] / [OUT]', cached: '[%]', spend: '[AMOUNT]', budget: 'within service limits', bar: bar(12) }
      ]
    };
    return {
      accent: this.props.accent ?? '#E8A33D',
      nav: [navItem('Overview', false), navItem('Services', false), navItem('Keys', false), navItem('Customers', false), navItem('Tools (MCP) · soon', false), navItem('Members & roles · soon', false), navItem('Sessions & trace', false), navItem('Usage & billing', true), navItem('Audit log · soon', false)],
      groups,
      groupLabel: this.state.group,
      rows: data[this.state.group],
      totals: [
        { label: 'Your usage', value: '[AMOUNT]', hint: 'what you spend yourself, with your service keys' },
        { label: 'Your customers’ usage', value: '[AMOUNT]', hint: 'spent on their credits — yours to collect' },
        { label: 'Reserved, not settled', value: '[AMOUNT]', hint: 'calls in flight, worst case' },
        { label: 'Saved by cache', value: '[AMOUNT]', hint: 'cached input, priced lower' },
        { label: 'Refused by a cap', value: '[COUNT] calls', hint: 'a step finished first' }
      ],
      tasks: [
        { name: 'add a fuel filter', agent: 'coder', steps: 4, cost: '[AMOUNT]' },
        { name: 'summarise open tickets', agent: 'teammate', steps: 1, cost: '[AMOUNT]' },
        { name: 'nightly catalogue import', agent: 'ingest', steps: 7, cost: '[AMOUNT]' },
        { name: 'weekly report', agent: 'reporter', steps: 2, cost: '[AMOUNT]' }
      ],
      billing: [
        { what: 'Plan', value: 'Bring your keys' },
        { what: 'Your providers bill you for', value: 'model tokens' },
        { what: 'nect4r bills you for', value: '[YOUR PRICE]' },
        { what: 'Next invoice', value: '[DATE]' }
      ]
    };
  }
}
</script>
</body>
</html>

````
