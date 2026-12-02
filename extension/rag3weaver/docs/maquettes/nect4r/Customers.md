# Customers — page de la maquette

Source de la page `Customers.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>nect4r console — customers</title>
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
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">Your customers · each in their own database</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 36px; letter-spacing: -0.02em">Customers</h1>
<p style="margin: 0; font-size: 15px; color: #3A3E45; max-width: 68ch">The people and companies you sell to. Each has customer keys, credits from your catalogue, sessions and a trace — stored apart from everyone else’s, and readable through your admin key: “what credits does this customer of mine have left?”</p>
</div>
<div style="display: flex; flex-wrap: wrap; gap: 10px">
<button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Import customers</button>
<button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 0; background: #16181D; color: #FFFFFF; font: inherit; font-weight: 600">Add a customer</button>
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

<div style="display: flex; flex-wrap: wrap; gap: 24px; align-items: flex-start">
<section aria-labelledby="list-h" style="flex: 3 1 520px; min-width: 0; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; overflow: hidden">
<h2 id="list-h" style="margin: 0; padding: 18px 20px; font-size: 18px; font-weight: 600; border-bottom: 1px solid #ECEDE8">All customers</h2>
<div style="overflow-x: auto">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; font-variant-numeric: tabular-nums">
<thead><tr style="text-align: left; color: #5B5F66; background: #FAFAF8">
<th scope="col" style="padding: 12px 20px; font-weight: 600">Customer</th><th scope="col" style="padding: 12px 20px; font-weight: 600">Plan</th><th scope="col" style="padding: 12px 20px; font-weight: 600">Credits left</th><th scope="col" style="padding: 12px 20px; font-weight: 600">This month</th><th scope="col" style="padding: 12px 20px; font-weight: 600">State</th>
</tr></thead>
<tbody>
<sc-for list="{{customers}}" as="c" hint-placeholder-count="5">
<tr style="{{c.rowStyle}}">
<td style="padding: 12px 20px"><button type="button" onClick="{{c.pick}}" style="min-height: 44px; padding: 0; border: 0; background: transparent; font: inherit; font-weight: 600; color: #16181D; text-align: left; cursor: pointer">{{c.name}}</button><div style="font-size: 12px; color: #5B5F66">{{c.keys}}</div></td>
<td style="padding: 12px 20px">{{c.plan}}</td>
<td style="padding: 12px 20px"><div>{{c.credits}}</div><div style="height: 6px; border-radius: 3px; background: #ECEDE8; margin-top: 6px"><div style="{{c.bar}}"></div></div></td>
<td style="padding: 12px 20px">{{c.month}}</td>
<td style="padding: 12px 20px"><span style="{{c.pill}}">{{c.state}}</span></td>
</tr>
</sc-for>
</tbody>
</table>
</div>
</section>

<section aria-labelledby="one-h" style="flex: 2 1 360px; min-width: 0; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 16px">
<h2 id="one-h" style="margin: 0; font-size: 18px; font-weight: 600">{{one.name}}</h2>
<dl style="margin: 0; display: grid; grid-template-columns: auto 1fr; gap: 8px 16px; font-size: 14px">
<sc-for list="{{one.facts}}" as="f" hint-placeholder-count="6"><dt style="color: #5B5F66">{{f.what}}</dt><dd style="margin: 0; font-weight: 500">{{f.value}}</dd></sc-for>
</dl>
<div style="display: flex; flex-direction: column; gap: 8px">
<h3 style="margin: 0; font-size: 15px; font-weight: 600">Automatic top-up</h3>
<p style="margin: 0; font-size: 14px; color: #3A3E45">{{one.topup}}</p>
</div>
<div style="display: flex; flex-wrap: wrap; gap: 8px">
<button type="button" style="min-height: 44px; padding: 0 14px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Add credits</button>
<button type="button" style="min-height: 44px; padding: 0 14px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">New customer key</button>
<button type="button" style="min-height: 44px; padding: 0 14px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Sessions and trace</button>
</div>
</section>
</div>

<div style="display: flex; flex-wrap: wrap; gap: 24px; align-items: flex-start">
<section aria-labelledby="cat-h" style="flex: 1 1 420px; min-width: 0; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 12px">
<h2 id="cat-h" style="margin: 0; font-size: 18px; font-weight: 600">Your catalogue</h2>
<p style="margin: 0; font-size: 14px; color: #3A3E45">What you sell to your customers, at your prices. Declared once; your customers buy from it.</p>
<sc-for list="{{packs}}" as="p" hint-placeholder-count="3">
<div style="display: flex; flex-wrap: wrap; gap: 8px; justify-content: space-between; align-items: baseline; border-top: 1px solid #ECEDE8; padding-top: 12px">
<span style="font-weight: 600">{{p.name}}</span><span style="font-size: 14px; color: #3A3E45">{{p.body}}</span><span style="font-family: 'Bricolage Grotesque', sans-serif; font-weight: 600">{{p.price}}</span>
</div>
</sc-for>
</section>

<section aria-labelledby="pay-h" style="flex: 1 1 420px; min-width: 0; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 12px">
<h2 id="pay-h" style="margin: 0; font-size: 18px; font-weight: 600">How your customers pay</h2>
<sc-for list="{{payments}}" as="m" hint-placeholder-count="3">
<label style="display: flex; gap: 12px; align-items: flex-start; border-top: 1px solid #ECEDE8; padding-top: 12px; font-size: 14px">
<input type="radio" name="payment" checked="{{m.on}}" style="width: 20px; height: 20px; margin-top: 2px">
<span style="display: flex; flex-direction: column; gap: 4px"><strong style="font-weight: 600">{{m.name}}</strong><span style="color: #3A3E45">{{m.body}}</span></span>
</label>
</sc-for>
</section>
</div>

<p style="margin: 0; font-size: 13px; color: #5B5F66">Sample data. Prices are yours to set: [YOUR PRICE]. Each customer’s data lives in its own database; another account’s key can never reach it.</p>
</main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#E8A33D","options":["#E8A33D","#D9901A","#F2B653"]},"$preview":{"width":1360,"height":2200}}'>
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { picked: 0 }; }
  renderVals() {
    const navItem = (label, on) => ({ label, style: 'display:flex;align-items:center;min-height:40px;padding:0 12px;border-radius:8px;text-decoration:none;font-size:15px;' + (on ? 'background:#2C2F36;color:#FFFFFF;font-weight:600' : 'color:#C9CCD1') });
    const pill = (k) => 'display:inline-flex;align-items:center;min-height:26px;padding:0 10px;border-radius:13px;font-size:12px;font-weight:600;' + (k === 'active' ? 'background:#E3F1E6;color:#1F5F32' : k === 'low' ? 'background:#FBEBD3;color:#7A4306' : 'background:#F6DEDC;color:#8A2A22');
    const bar = (pct) => 'height:6px;border-radius:3px;width:' + pct + '%;background:' + (pct <= 15 ? '#C26A0A' : '#16181D');
    const list = [
      { name: 'Bloom Studio', keys: '2 customer keys', plan: 'Pro pack', credits: '64% · [AMOUNT]', pct: 64, month: '[AMOUNT]', state: 'active', topup: 'On: when credits fall under 20%, buy one Pro pack on their saved card. Monthly limit [AMOUNT].' },
      { name: 'Nordwind', keys: '1 customer key · OAuth', plan: 'Starter pack', credits: '9% · [AMOUNT]', pct: 9, month: '[AMOUNT]', state: 'low', topup: 'Off: they will be told at 10% and paused at zero.' },
      { name: 'Atelier 12', keys: '1 customer key', plan: 'Starter pack', credits: '0 · paused', pct: 0, month: '[AMOUNT]', state: 'paused', topup: 'Tried on [DATE]: the payment was refused. Calls answer “credits_exhausted” until credits are added.' },
      { name: 'Kestrel Data', keys: '3 customer keys', plan: 'Team pack', credits: '81% · [AMOUNT]', pct: 81, month: '[AMOUNT]', state: 'active', topup: 'On: when credits fall under 25%, buy one Team pack. Monthly limit [AMOUNT].' }
    ];
    const one = list[this.state.picked];
    return {
      accent: this.props.accent ?? '#E8A33D',
      nav: [navItem('Overview', false), navItem('Services', false), navItem('Keys', false), navItem('Customers', true), navItem('Tools (MCP) · soon', false), navItem('Members & roles · soon', false), navItem('Sessions & trace', false), navItem('Usage & billing', false), navItem('Audit log · soon', false)],
      totals: [
        { label: 'Customers', value: '[COUNT]', hint: 'each in their own database' },
        { label: 'Your customers’ usage', value: '[AMOUNT]', hint: 'this month, on their credits' },
        { label: 'Collected from top-ups', value: '[AMOUNT]', hint: 'automatic and manual' },
        { label: 'Paused for no credits', value: '[COUNT]', hint: 'calls refused, with a clear code' }
      ],
      customers: list.map((c, i) => ({ ...c, bar: bar(c.pct), pill: pill(c.state), pick: () => this.setState({ picked: i }), rowStyle: 'border-top:1px solid #ECEDE8;' + (i === this.state.picked ? 'background:#FBF6EC' : '') })),
      one: { name: one.name, topup: one.topup, facts: [
        { what: 'Plan', value: one.plan },
        { what: 'Credits left', value: one.credits },
        { what: 'Spent this month', value: one.month },
        { what: 'Keys', value: one.keys },
        { what: 'Sessions this month', value: '[COUNT]' },
        { what: 'Time zone', value: 'Europe/Paris · invoices at their midnight' }
      ] },
      packs: [
        { name: 'Starter pack', body: '[N] credits · deepseek and gemini flash', price: '[YOUR PRICE]' },
        { name: 'Pro pack', body: '[N] credits · all models, sessions, trace', price: '[YOUR PRICE]' },
        { name: 'Team pack', body: '[N] credits · shared by their members', price: '[YOUR PRICE]' }
      ],
      payments: [
        { name: 'Stripe Connect', body: 'Your customers pay you through your own Stripe account; nect4r keeps its share as it goes.', on: true },
        { name: 'Your own checkout', body: 'Keep your billing. Call our API to add credits — “credit this customer with 50 €” — or receive a signed webhook when credits run low.', on: false },
        { name: 'Bank transfer and invoices', body: 'For larger customers: nect4r drafts the invoice, you confirm the transfer, credits follow.', on: false }
      ]
    };
  }
}
</script>
</body>
</html>

````
