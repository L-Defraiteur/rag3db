# Tools — page de la maquette

Source de la page `Tools.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>nect4r console — tools (MCP)</title>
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
<sc-for list="{{nav}}" as="n" hint-placeholder-count="8">
<a href="#" style="{{n.style}}">{{n.label}}</a>
</sc-for>
<div style="margin-top: auto"></div>
<label style="display: flex; flex-direction: column; gap: 4px; padding: 0 8px 12px; font-size: 12px; color: #C9CCD1">Language<select style="min-height: 40px; padding: 0 10px; border-radius: 8px; border: 1px solid #2C2F36; background: #16181D; color: #FFFFFF; font: inherit"><option>English</option><option>Français</option></select></label>
<div style="padding: 16px 8px 0; border-top: 1px solid #2C2F36; font-size: 13px">Organisation <strong style="color: #FFFFFF; font-weight: 600">Acme Labs</strong> · sample</div>
</nav>

<main style="flex: 999 1 640px; min-width: 0; padding: 32px; box-sizing: border-box; display: flex; flex-direction: column; gap: 24px">
<p role="note" style="margin: 0; padding: 12px 16px; border-radius: 12px; background: #FBEBD3; color: #7A4306; font-size: 14px; font-weight: 500">Coming soon — MCP tools are planned after the first release. This screen shows where they are heading.</p>

<div style="display: flex; flex-wrap: wrap; gap: 16px; align-items: end; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">support-bot</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 36px; letter-spacing: -0.02em">Tools (MCP)</h1>
<p style="margin: 0; font-size: 15px; color: #3A3E45; max-width: 62ch">Put your MCP servers behind the same keys as your models. Choose which tools each key may call; every call lands in the same trace and ledger.</p>
</div>
<button type="button" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: #16181D; color: #FFFFFF; font: inherit; font-weight: 600">Connect an MCP server</button>
</div>

<section aria-labelledby="srv-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; overflow: hidden">
<h2 id="srv-h" style="margin: 0; padding: 18px 20px; font-size: 18px; font-weight: 600; border-bottom: 1px solid #ECEDE8">Servers</h2>
<sc-for list="{{servers}}" as="s" hint-placeholder-count="4">
<button type="button" onClick="{{s.pick}}" style="{{s.style}}">
<span style="display: flex; flex-direction: column; gap: 4px; text-align: left">
<span style="font-weight: 600">{{s.name}}</span>
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; color: #5B5F66">{{s.where}}</span>
</span>
<span style="display: flex; gap: 16px; align-items: center; font-size: 13px; color: #3A3E45; flex-wrap: wrap; justify-content: end">
<span>{{s.auth}}</span><span>{{s.tools}} tools</span><span style="{{s.pill}}">{{s.kind}}</span>
</span>
</button>
</sc-for>
</section>

<section aria-labelledby="tools-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; overflow: hidden">
<div style="padding: 18px 20px; border-bottom: 1px solid #ECEDE8; display: flex; flex-wrap: wrap; gap: 8px; justify-content: space-between; align-items: baseline">
<h2 id="tools-h" style="margin: 0; font-size: 18px; font-weight: 600">Tools of {{currentName}}</h2>
<span style="font-size: 13px; color: #5B5F66">who may call each tool, and how often</span>
</div>
<div style="overflow-x: auto">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; min-width: 820px; font-variant-numeric: tabular-nums">
<thead>
<tr style="text-align: left; color: #5B5F66; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase">
<th scope="col" style="padding: 12px 20px; font-weight: 600">Tool</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">prod-backend</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">agent-desk</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">ci-evals</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Limit</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600; text-align: right">Calls today</th>
</tr>
</thead>
<tbody>
<sc-for list="{{tools}}" as="t" hint-placeholder-count="5">
<tr style="border-top: 1px solid #ECEDE8">
<td style="padding: 14px 20px"><div style="font-family: 'IBM Plex Mono', monospace; font-weight: 500">{{t.name}}</div><div style="font-size: 12px; color: #5B5F66">{{t.desc}}</div></td>
<td style="padding: 14px 20px"><label style="display: inline-flex; align-items: center; gap: 8px; min-height: 32px"><input type="checkbox" checked="{{t.a}}" style="width: 18px; height: 18px; accent-color: #16181D"><span>{{t.aLabel}}</span></label></td>
<td style="padding: 14px 20px"><label style="display: inline-flex; align-items: center; gap: 8px; min-height: 32px"><input type="checkbox" checked="{{t.b}}" style="width: 18px; height: 18px; accent-color: #16181D"><span>{{t.bLabel}}</span></label></td>
<td style="padding: 14px 20px"><label style="display: inline-flex; align-items: center; gap: 8px; min-height: 32px"><input type="checkbox" checked="{{t.c}}" style="width: 18px; height: 18px; accent-color: #16181D"><span>{{t.cLabel}}</span></label></td>
<td style="padding: 14px 20px; font-family: 'IBM Plex Mono', monospace; font-size: 13px">{{t.limit}}</td>
<td style="padding: 14px 20px; text-align: right">{{t.calls}}</td>
</tr>
</sc-for>
</tbody>
</table>
</div>
</section>

<sc-if value="{{isGraph}}" hint-placeholder-val="{{ false }}">
<section aria-labelledby="graph-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-wrap: wrap; gap: 20px; align-items: center; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 6px; flex: 1 1 420px">
<h2 id="graph-h" style="margin: 0; font-size: 18px; font-weight: 600">These tools are declared graphs</h2>
<p style="margin: 0; font-size: 14px; color: #3A3E45; line-height: 1.55">nect4r serves them as MCP tools, read-only: you choose who may call them and set their limits. To compose, customise or write your own graphs — the editor, the templates, an agent that builds its graphs — open the project in rag3weaver.</p>
</div>
<a href="#" style="display: inline-flex; align-items: center; min-height: 44px; padding: 0 18px; border-radius: 10px; background: {{accent}}; color: #16181D; font-weight: 600; text-decoration: none">Edit graphs in rag3weaver</a>
</section>
</sc-if>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 20px">
<section aria-labelledby="jobs-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 12px">
<h2 id="jobs-h" style="margin: 0; font-size: 18px; font-weight: 600">Long calls run as jobs</h2>
<p style="margin: 0; font-size: 14px; color: #3A3E45; line-height: 1.55">A long tool or request answers at once with a job handle. Poll it, cancel it, or get a webhook when it ends.</p>
<pre style="margin: 0; padding: 14px; border-radius: 10px; background: #16181D; color: #E8EAED; font-family: 'IBM Plex Mono', monospace; font-size: 13px; line-height: 1.6; overflow-x: auto">{ "status": "running",
  "job": "job_8f2c…",
  "started_at": "17:20:04.118" }</pre>
<sc-for list="{{jobs}}" as="j" hint-placeholder-count="3">
<div style="display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid #F0F1EC; font-size: 14px"><span><span style="font-family: 'IBM Plex Mono', monospace">{{j.tool}}</span> <span style="color: #5B5F66">· {{j.key}}</span></span><span style="{{j.pill}}">{{j.state}}</span></div>
</sc-for>
</section>
<section aria-labelledby="hooks-h" style="background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 12px">
<h2 id="hooks-h" style="margin: 0; font-size: 18px; font-weight: 600">Webhooks</h2>
<p style="margin: 0; font-size: 14px; color: #3A3E45; line-height: 1.55">Signed with the key (HMAC, timestamped against replay), retried with backoff, every delivery logged.</p>
<label style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600">Endpoint for prod-backend<input type="url" value="https://support.example.com/hooks/nect4r" style="min-height: 44px; padding: 0 12px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-weight: 400"></label>
<sc-for list="{{deliveries}}" as="d" hint-placeholder-count="3">
<div style="display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid #F0F1EC; font-size: 14px"><span><span style="font-family: 'IBM Plex Mono', monospace; color: #5B5F66">{{d.at}}</span> {{d.what}}</span><span style="{{d.pill}}">{{d.state}}</span></div>
</sc-for>
</section>
</div>

<p style="margin: 0; font-size: 13px; color: #5B5F66">Sample data. A refused tool call is answered to the model in plain words and logged; the server never sees it.</p>
</main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#E8A33D","options":["#E8A33D","#D9901A","#F2B653"]},"$preview":{"width":1360,"height":2000}}'>
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { server: 'catalogue' }; }
  renderVals() {
    const navItem = (label, on) => ({ label, style: 'display:flex;align-items:center;min-height:40px;padding:0 12px;border-radius:8px;text-decoration:none;font-size:15px;' + (on ? 'background:#2C2F36;color:#FFFFFF;font-weight:600' : 'color:#C9CCD1') });
    const pill = (graph) => 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;' + (graph ? 'background:#FBEBD0;color:#7A4A04' : 'background:#ECEDE8;color:#4A4E55');
    const list = [
      { id: 'catalogue', name: 'Catalogue search', where: 'served by nect4r · declared graphs', auth: 'nect4r keys', tools: 4, kind: 'declared graphs', graph: true },
      { id: 'github', name: 'GitHub', where: 'https://mcp.example.dev/github', auth: 'OAuth per user', tools: 12, kind: 'remote server', graph: false },
      { id: 'crm', name: 'Internal CRM', where: 'https://crm.internal.example.dev/mcp', auth: 'service token', tools: 6, kind: 'remote server', graph: false }
    ];
    const servers = list.map((s) => {
      const on = this.state.server === s.id;
      return { ...s, pill: pill(s.graph), pick: () => this.setState({ server: s.id }), style: 'display:flex;flex-wrap:wrap;gap:12px;justify-content:space-between;align-items:center;width:100%;padding:16px 20px;border:0;border-bottom:1px solid #ECEDE8;font:inherit;color:#16181D;cursor:pointer;' + (on ? 'background:#FBF1DD' : 'background:#FFFFFF') };
    });
    const cur = list.find((s) => s.id === this.state.server);
    const row = (name, desc, a, b, c, limit, calls) => ({ name, desc, a, b, c, aLabel: a ? 'allowed' : 'denied', bLabel: b ? 'allowed' : 'denied', cLabel: c ? 'allowed' : 'denied', limit, calls });
    const tools = {
      catalogue: [
        row('describe_catalogue', 'fields, filters and their types', true, true, true, '60 / min', '[N]'),
        row('search_vehicles', 'filtered search, bounded results', true, true, false, '30 / min', '[N]'),
        row('read_range', 'rows of a source file, 50 at most', true, false, false, '10 / min', '[N]'),
        row('find_in_file', 'typed filters, skipped values said', true, false, false, '10 / min', '[N]')
      ],
      github: [
        row('search_issues', 'read', true, true, false, '30 / min', '[N]'),
        row('create_pull_request', 'write', false, true, false, '5 / hour', '[N]'),
        row('merge_pull_request', 'write', false, false, false, '—', '0')
      ],
      crm: [
        row('find_customer', 'read', true, true, false, '60 / min', '[N]'),
        row('update_customer', 'write', false, false, false, '—', '0')
      ]
    }[cur.id];
    return {
      accent: this.props.accent ?? '#E8A33D',
      nav: [navItem('Overview', false), navItem('Services', false), navItem('Keys', false), navItem('Customers', false), navItem('Tools (MCP) · soon', true), navItem('Members & roles · soon', false), navItem('Sessions & trace', false), navItem('Usage & billing', false), navItem('Audit log · soon', false)],
      servers,
      currentName: cur.name,
      isGraph: cur.graph,
      tools,
      jobs: [
        { tool: 'ingest_catalogue', key: 'prod-backend', state: 'running · 2 min', pill: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#FBEBD0;color:#7A4A04' },
        { tool: 'reindex_sources', key: 'ci-evals', state: 'done · webhook sent', pill: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#E3F1EA;color:#1D5B3C' },
        { tool: 'batch_summaries', key: 'prod-backend', state: 'cancelled', pill: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#ECEDE8;color:#4A4E55' }
      ],
      deliveries: [
        { at: '17:18:40', what: 'reindex_sources ended', state: '200 · 84 ms', pill: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#E3F1EA;color:#1D5B3C' },
        { at: '16:02:11', what: 'ingest_catalogue ended', state: '503 · retried 3×, then 200', pill: 'display:inline-block;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;background:#FBEBD0;color:#7A4A04' }
      ]
    };
  }
}
</script>
</body>
</html>

````
