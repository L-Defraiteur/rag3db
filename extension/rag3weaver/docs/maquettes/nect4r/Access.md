# Access — page de la maquette

Source de la page `Access.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>nect4r console — access</title>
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

<main style="flex: 999 1 640px; min-width: 0; padding: 32px; box-sizing: border-box; display: flex; flex-direction: column; gap: 28px">
<div role="region" aria-label="Product events consent" style="display: flex; flex-wrap: wrap; gap: 12px; align-items: center; justify-content: space-between; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 14px 18px">
<p style="margin: 0; font-size: 14px; color: #3A3E45; flex: 1 1 360px">Help us improve nect4r: share anonymous product events (pages opened, buttons used — never your requests, keys or emails)? Nothing is sent until you say yes.</p>
<div style="display: flex; gap: 8px"><button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Not now</button><button type="button" style="min-height: 44px; padding: 0 16px; border-radius: 10px; border: 0; background: #16181D; color: #FFFFFF; font: inherit; font-weight: 600">Share anonymously</button></div>
</div>

<div style="display: flex; flex-wrap: wrap; gap: 16px; align-items: end; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">Services › support-bot</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 36px; letter-spacing: -0.02em">support-bot</h1>
<p style="margin: 0; font-size: 15px; color: #3A3E45">A service groups the keys, limits and trace of one application. Its keys never see another service.</p>
</div>
<div style="display: flex; gap: 10px; flex-wrap: wrap">
<button type="button" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Audit log</button>
<button type="button" onClick="{{openNew}}" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: #16181D; color: #FFFFFF; font: inherit; font-weight: 600">New key</button>
</div>
</div>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 16px">
<sc-for list="{{stats}}" as="s" hint-placeholder-count="4">
<div style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 18px; display: flex; flex-direction: column; gap: 8px">
<span style="font-size: 13px; color: #5B5F66">{{s.label}}</span>
<span style="font-family: 'Bricolage Grotesque', sans-serif; font-size: 26px; font-weight: 600; font-variant-numeric: tabular-nums">{{s.value}}</span>
<div style="height: 6px; border-radius: 3px; background: #ECEDE8" aria-hidden="true"><div style="{{s.bar}}"></div></div>
<span style="font-size: 12px; color: #5B5F66">{{s.hint}}</span>
</div>
</sc-for>
</div>

<section aria-labelledby="keys-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; overflow: hidden">
<h2 id="keys-h" style="margin: 0; padding: 18px 20px; font-size: 18px; font-weight: 600; border-bottom: 1px solid #ECEDE8">Keys</h2>
<div style="overflow-x: auto">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; min-width: 860px; font-variant-numeric: tabular-nums">
<thead>
<tr style="text-align: left; color: #5B5F66; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase">
<th scope="col" style="padding: 12px 20px; font-weight: 600">Key</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Kind</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Models</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Network</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Quota</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Expires</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">State</th>
</tr>
</thead>
<tbody>
<sc-for list="{{keys}}" as="k" hint-placeholder-count="4">
<tr style="border-top: 1px solid #ECEDE8">
<td style="padding: 14px 20px"><div style="font-weight: 600">{{k.name}}</div><div style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; color: #5B5F66">{{k.prefix}}</div></td>
<td style="padding: 14px 20px">{{k.kind}}</td>
<td style="padding: 14px 20px; font-family: 'IBM Plex Mono', monospace; font-size: 13px">{{k.models}}</td>
<td style="padding: 14px 20px; font-family: 'IBM Plex Mono', monospace; font-size: 13px">{{k.network}}</td>
<td style="padding: 14px 20px">{{k.quota}}</td>
<td style="padding: 14px 20px">{{k.expires}}</td>
<td style="padding: 14px 20px"><span style="{{k.pill}}">{{k.state}}</span></td>
</tr>
</sc-for>
</tbody>
</table>
</div>
</section>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 20px">

<section aria-labelledby="pol-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 18px">
<h2 id="pol-h" style="margin: 0; font-size: 18px; font-weight: 600">Key policy · prod-backend</h2>

<div style="display: flex; flex-direction: column; gap: 8px">
<span style="font-size: 13px; font-weight: 600">Allowed networks</span>
<div style="display: flex; flex-wrap: wrap; gap: 8px">
<sc-for list="{{cidrs}}" as="c" hint-placeholder-count="3">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 13px; padding: 6px 10px; border-radius: 8px; background: #F4F5F2; border: 1px solid #DEE0DA">{{c}}</span>
</sc-for>
</div>
<span style="font-size: 12px; color: #5B5F66">A call from any other address is refused before it reaches a provider, and logged.</span>
</div>

<div style="display: flex; flex-direction: column; gap: 10px">
<span style="font-size: 13px; font-weight: 600">Limits</span>
<sc-for list="{{limits}}" as="l" hint-placeholder-count="4">
<div style="display: flex; justify-content: space-between; gap: 12px; font-size: 14px; padding: 8px 0; border-bottom: 1px solid #F0F1EC"><span style="color: #3A3E45">{{l.what}}</span><span style="font-family: 'IBM Plex Mono', monospace">{{l.value}}</span></div>
</sc-for>
<span style="font-size: 12px; color: #5B5F66">Reserved at worst case before each call. A capped run finishes its step, then stops with a clear message.</span>
</div>

<div style="display: flex; flex-direction: column; gap: 8px">
<span style="font-size: 13px; font-weight: 600">Scopes</span>
<sc-for list="{{scopes}}" as="sc" hint-placeholder-count="5">
<label style="display: flex; align-items: center; gap: 10px; font-size: 14px; min-height: 32px"><input type="checkbox" checked="{{sc.on}}" style="width: 18px; height: 18px; accent-color: #16181D"><span>{{sc.label}}</span></label>
</sc-for>
</div>

<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-size: 13px; font-weight: 600">Rotation</span>
<span style="font-size: 14px; color: #3A3E45">Every 90 days, with a 7-day overlap where old and new keys both work. Refresh tokens for user apps live 30 days, access tokens 1 hour.</span>
</div>
</section>

<section aria-labelledby="who-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 16px">
<h2 id="who-h" style="margin: 0; font-size: 18px; font-weight: 600">Who can do what</h2>
<div style="overflow-x: auto">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; min-width: 420px">
<thead>
<tr style="text-align: left; color: #5B5F66; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase">
<th scope="col" style="padding: 8px 0; font-weight: 600">Role</th>
<th scope="col" style="padding: 8px 0; font-weight: 600">Can</th>
</tr>
</thead>
<tbody>
<sc-for list="{{roles}}" as="r" hint-placeholder-count="5">
<tr style="border-top: 1px solid #ECEDE8">
<td style="padding: 12px 12px 12px 0; font-weight: 600; white-space: nowrap">{{r.name}}</td>
<td style="padding: 12px 0; color: #3A3E45">{{r.can}}</td>
</tr>
</sc-for>
</tbody>
</table>
</div>
<span style="font-size: 13px; font-weight: 600; padding-top: 6px">Recent access events</span>
<sc-for list="{{audit}}" as="a" hint-placeholder-count="4">
<div style="display: flex; gap: 12px; font-size: 13px; padding: 8px 0; border-bottom: 1px solid #F0F1EC"><span style="font-family: 'IBM Plex Mono', monospace; color: #5B5F66; white-space: nowrap">{{a.at}}</span><span style="color: #3A3E45">{{a.what}}</span></div>
</sc-for>
</section>
</div>

<sc-if value="{{showNew}}" hint-placeholder-val="{{ false }}">
<section aria-labelledby="new-h" style="background: #FFFFFF; border: 2px solid #16181D; border-radius: 14px; padding: 24px; display: flex; flex-direction: column; gap: 16px">
<h2 id="new-h" style="margin: 0; font-size: 18px; font-weight: 600">New key for support-bot</h2>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 16px">
<label style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600">Name<input type="text" value="staging-backend" style="min-height: 44px; padding: 0 12px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-weight: 400"></label>
<label style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600">Kind<select style="min-height: 44px; padding: 0 12px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-weight: 400; background: #FFFFFF"><option>Service key — your own calls, billed to you</option><option>Customer key — for one of your customers, billed to their credits</option><option>Customer key · OAuth (user app, refresh tokens)</option><option>Admin key — manage customers, credits and keys; no model calls</option></select></label>
<label style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600">Allowed networks<input type="text" value="10.20.0.0/16" style="min-height: 44px; padding: 0 12px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-family: 'IBM Plex Mono', monospace; font-weight: 400"></label>
<label style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600">Monthly budget<input type="text" value="[YOUR AMOUNT]" style="min-height: 44px; padding: 0 12px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-weight: 400"></label>
</div>
<div style="display: flex; gap: 10px; flex-wrap: wrap">
<button type="button" onClick="{{closeNew}}" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: {{accent}}; color: #16181D; font: inherit; font-weight: 600">Create key</button>
<button type="button" onClick="{{closeNew}}" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 1.5px solid #16181D; background: transparent; color: #16181D; font: inherit; font-weight: 600">Cancel</button>
</div>
<span style="font-size: 12px; color: #5B5F66">The secret is shown once. nect4r keeps only its hash.</span>
</section>
</sc-if>

</main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#E8A33D","options":["#E8A33D","#D9901A","#F2B653"]},"$preview":{"width":1360,"height":2400}}'>
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { showNew: false }; }
  renderVals() {
    const navItem = (label, on) => ({ label, style: 'display:flex;align-items:center;min-height:40px;padding:0 12px;border-radius:8px;text-decoration:none;font-size:15px;' + (on ? 'background:#2C2F36;color:#FFFFFF;font-weight:600' : 'color:#C9CCD1') });
    const pill = (kind) => ({
      active: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#E3F1EA;color:#1D5B3C',
      rotating: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#FBEBD0;color:#7A4A04',
      revoked: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#ECEDE8;color:#4A4E55'
    })[kind];
    const bar = (pct, warn) => 'height:6px;border-radius:3px;width:' + pct + '%;background:' + (warn ? '#C26A0A' : '#16181D');
    return {
      accent: this.props.accent ?? '#E8A33D',
      showNew: this.state.showNew,
      openNew: () => this.setState({ showNew: true }),
      closeNew: () => this.setState({ showNew: false }),
      nav: [navItem('Overview', false), navItem('Services', true), navItem('Keys', false), navItem('Customers', false), navItem('Tools (MCP) · soon', false), navItem('Members & roles · soon', false), navItem('Sessions & trace', false), navItem('Usage & billing', false), navItem('Audit log · soon', false)],
      stats: [
        { label: 'Spend this month', value: '[AMOUNT]', hint: 'of the service budget', bar: bar(62, false) },
        { label: 'Tokens today', value: '[TOKENS]', hint: 'of the daily quota', bar: bar(81, true) },
        { label: 'Requests per minute', value: '[RPM]', hint: 'peak, against the limit', bar: bar(34, false) },
        { label: 'Refused calls', value: '[COUNT]', hint: 'network or quota, last 24 h', bar: bar(8, false) }
      ],
      keys: [
        { name: 'prod-backend', prefix: 'nk_live_7f3a…', kind: 'Service key', models: 'deepseek-v4.1-flash, gemini-3.8-flash', network: '10.20.0.0/16, 203.0.113.8/32', quota: 'daily tokens · monthly budget', expires: 'rotates in 41 d', state: 'active', pill: pill('active') },
        { name: 'prod-backend (previous)', prefix: 'nk_live_2c91…', kind: 'Service key', models: 'same as above', network: 'same as above', quota: 'shared', expires: 'in 6 d', state: 'rotating', pill: pill('rotating') },
        { name: 'agent-desk', prefix: 'nk_app_b410…', kind: 'Customer key · OAuth', models: 'claude via the user’s account', network: 'any', quota: 'per user, per day', expires: 'refresh 30 d', state: 'active', pill: pill('active') },
        { name: 'ci-evals', prefix: 'nk_live_90de…', kind: 'Service key · short-lived', models: 'gemini-3.8-flash-lite', network: 'CI runners only', quota: 'per run', expires: 'expired', state: 'revoked', pill: pill('revoked') },
        { name: 'billing-sync', prefix: 'nk_adm_5e07…', kind: 'Admin key', models: 'none — administration only', network: '203.0.113.8/32', quota: '—', expires: 'rotates in 88 d', state: 'active', pill: pill('active') }
      ],
      cidrs: ['10.20.0.0/16', '203.0.113.8/32', '2001:db8:4::/48'],
      limits: [
        { what: 'Requests per minute', value: '[LIMIT]' },
        { what: 'Tokens per day (in + out)', value: '[LIMIT]' },
        { what: 'Budget per month', value: '[AMOUNT]' },
        { what: 'Budget per session', value: '[AMOUNT]' },
        { what: 'Max output tokens per call', value: '[LIMIT]' }
      ],
      scopes: [
        { label: 'Chat completions', on: true },
        { label: 'Embeddings', on: true },
        { label: 'Tools: memory recall and write', on: false },
        { label: 'Sessions and searchable trace', on: true },
        { label: 'Read usage of this service', on: true }
      ],
      roles: [
        { name: 'Owner', can: 'everything, including deleting the service and changing billing' },
        { name: 'Admin', can: 'create, rotate and revoke keys; set limits and networks; invite members' },
        { name: 'Developer', can: 'create short-lived tokens within the service’s limits; read its trace' },
        { name: 'Billing', can: 'read usage and invoices; set budgets; no keys, no trace' },
        { name: 'Auditor', can: 'read the audit log and access events, nothing else' }
      ],
      audit: [
        { at: '16:41', what: 'Call from 198.51.100.23 refused: address outside prod-backend’s networks' },
        { at: '15:02', what: 'prod-backend rotated by an admin; the previous key keeps working for 7 days' },
        { at: '11:17', what: 'Daily token quota of ci-evals reached; 4 calls refused' },
        { at: '09:30', what: 'Budget per session lowered by billing' }
      ]
    };
  }
}
</script>
</body>
</html>

````
