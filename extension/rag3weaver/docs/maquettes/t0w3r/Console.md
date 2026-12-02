# Console — page de la maquette

Source de la page `Console.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>t0w3r console — environment</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<style>
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:500;font-display:swap;src:url(/_blob/0fa3eb4a127b0612d21c14efff781d55) format('woff2')}
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:600;font-display:swap;src:url(/_blob/4dc6968d4dc2c0a9176a04a3f7afe902) format('woff2')}
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:700;font-display:swap;src:url(/_blob/c5b7c0d1a566f2944d721149a46d226a) format('woff2')}
@font-face{font-family:'Bricolage Grotesque';font-style:normal;font-weight:800;font-display:swap;src:url(/_blob/a92d3fe4b712f87237a6668936439258) format('woff2')}
@font-face{font-family:'IBM Plex Mono';font-style:normal;font-weight:400;font-display:swap;src:url(/_blob/98f2b0a35e93a0d5e4f8581e4260469c) format('woff2')}
@font-face{font-family:'IBM Plex Mono';font-style:normal;font-weight:500;font-display:swap;src:url(/_blob/443783b65b817099050ce6fa54208664) format('woff2')}
@font-face{font-family:'IBM Plex Sans';font-style:normal;font-weight:400;font-display:swap;src:url(/_blob/cc8e4191ab2f09a006eb432e80b4d4e4) format('woff2')}
@font-face{font-family:'IBM Plex Sans';font-style:normal;font-weight:500;font-display:swap;src:url(/_blob/7b776eb7dbba403c9494ea037f8c88a3) format('woff2')}
@font-face{font-family:'IBM Plex Sans';font-style:normal;font-weight:600;font-display:swap;src:url(/_blob/f8721625ebc97e03bc082d39f74df25d) format('woff2')}
body{margin:0;background:#0F1117;color:#ECEEF2;font-family:"IBM Plex Sans",system-ui,sans-serif}
a{color:#F2B23A}a:hover{color:#FFD27A}
</style>
</helmet>
<div style="width: 100%; min-height: 100vh; background: #0F1117; color: #ECEEF2; font-family: 'IBM Plex Sans', system-ui, sans-serif; display: flex; flex-wrap: wrap">

<nav aria-label="Console" style="flex: 1 1 220px; max-width: 260px; background: #151821; border-right: 1px solid #23262F; padding: 20px 14px; display: flex; flex-direction: column; gap: 4px; box-sizing: border-box">
<img src="/_blob/bcf4132649062249f1a72ba97a90b5d1" alt="t0w3r" style="height: 40px; width: auto; display: block; margin: 0 6px 18px">
<span style="font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #8E93A0; padding: 0 10px 6px">Projects</span>
<sc-for list="{{projects}}" as="p" hint-placeholder-count="3">
<a href="#" style="{{p.style}}">{{p.name}}</a>
</sc-for>
<span style="font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #8E93A0; padding: 16px 10px 6px">Tower</span>
<sc-for list="{{tower}}" as="t" hint-placeholder-count="4">
<a href="#" style="display: flex; align-items: center; min-height: 40px; padding: 0 10px; border-radius: 8px; color: #C4C8D2; text-decoration: none; font-size: 15px">{{t}}</a>
</sc-for>
</nav>

<main style="flex: 999 1 640px; min-width: 0; padding: 28px 32px; box-sizing: border-box; display: flex; flex-direction: column; gap: 24px">

<div style="display: flex; flex-wrap: wrap; gap: 16px; align-items: end; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 6px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #8E93A0">shop-api · sample</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 34px; letter-spacing: -0.02em">Environments</h1>
</div>
<div role="tablist" aria-label="Environment" style="display: flex; flex-wrap: wrap; gap: 6px">
<sc-for list="{{envs}}" as="e" hint-placeholder-count="3">
<button type="button" role="tab" aria-selected="{{e.on}}" onClick="{{e.pick}}" style="{{e.style}}">{{e.label}}</button>
</sc-for>
</div>
</div>

<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 14px">
<sc-for list="{{services}}" as="s" hint-placeholder-count="4">
<div style="display: flex; flex-direction: column; gap: 8px; padding: 16px; border-radius: 12px; background: #181B24; border: 1px solid #2A2E3A">
<div style="display: flex; justify-content: space-between; gap: 8px; align-items: center"><span style="font-weight: 600">{{s.name}}</span><span style="{{s.pill}}">{{s.state}}</span></div>
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 12px; color: #8E93A0">{{s.kind}}</span>
<span style="font-size: 13px; color: #C4C8D2">{{s.detail}}</span>
</div>
</sc-for>
</div>

<section aria-labelledby="ask-h" style="background: #181B24; border: 1px solid #2A2E3A; border-radius: 14px; padding: 18px; display: flex; flex-direction: column; gap: 12px">
<h2 id="ask-h" style="margin: 0; font-size: 16px; font-weight: 600">Ask the tower</h2>
<div style="display: flex; flex-wrap: wrap; gap: 10px">
<label for="ask" style="position: absolute; left: -9999px">What do you need?</label>
<input id="ask" type="text" value="the API is slow at noon: add a read replica and give the cache its own instance" style="flex: 1 1 420px; min-height: 44px; padding: 0 14px; border-radius: 10px; border: 1.5px solid #3A3F4D; background: #0F1117; color: #ECEEF2; font: inherit">
<button type="button" onClick="{{propose}}" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: {{accent}}; color: #0F1117; font: inherit; font-weight: 600">Propose a change</button>
</div>
</section>

<sc-if value="{{showPlan}}" hint-placeholder-val="{{ true }}">
<section aria-labelledby="plan-h" style="background: #181B24; border: 1.5px solid {{accent}}; border-radius: 14px; padding: 20px; display: flex; flex-direction: column; gap: 14px">
<div style="display: flex; flex-wrap: wrap; justify-content: space-between; gap: 10px; align-items: baseline">
<h2 id="plan-h" style="margin: 0; font-size: 18px; font-weight: 600">Plan for {{envName}} · played dry</h2>
<span style="font-size: 13px; color: #8E93A0">by agent “ops” · nothing changed yet</span>
</div>
<div style="background: #0F1117; border-radius: 10px; padding: 14px; font-family: 'IBM Plex Mono', monospace; font-size: 13px; line-height: 1.8; overflow-x: auto">
<div><span style="color: #7FD1A8">+ database.replica</span>   postgres 16 · read-only · follows primary</div>
<div><span style="color: #7FD1A8">+ cache</span>              redis 7 · 1 GB · private network</div>
<div><span style="color: #F2B23A">~ api.env</span>            DATABASE_READ_URL, REDIS_URL</div>
<div><span style="color: #F2B23A">~ api</span>                rolling restart, 2 → 2 instances</div>
</div>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 12px; font-size: 14px">
<div style="display: flex; flex-direction: column; gap: 4px"><span style="color: #8E93A0; font-size: 12px">Estimated cost</span><span>[AMOUNT] / month more</span></div>
<div style="display: flex; flex-direction: column; gap: 4px"><span style="color: #8E93A0; font-size: 12px">Downtime</span><span>none expected</span></div>
<div style="display: flex; flex-direction: column; gap: 4px"><span style="color: #8E93A0; font-size: 12px">Needs approval</span><span>{{needs}}</span></div>
<div style="display: flex; flex-direction: column; gap: 4px"><span style="color: #8E93A0; font-size: 12px">Way back</span><span>one-move rollback kept 30 days</span></div>
</div>
<div style="display: flex; flex-wrap: wrap; gap: 10px">
<button type="button" onClick="{{apply}}" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: {{accent}}; color: #0F1117; font: inherit; font-weight: 600">Approve and apply</button>
<button type="button" onClick="{{dismiss}}" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 1.5px solid #ECEEF2; background: transparent; color: #ECEEF2; font: inherit; font-weight: 600">Not now</button>
</div>
</section>
</sc-if>

<section aria-labelledby="hist-h" style="background: #181B24; border: 1px solid #2A2E3A; border-radius: 14px; overflow: hidden">
<h2 id="hist-h" style="margin: 0; padding: 16px 20px; font-size: 16px; font-weight: 600; border-bottom: 1px solid #23262F">Deploys and changes</h2>
<div style="overflow-x: auto">
<table style="width: 100%; border-collapse: collapse; font-size: 14px; min-width: 760px">
<thead>
<tr style="text-align: left; color: #8E93A0; font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase">
<th scope="col" style="padding: 12px 20px; font-weight: 600">When</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">Change</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">By</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600">State</th>
<th scope="col" style="padding: 12px 20px; font-weight: 600"><span style="position: absolute; left: -9999px">Action</span></th>
</tr>
</thead>
<tbody>
<sc-for list="{{history}}" as="h" hint-placeholder-count="5">
<tr style="border-top: 1px solid #23262F">
<td style="padding: 14px 20px; font-family: 'IBM Plex Mono', monospace; font-size: 13px; color: #C4C8D2">{{h.when}}</td>
<td style="padding: 14px 20px">{{h.what}}</td>
<td style="padding: 14px 20px; color: #C4C8D2">{{h.by}}</td>
<td style="padding: 14px 20px"><span style="{{h.pill}}">{{h.state}}</span></td>
<td style="padding: 14px 20px; text-align: right"><button type="button" style="min-height: 36px; padding: 0 12px; border-radius: 8px; border: 1px solid #3A3F4D; background: transparent; color: #ECEEF2; font: inherit; font-size: 13px">Roll back here</button></td>
</tr>
</sc-for>
</tbody>
</table>
</div>
</section>

<p style="margin: 0; font-size: 13px; color: #8E93A0">Sample data. Agents run on your model keys; nect4r measures what each change cost to plan.</p>
</main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#F2B23A","options":["#F2B23A","#E8A33D","#8B6CEF"]},"$preview":{"width":1360,"height":2300}}'>
class Component extends DCLogic {
  constructor(props) { super(props); this.state = { env: 'production', showPlan: true, applied: false }; }
  renderVals() {
    const pill = (k) => 'display:inline-block;padding:3px 10px;border-radius:999px;font-size:12px;font-weight:600;' + ({ ok: 'background:#173A2A;color:#9FE3BF', wait: 'background:#3D2E10;color:#FFD27A', back: 'background:#2C2440;color:#C9B8FF', off: 'background:#262A34;color:#B5BAC6' })[k];
    const envs = [['production', 'Production'], ['staging', 'Staging'], ['preview', 'Preview · feat/fuel-filter']].map(([id, label]) => {
      const on = this.state.env === id;
      return { label, on, pick: () => this.setState({ env: id }), style: 'min-height:40px;padding:0 14px;border-radius:999px;font:inherit;font-size:14px;font-weight:600;cursor:pointer;' + (on ? 'background:#ECEEF2;color:#0F1117;border:0' : 'background:transparent;color:#ECEEF2;border:1px solid #3A3F4D') };
    });
    const prod = this.state.env === 'production';
    return {
      accent: this.props.accent ?? '#F2B23A',
      projects: [
        { name: 'shop-api', style: 'display:flex;align-items:center;min-height:40px;padding:0 10px;border-radius:8px;text-decoration:none;font-size:15px;background:#232734;color:#FFFFFF;font-weight:600' },
        { name: 'search-assist', style: 'display:flex;align-items:center;min-height:40px;padding:0 10px;border-radius:8px;text-decoration:none;font-size:15px;color:#C4C8D2' },
        { name: 'internal-tools', style: 'display:flex;align-items:center;min-height:40px;padding:0 10px;border-radius:8px;text-decoration:none;font-size:15px;color:#C4C8D2' }
      ],
      tower: ['Rules for agents', 'Providers and machines', 'Nightly reports', 'Audit log'],
      envs,
      envName: prod ? 'production' : this.state.env,
      services: [
        { name: 'api', kind: 'container · Dockerfile', detail: '2 instances · rolling deploys', state: 'running', pill: pill('ok') },
        { name: 'database', kind: 'postgres 16', detail: 'daily backup · 7 kept', state: 'running', pill: pill('ok') },
        { name: 'worker', kind: 'container · queue jobs', detail: 'scales 0 → 4 on queue depth', state: 'idle', pill: pill('off') },
        { name: 'inference', kind: 'GPU · scaled to zero', detail: 'wakes on request', state: 'sleeping', pill: pill('off') }
      ],
      showPlan: this.state.showPlan && !this.state.applied,
      needs: prod ? 'yes — production, a new database' : 'no — rules allow it here',
      propose: () => this.setState({ showPlan: true, applied: false }),
      apply: () => this.setState({ applied: true }),
      dismiss: () => this.setState({ showPlan: false }),
      history: [
        ...(this.state.applied ? [{ when: 'just now', what: 'Add a read replica, move the cache to its own instance', by: 'agent ops · approved by you', state: 'applying', pill: pill('wait') }] : []),
        { when: 'today 03:10', what: 'Renew TLS certificate for api.shop.example', by: 'agent ops · within rules', state: 'done', pill: pill('ok') },
        { when: 'yesterday 18:42', what: 'Deploy api 2.14.0 from main', by: 'push by a developer', state: 'done', pill: pill('ok') },
        { when: 'yesterday 18:31', what: 'Deploy api 2.13.9 — health check failed', by: 'push by a developer', state: 'rolled back', pill: pill('back') },
        { when: 'Mon 09:00', what: 'Weekly security updates on the database host', by: 'agent ops · rendezvous', state: 'done', pill: pill('ok') }
      ]
    };
  }
}
</script>
</body>
</html>

````
