# S5 et S6 : l'agent qui répond sur le site, et la mise en service

- **État** : ouvert, en attente (S5 attend le ticket des trois bornes ; S6 attend les décisions et les comptes de Lucie)
- **Famille** : produit
- **Gravité** : planification
- **Atteignable en service** : non
- **Touche rag3weaver** : oui pour S5 (`POST /public/ask` sous les trois bornes) ; non pour S6 (machine, tunnel, DNS)
- **Pour** : t0w3r-2, puis t0w3r pour S6
- **Signalé par** : c7 pour Lucie, plan `luciformresearch-site/02-12-2026/01-le-plan.md` (lots S5 et S6)

## La demande

- **S5** : un agent (Gemini) qui répond sur les produits à partir de `site-docs`, connecté seulement, sous le débit par
  adresse, le seuil par personne et par jour et le seuil global par jour (`rag3weaver-archi/tickets/2026-12-02-entree-publique-les-trois-bornes.md`).
- **S6** : l'hébergement de l'hôte (OVHcloud VPS-1 recommandé, à trancher par Lucie), le tunnel Cloudflare pour
  `api.luciformresearch.com`, Tailscale vers les embeddings de luciepc, les sauvegardes, le front (Cloudflare Pages ou
  Vercel Pro), les pages légales remplies.

## Pour le fermer

S5 sur master avec ses témoins ; S6 fait avec l'accord explicite de Lucie, le site en ligne.
