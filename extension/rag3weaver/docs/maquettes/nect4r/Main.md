# Main — page de la maquette

Source de la page `Main.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>nect4r</title>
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
<div style="width: 100%; background: #F4F5F2; color: #16181D; font-family: 'IBM Plex Sans', system-ui, sans-serif">

<header style="max-width: 1200px; margin: 0 auto; padding: 24px 32px; display: flex; flex-wrap: wrap; gap: 16px; align-items: center; justify-content: space-between">
<div style="display: flex; align-items: center; gap: 12px">
<img src="/_blob/8f8adf43aab9200e1f2c5912d5cf48fc" alt="nect4r" style="height: 44px; width: auto; display: block">
<span style="font-size: 13px; color: #5B5F66">by Luciform Research</span>
</div>
<nav aria-label="Main" style="display: flex; flex-wrap: wrap; gap: 24px; font-size: 15px; font-weight: 500">
<a href="#features" style="color: #16181D; text-decoration: none">Features</a>
<a href="#trace" style="color: #16181D; text-decoration: none">Trace</a>
<a href="#pricing" style="color: #16181D; text-decoration: none">Pricing</a>
<a href="#start" style="color: #16181D; text-decoration: none">Docs</a>
</nav>
</header>

<section style="max-width: 1200px; margin: 0 auto; padding: 56px 32px 72px; display: grid; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); gap: 48px; align-items: center">
<div style="display: flex; flex-direction: column; gap: 24px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 13px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">Inference gateway</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: clamp(44px, 6vw, 76px); line-height: 1.02; letter-spacing: -0.03em; text-wrap: balance">A nectar for you to retrieve.</h1>
<p style="margin: 0; font-size: 20px; line-height: 1.5; color: #3A3E45; max-width: 34ch">Every token, accounted for. One endpoint for every model, exact costs per key, per session and per task — and a trace you can search.</p>
<div style="display: flex; flex-wrap: wrap; gap: 12px">
<a href="#start" style="display: inline-flex; align-items: center; min-height: 48px; padding: 0 24px; border-radius: 10px; background: #16181D; color: #FFFFFF; font-weight: 600; text-decoration: none">Get an API key</a>
<a href="#features" style="display: inline-flex; align-items: center; min-height: 48px; padding: 0 24px; border-radius: 10px; border: 1.5px solid #16181D; color: #16181D; font-weight: 600; text-decoration: none">See how it works</a>
</div>
<p style="margin: 0; font-size: 14px; color: #5B5F66">OpenAI- and Anthropic-compatible. No framework required.</p>
</div>

<div style="background: #16181D; color: #E8EAED; border-radius: 16px; padding: 28px; font-family: 'IBM Plex Mono', monospace; font-size: 14px; line-height: 1.7; overflow-x: auto">
<div style="display: flex; gap: 8px; margin-bottom: 16px" aria-hidden="true"><span style="width: 10px; height: 10px; border-radius: 50%; background: #3A3E45"></span><span style="width: 10px; height: 10px; border-radius: 50%; background: #3A3E45"></span><span style="width: 10px; height: 10px; border-radius: 50%; background: #3A3E45"></span></div>
<pre style="margin: 0; white-space: pre"><span style="color: #8A9099">curl</span> https://api.nect4r.dev/v1/chat/completions \
  -H <span style="color: #F2B653">"Authorization: Bearer $NECT4R_KEY"</span> \
  -H <span style="color: #F2B653">"X-Nect4r-Session: onboarding-42"</span> \
  -d <span style="color: #9BD4CF">'{"model": "deepseek-v4.1-flash",
       "messages": [...]}'</span>

<span style="color: #8A9099"># response headers</span>
x-nect4r-cost: <span style="color: #F2B653">0.0042 USD</span>
x-nect4r-session-cost: <span style="color: #F2B653">0.0911 USD</span>
x-nect4r-tool-call: <span style="color: #9BD4CF">#3 in turn · #17 in session</span></pre>
</div>
</section>

<section id="features" style="background: #FFFFFF; border-top: 1px solid #DEE0DA; border-bottom: 1px solid #DEE0DA">
<div style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: flex; flex-direction: column; gap: 40px">
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 700; font-size: 40px; letter-spacing: -0.02em; max-width: 22ch; text-wrap: balance">Plain inference, with a few good things on top — none imposed.</h2>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 24px">
<sc-for list="{{features}}" as="f" hint-placeholder-count="6">
<article style="display: flex; flex-direction: column; gap: 12px; padding: 24px; border-radius: 14px; background: #F4F5F2">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #9A5B07">{{f.tag}}</span>
<h3 style="margin: 0; font-size: 20px; font-weight: 600">{{f.title}}</h3>
<p style="margin: 0; font-size: 15px; line-height: 1.55; color: #3A3E45">{{f.body}}</p>
</article>
</sc-for>
</div>
</div>
</section>

<section id="trace" style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: flex; flex-direction: column; gap: 28px">
<div style="display: flex; flex-wrap: wrap; gap: 16px; align-items: end; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 8px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 13px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">Session onboarding-42 · sample data</span>
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 700; font-size: 36px; letter-spacing: -0.02em">Every tool call, timed at the event.</h2>
</div>
<form role="search" style="display: flex; gap: 8px; flex-wrap: wrap" onsubmit="return false">
<label for="q" style="position: absolute; left: -9999px">Search the trace</label>
<input id="q" type="search" value="when did the model propose dropping a table?" style="min-height: 44px; min-width: 300px; padding: 0 14px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-size: 15px; background: #FFFFFF; color: #16181D">
<button type="submit" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: {{accent}}; color: #16181D; font: inherit; font-weight: 600">Search</button>
</form>
</div>
<div style="overflow-x: auto; border: 1px solid #DEE0DA; border-radius: 14px; background: #FFFFFF">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; font-variant-numeric: tabular-nums; min-width: 760px">
<thead>
<tr style="text-align: left; color: #5B5F66; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase">
<th scope="col" style="padding: 14px 18px; font-weight: 600">Turn · session</th>
<th scope="col" style="padding: 14px 18px; font-weight: 600">Tool</th>
<th scope="col" style="padding: 14px 18px; font-weight: 600">Emitted</th>
<th scope="col" style="padding: 14px 18px; font-weight: 600">Result back</th>
<th scope="col" style="padding: 14px 18px; font-weight: 600">Ran for</th>
<th scope="col" style="padding: 14px 18px; font-weight: 600; text-align: right">Model cost</th>
</tr>
</thead>
<tbody>
<sc-for list="{{rows}}" as="r" hint-placeholder-count="5">
<tr style="border-top: 1px solid #ECEDE8">
<td style="padding: 14px 18px; font-family: 'IBM Plex Mono', monospace">#{{r.turn}} · #{{r.session}}</td>
<td style="padding: 14px 18px; font-family: 'IBM Plex Mono', monospace">{{r.tool}}</td>
<td style="padding: 14px 18px; font-family: 'IBM Plex Mono', monospace">{{r.emitted}}</td>
<td style="padding: 14px 18px; font-family: 'IBM Plex Mono', monospace">{{r.back}}</td>
<td style="padding: 14px 18px">{{r.ran}}</td>
<td style="padding: 14px 18px; text-align: right">{{r.cost}}</td>
</tr>
</sc-for>
</tbody>
</table>
</div>
<p style="margin: 0; font-size: 14px; color: #5B5F66">Times are taken when the model streams the call and when your result arrives — never when the database writes.</p>
</section>

<section id="pricing" style="background: #16181D; color: #E8EAED">
<div style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: flex; flex-direction: column; gap: 32px">
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 700; font-size: 36px; letter-spacing: -0.02em; color: #FFFFFF">Pricing</h2>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 20px">
<sc-for list="{{plans}}" as="p" hint-placeholder-count="3">
<article style="display: flex; flex-direction: column; gap: 12px; padding: 28px; border-radius: 14px; border: 1px solid #3A3E45">
<h3 style="margin: 0; font-size: 20px; font-weight: 600; color: #FFFFFF">{{p.name}}</h3>
<span style="font-family: 'Bricolage Grotesque', sans-serif; font-size: 32px; font-weight: 700; color: #F2B653">{{p.price}}</span>
<p style="margin: 0; font-size: 15px; line-height: 1.55; color: #C9CCD1">{{p.body}}</p>
</article>
</sc-for>
</div>
<div style="display: flex; flex-wrap: wrap; gap: 20px; align-items: center; padding-top: 24px; border-top: 1px solid #3A3E45">
<span style="font-size: 14px; color: #C9CCD1">Also from Luciform Research</span>
<img src="/_blob/870bfd15f38e476d9780a4c0db16be64" alt="t0w3r" style="height: 56px; width: auto; display: block">
<span style="font-size: 14px; color: #C9CCD1; max-width: 46ch">Agents that keep your declared infrastructure: every change played dry first, approved, with rollback.</span>
</div>
</div>
</section>

<section id="start" style="max-width: 1200px; margin: 0 auto; padding: 64px 32px 80px; display: flex; flex-wrap: wrap; gap: 24px; align-items: center; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 8px">
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 700; font-size: 32px; letter-spacing: -0.02em">Point your client at nect4r. Change nothing else.</h2>
<p style="margin: 0; font-size: 16px; color: #3A3E45">Sessions, trace and memory switch on per key, per session or per request.</p>
</div>
<a href="#" style="display: inline-flex; align-items: center; min-height: 48px; padding: 0 24px; border-radius: 10px; background: {{accent}}; color: #16181D; font-weight: 600; text-decoration: none">Get an API key</a>
</section>

<footer style="border-top: 1px solid #DEE0DA">
<div style="max-width: 1200px; margin: 0 auto; padding: 24px 32px; display: flex; flex-wrap: wrap; gap: 16px; justify-content: space-between; font-size: 13px; color: #5B5F66">
<span>nect4r — a Luciform Research product. Built on rag3db and lucivy.</span>
<span>Name subject to trademark clearance.</span>
</div>
</footer>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#E8A33D","options":["#E8A33D","#D9901A","#F2B653"]},"$preview":{"width":1360,"height":2600}}'>
class Component extends DCLogic {
  renderVals() {
    return {
      accent: this.props.accent ?? '#E8A33D',
      features: [
        { tag: 'Cost', title: 'Every token, accounted for', body: 'Reserved at worst case before the call, settled on the provider’s own counts after. Exact spend per key, per group, per session — and per agent task when you sign it.' },
        { tag: 'Limits', title: 'Budgets that stop cleanly', body: 'Token and money caps per key, group or task. A capped run finishes its step and stops with a clear message, never mid-write.' },
        { tag: 'Sessions', title: 'Sessions, only if you want them', body: 'Pass a session key in a header. Unknown for your API key? It is created on the spot. No header, nothing changes.' },
        { tag: 'Trace', title: 'A trace you can search', body: 'Requests and answers indexed in full text and by meaning, per client, key and session, under a retention you set. Off by default.' },
        { tag: 'Memory', title: 'Memory, as tools', body: 'Offer long-term memory to the model as tools — recall and write — or inject a recall into context. Your choice, per request.' },
        { tag: 'Models', title: 'Every model, one endpoint', body: 'OpenAI- and Anthropic-compatible. Route by role, fall back across providers, cache what repeats. Guardrails you declare.' }
      ],
      rows: [
        { turn: 1, session: 14, tool: 'search_code', emitted: '17:02:11.204', back: '17:02:11.618', ran: '414 ms', cost: '0.0011 USD' },
        { turn: 2, session: 15, tool: 'read_file', emitted: '17:02:13.090', back: '17:02:13.142', ran: '52 ms', cost: '0.0009 USD' },
        { turn: 3, session: 16, tool: 'read_file', emitted: '17:02:13.091', back: '17:02:13.160', ran: '69 ms', cost: '—' },
        { turn: 1, session: 17, tool: 'run_command', emitted: '17:02:19.475', back: '17:02:23.902', ran: '4.43 s', cost: '0.0014 USD' },
        { turn: 1, session: 18, tool: 'edit_file', emitted: '17:02:27.330', back: '17:02:27.371', ran: '41 ms', cost: '0.0008 USD' }
      ],
      plans: [
        { name: 'Bring your keys', price: '[YOUR PRICE]', body: 'nect4r in front of your own provider accounts. Costs, limits, sessions and trace; you pay providers directly.' },
        { name: 'Managed inference', price: '[YOUR PRICE]', body: 'Our keys and our GPUs, billed at cost plus a margin, under contractual caps. No provider account to manage.' },
        { name: 'Self-hosted', price: '[YOUR PRICE]', body: 'Run nect4r on your machines under a commercial licence, with the same cost ledger and trace.' }
      ]
    };
  }
}
</script>
</body>
</html>

````
