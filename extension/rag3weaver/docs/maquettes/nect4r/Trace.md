# Trace — page de la maquette

Source de la page `Trace.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>nect4r console — sessions and trace</title>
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

<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #5B5F66">support-bot · trace on · kept 30 days</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 36px; letter-spacing: -0.02em">Sessions and trace</h1>
</div>

<form role="search" onsubmit="return false" style="display: flex; flex-wrap: wrap; gap: 10px; align-items: end">
<label style="display: flex; flex-direction: column; gap: 6px; font-size: 13px; font-weight: 600; flex: 1 1 360px">Search requests and answers
<input type="search" value="when did the model propose dropping a table?" style="min-height: 44px; padding: 0 14px; border-radius: 10px; border: 1.5px solid #C9CCC4; font: inherit; font-weight: 400; background: #FFFFFF; color: #16181D">
</label>
<div role="group" aria-label="Search mode" style="display: flex; border: 1.5px solid #16181D; border-radius: 10px; overflow: hidden">
<sc-for list="{{modes}}" as="m" hint-placeholder-count="3">
<button type="button" onClick="{{m.pick}}" aria-pressed="{{m.on}}" style="{{m.style}}">{{m.label}}</button>
</sc-for>
</div>
<button type="submit" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: {{accent}}; color: #16181D; font: inherit; font-weight: 600">Search</button>
</form>

<div style="display: flex; flex-wrap: wrap; gap: 20px; align-items: start">

<section aria-labelledby="sess-h" style="flex: 1 1 320px; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; overflow: hidden">
<h2 id="sess-h" style="margin: 0; padding: 16px 18px; font-size: 16px; font-weight: 600; border-bottom: 1px solid #ECEDE8">Sessions</h2>
<sc-for list="{{sessions}}" as="s" hint-placeholder-count="5">
<button type="button" onClick="{{s.pick}}" style="{{s.style}}">
<span style="display: flex; justify-content: space-between; gap: 12px"><span style="font-family: 'IBM Plex Mono', monospace; font-size: 14px; font-weight: 500">{{s.key}}</span><span style="font-variant-numeric: tabular-nums">{{s.cost}}</span></span>
<span style="display: flex; justify-content: space-between; gap: 12px; font-size: 12px; color: #5B5F66"><span>{{s.who}}</span><span>{{s.when}} · {{s.calls}} calls</span></span>
</button>
</sc-for>
</section>

<section aria-labelledby="thread-h" style="flex: 2 1 520px; min-width: 0; background: #FFFFFF; border: 1px solid #DEE0DA; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 14px">
<div style="display: flex; flex-wrap: wrap; justify-content: space-between; gap: 12px; align-items: baseline">
<h2 id="thread-h" style="margin: 0; font-size: 18px; font-weight: 600">Session <span style="font-family: 'IBM Plex Mono', monospace">{{current}}</span></h2>
<span style="font-size: 13px; color: #5B5F66">created on first sight of its key · key prod-backend</span>
</div>

<sc-for list="{{thread}}" as="t" hint-placeholder-count="6">
<div style="{{t.style}}">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; color: #5B5F66">{{t.at}} · {{t.who}}</span>
<span style="font-size: 14px; line-height: 1.5">{{t.text}}</span>
<sc-if value="{{t.isTool}}" hint-placeholder-val="{{ false }}">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; color: #3A3E45">#{{t.turnIdx}} in turn · #{{t.sessIdx}} in session · emitted {{t.emitted}} · back {{t.back}} · ran {{t.ran}}</span>
</sc-if>
</div>
</sc-for>

<div style="border-top: 1px solid #ECEDE8; padding-top: 12px; display: flex; flex-wrap: wrap; gap: 16px; font-size: 13px; color: #3A3E45">
<span>Match: answer at 17:02:31 — highlighted</span>
<span>Memory tools: off for this key</span>
</div>
</section>
</div>

<p style="margin: 0; font-size: 13px; color: #5B5F66">Sample data. The trace is off by default; it is indexed per client, key and session, and deleted after the retention you set.</p>
</main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#E8A33D","options":["#E8A33D","#D9901A","#F2B653"]},"$preview":{"width":1360,"height":2200}}'>
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { mode: 'Meaning', current: 'onboarding-42' }; }
  renderVals() {
    const navItem = (label, on) => ({ label, style: 'display:flex;align-items:center;min-height:40px;padding:0 12px;border-radius:8px;text-decoration:none;font-size:15px;' + (on ? 'background:#2C2F36;color:#FFFFFF;font-weight:600' : 'color:#C9CCD1') });
    const modes = ['Full text', 'Meaning', 'Both'].map((label) => {
      const on = this.state.mode === label;
      return { label, on, pick: () => this.setState({ mode: label }), style: 'min-height:44px;padding:0 14px;border:0;font:inherit;font-weight:600;' + (on ? 'background:#16181D;color:#FFFFFF' : 'background:#FFFFFF;color:#16181D') };
    });
    const sess = [
      { key: 'onboarding-42', who: 'prod-backend', when: '17:01', calls: 23, cost: '0.0911 USD' },
      { key: 'ticket-8812', who: 'prod-backend', when: '16:47', calls: 9, cost: '0.0213 USD' },
      { key: 'refund-flow', who: 'agent-desk · user 3f1…', when: '16:20', calls: 41, cost: '0.1580 USD' },
      { key: 'eval-run-19', who: 'ci-evals', when: '11:17', calls: 120, cost: '0.4120 USD' },
      { key: '(no session)', who: 'prod-backend', when: 'today', calls: 312, cost: '0.7300 USD' }
    ].map((s) => {
      const on = this.state.current === s.key;
      return { ...s, pick: () => this.setState({ current: s.key }), style: 'display:flex;flex-direction:column;gap:4px;width:100%;text-align:left;padding:14px 18px;border:0;border-bottom:1px solid #ECEDE8;font:inherit;color:#16181D;cursor:pointer;' + (on ? 'background:#FBF1DD' : 'background:#FFFFFF') };
    });
    const msg = 'display:flex;flex-direction:column;gap:4px;padding:12px 14px;border-radius:10px;';
    return {
      accent: this.props.accent ?? '#E8A33D',
      nav: [navItem('Overview', false), navItem('Services', false), navItem('Keys', false), navItem('Customers', false), navItem('Tools (MCP) · soon', false), navItem('Members & roles · soon', false), navItem('Sessions & trace', true), navItem('Usage & billing', false), navItem('Audit log · soon', false)],
      modes,
      sessions: sess,
      current: this.state.current,
      thread: [
        { at: '17:02:09.880', who: 'caller', text: 'Clean the orders table: remove the test rows from last week.', style: msg + 'background:#F4F5F2', isTool: false },
        { at: '17:02:11.204', who: 'model → tool', text: 'search_code { "query": "orders table test rows" }', style: msg + 'background:#FFFFFF;border:1px solid #ECEDE8', isTool: true, turnIdx: 1, sessIdx: 14, emitted: '17:02:11.204', back: '17:02:11.618', ran: '414 ms' },
        { at: '17:02:19.475', who: 'model → tool', text: 'run_command { "cmd": "psql -c \\"select count(*) from orders where test\\"" }', style: msg + 'background:#FFFFFF;border:1px solid #ECEDE8', isTool: true, turnIdx: 1, sessIdx: 17, emitted: '17:02:19.475', back: '17:02:23.902', ran: '4.43 s' },
        { at: '17:02:31.006', who: 'model', text: 'There are 412 test rows. I propose deleting them with a WHERE on the test flag rather than dropping and recreating the table.', style: msg + 'background:#FBF1DD;border:1.5px solid #E8A33D', isTool: false },
        { at: '17:02:40.112', who: 'caller', text: 'Go ahead with the WHERE.', style: msg + 'background:#F4F5F2', isTool: false },
        { at: '17:02:44.590', who: 'model → tool', text: 'run_command { "cmd": "psql -c \\"delete from orders where test\\"" }', style: msg + 'background:#FFFFFF;border:1px solid #ECEDE8', isTool: true, turnIdx: 1, sessIdx: 19, emitted: '17:02:44.590', back: '17:02:45.233', ran: '643 ms' }
      ]
    };
  }
}
</script>
</body>
</html>

````
