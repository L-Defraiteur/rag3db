# Main — page de la maquette

Source de la page `Main.dc.html` (JSX et CSS de l'artefact Design), gardée telle quelle.

````html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>t0w3r</title>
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
<div style="width: 100%; background: #0F1117; color: #ECEEF2; font-family: 'IBM Plex Sans', system-ui, sans-serif">

<header style="max-width: 1200px; margin: 0 auto; padding: 20px 32px; display: flex; flex-wrap: wrap; gap: 16px; align-items: center; justify-content: space-between">
<img src="/_blob/bcf4132649062249f1a72ba97a90b5d1" alt="t0w3r" style="height: 52px; width: auto; display: block">
<nav aria-label="Main" style="display: flex; flex-wrap: wrap; gap: 24px; font-size: 15px; font-weight: 500">
<a href="#how" style="color: #ECEEF2; text-decoration: none">How it works</a>
<a href="#blocks" style="color: #ECEEF2; text-decoration: none">Building blocks</a>
<a href="#safety" style="color: #ECEEF2; text-decoration: none">Safety</a>
<a href="#pricing" style="color: #ECEEF2; text-decoration: none">Pricing</a>
</nav>
</header>

<section style="max-width: 1200px; margin: 0 auto; padding: 48px 32px 72px; display: grid; grid-template-columns: repeat(auto-fit, minmax(360px, 1fr)); gap: 48px; align-items: center">
<div style="display: flex; flex-direction: column; gap: 24px">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 13px; letter-spacing: 0.08em; text-transform: uppercase; color: #A9A1D9">Infrastructure, kept by agents</span>
<h1 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: clamp(44px, 6vw, 72px); line-height: 1.03; letter-spacing: -0.03em; text-wrap: balance">Tell the tower what you need. It builds, and it keeps watch.</h1>
<p style="margin: 0; font-size: 20px; line-height: 1.5; color: #C4C8D2; max-width: 38ch">Push your Dockerfile, or just describe your app. t0w3r’s agents declare the environment, play every change dry first, ask before anything risky, and roll back in one move.</p>
<div style="display: flex; flex-wrap: wrap; gap: 12px">
<a href="Console.dc.html" style="display: inline-flex; align-items: center; min-height: 48px; padding: 0 24px; border-radius: 10px; background: {{accent}}; color: #0F1117; font-weight: 600; text-decoration: none">Open the console</a>
<a href="#how" style="display: inline-flex; align-items: center; min-height: 48px; padding: 0 24px; border-radius: 10px; border: 1.5px solid #ECEEF2; color: #ECEEF2; font-weight: 600; text-decoration: none">See how it works</a>
</div>
<p style="margin: 0; font-size: 14px; color: #8E93A0">Your cloud, your machines, or ours. As simple as a PaaS, as broad as a cloud.</p>
</div>

<div style="background: #181B24; border: 1px solid #2A2E3A; border-radius: 16px; padding: 22px; display: flex; flex-direction: column; gap: 14px">
<div style="display: flex; justify-content: space-between; gap: 12px; font-size: 13px; color: #8E93A0"><span style="font-family: 'IBM Plex Mono', monospace">shop-api · production</span><span>proposed by agent · 2 min ago</span></div>
<div style="font-size: 17px; font-weight: 600">Add a read replica and move the cache to its own instance</div>
<div style="background: #0F1117; border-radius: 10px; padding: 14px; font-family: 'IBM Plex Mono', monospace; font-size: 13px; line-height: 1.7; overflow-x: auto">
<div style="color: #8E93A0"># dry run — nothing changed yet</div>
<div><span style="color: #7FD1A8">+ database.replica</span>   postgres 16 · 2 vCPU · read-only</div>
<div><span style="color: #7FD1A8">+ cache</span>              redis 7 · 1 GB</div>
<div><span style="color: #F2B23A">~ api.env</span>            REDIS_URL → cache</div>
<div style="color: #8E93A0">estimated cost  [AMOUNT] / month  ·  downtime  none</div>
</div>
<div style="display: flex; flex-wrap: wrap; gap: 10px">
<button type="button" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 0; background: {{accent}}; color: #0F1117; font: inherit; font-weight: 600">Approve and apply</button>
<button type="button" style="min-height: 44px; padding: 0 18px; border-radius: 10px; border: 1.5px solid #ECEEF2; background: transparent; color: #ECEEF2; font: inherit; font-weight: 600">Ask the agent</button>
</div>
</div>
</section>

<section id="how" style="background: #151821; border-top: 1px solid #23262F; border-bottom: 1px solid #23262F">
<div style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: flex; flex-direction: column; gap: 36px">
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 40px; letter-spacing: -0.02em; max-width: 24ch; text-wrap: balance">From an idea to a running environment, without writing YAML.</h2>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 20px">
<sc-for list="{{steps}}" as="s" hint-placeholder-count="4">
<article style="display: flex; flex-direction: column; gap: 10px; padding: 22px; border-radius: 14px; background: #1B1E28; border: 1px solid #2A2E3A">
<span style="font-family: 'IBM Plex Mono', monospace; font-size: 13px; color: #F2B23A">{{s.n}}</span>
<h3 style="margin: 0; font-size: 19px; font-weight: 600">{{s.title}}</h3>
<p style="margin: 0; font-size: 15px; line-height: 1.55; color: #C4C8D2">{{s.body}}</p>
</article>
</sc-for>
</div>
</div>
</section>

<section id="blocks" style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: flex; flex-direction: column; gap: 32px">
<div style="display: flex; flex-direction: column; gap: 10px">
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 40px; letter-spacing: -0.02em">Every building block, one declaration.</h2>
<p style="margin: 0; font-size: 17px; color: #C4C8D2; max-width: 60ch">The same file describes a container, a database or a GPU, on whichever provider you choose. Agents read it, change it, and explain every change.</p>
</div>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 14px">
<sc-for list="{{blocks}}" as="b" hint-placeholder-count="8">
<div style="display: flex; flex-direction: column; gap: 6px; padding: 18px; border-radius: 12px; background: #181B24; border: 1px solid #2A2E3A">
<span style="font-weight: 600">{{b.name}}</span>
<span style="font-size: 13px; color: #8E93A0">{{b.hint}}</span>
</div>
</sc-for>
</div>
<p style="margin: 0; font-size: 14px; color: #8E93A0">Providers: your own machines over SSH, or the clouds you already use. [PROVIDER LIST TO CONFIRM]</p>
</section>

<section id="safety" style="background: #151821; border-top: 1px solid #23262F; border-bottom: 1px solid #23262F">
<div style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 24px">
<sc-for list="{{safety}}" as="g" hint-placeholder-count="4">
<article style="display: flex; flex-direction: column; gap: 10px">
<h3 style="margin: 0; font-size: 20px; font-weight: 600; color: #FFFFFF">{{g.title}}</h3>
<p style="margin: 0; font-size: 15px; line-height: 1.55; color: #C4C8D2">{{g.body}}</p>
</article>
</sc-for>
</div>
</section>

<section id="pricing" style="max-width: 1200px; margin: 0 auto; padding: 72px 32px; display: flex; flex-direction: column; gap: 28px">
<h2 style="margin: 0; font-family: 'Bricolage Grotesque', sans-serif; font-weight: 800; font-size: 36px; letter-spacing: -0.02em">Pricing</h2>
<div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 20px">
<sc-for list="{{plans}}" as="p" hint-placeholder-count="3">
<article style="display: flex; flex-direction: column; gap: 12px; padding: 26px; border-radius: 14px; border: 1px solid #2A2E3A; background: #181B24">
<h3 style="margin: 0; font-size: 20px; font-weight: 600">{{p.name}}</h3>
<span style="font-family: 'Bricolage Grotesque', sans-serif; font-size: 30px; font-weight: 800; color: #F2B23A">{{p.price}}</span>
<p style="margin: 0; font-size: 15px; line-height: 1.55; color: #C4C8D2">{{p.body}}</p>
</article>
</sc-for>
</div>
</section>

<footer style="border-top: 1px solid #23262F">
<div style="max-width: 1200px; margin: 0 auto; padding: 24px 32px; display: flex; flex-wrap: wrap; gap: 16px; justify-content: space-between; font-size: 13px; color: #8E93A0">
<span>t0w3r — a Luciform Research product, built on rag3weaver. Costs of its agents measured by nect4r.</span>
<span>Name subject to trademark clearance.</span>
</div>
</footer>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"accent":{"editor":"color","default":"#F2B23A","options":["#F2B23A","#E8A33D","#8B6CEF"]},"$preview":{"width":1360,"height":2700}}'>
class Component extends DCLogic {
  renderVals() {
    return {
      accent: this.props.accent ?? '#F2B23A',
      steps: [
        { n: '01', title: 'Describe or push', body: 'A Dockerfile, a compose file, a repository, or a sentence: “a Node API with Postgres and a nightly backup”.' },
        { n: '02', title: 'The tower declares it', body: 'An agent writes the environment as one readable declaration, and shows you what it will create and what it will cost.' },
        { n: '03', title: 'Played dry, then approved', body: 'Every change runs dry first. Anything risky waits for your card; the rest follows the rules you set.' },
        { n: '04', title: 'Kept, not just deployed', body: 'Updates, certificates, backups and scaling stay on schedule. Each night, a short report of what changed and why.' }
      ],
      blocks: [
        { name: 'Containers', hint: 'from your Dockerfile, with previews per branch' },
        { name: 'Databases', hint: 'Postgres, MySQL, Redis, with backups' },
        { name: 'Object storage', hint: 'buckets and their lifecycle' },
        { name: 'Queues and jobs', hint: 'workers, cron, retries' },
        { name: 'Functions', hint: 'small handlers on demand' },
        { name: 'GPUs', hint: 'inference and training, scaled to zero' },
        { name: 'Networks', hint: 'domains, TLS, private links' },
        { name: 'Secrets', hint: 'kept in your vault, never in the chat' }
      ],
      safety: [
        { title: 'Dry run before every change', body: 'You see the plan, the diff and the estimated cost before anything moves.' },
        { title: 'Cards for anything risky', body: 'Deleting data, opening a port, changing production: an agent asks, a person approves.' },
        { title: 'One-move rollback', body: 'Every applied change keeps its way back. Roll back an environment to any earlier state.' },
        { title: 'A trace of every action', body: 'Who asked, which agent acted, what ran, and when — searchable, kept as long as you decide.' }
      ],
      plans: [
        { name: 'Starter', price: '[YOUR PRICE]', body: 'One project, your own machines or cloud account, agents on your model keys.' },
        { name: 'Team', price: '[YOUR PRICE]', body: 'Environments per branch, approvals by role, nightly reports, audit log.' },
        { name: 'Enterprise', price: '[YOUR PRICE]', body: 'Self-hosted tower, SSO, your rules for what agents may touch.' }
      ]
    };
  }
}
</script>
</body>
</html>

````
