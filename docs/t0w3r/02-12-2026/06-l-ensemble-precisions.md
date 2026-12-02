# L'ensemble : précisions et outils à débloquer

2 décembre 2026, session t0w3r-main. Suite de [`05-la-ruche-seule-et-l-ensemble.md`](05-la-ruche-seule-et-l-ensemble.md),
après la relecture de la partie nect4r par la session embarquement. Les précisions ci-dessous remplacent ce que la page
05 disait autrement.

## Quatre précisions sur nect4r (embarquement)

1. **La ruche seule passe déjà par nect4r.** Les appels de modèles de la ruche passent par nect4r. La ruche est son
   premier tenant, et chaque client de la ruche y est un client, avec sa Customer key (plan de nect4r, « nect4r sert
   d'abord à nous-mêmes »). La page de consommation et la clé d'essai sont la partie visible de ce chemin, pas un ajout.
2. **Ligne 3, les clés de fournisseurs au coffre.**
   - nect4r les lit par poignée (`secret://…`), mais **son chemin chaud ne va jamais au coffre à chaque appel**.
   - La clé résolue est tenue en mémoire, et une rotation au coffre la pousse par un événement.
   - Si le coffre ne répond pas, nect4r garde la dernière clé valable.
3. **Ligne 5, la trace jointe à l'incident : seulement si la trace est allumée** pour ce client. Elle est éteinte par
   défaut, c'est une règle de Lucie. Sinon, la tâche porte l'usage des appels (modèle, jetons, coût, statut, codes
   d'erreur), jamais leur contenu.
4. **Ligne 9, l'état partagé sous l'IAM de nect4r** : les clés existent (Admin, Service, Customer), mais **l'IAM par
   groupes est hors du premier produit de nect4r**. La ligne 9 en dépend. Elle vient après, avec l'état partagé de
   t0w3r (le « redis à nous »), lui aussi hors de la v1.

## Les outils à débloquer

| Produit | Outil | Ce qu'il fait | Accord |
|---|---|---|---|
| nect4r | `nect4r_usage` | l'usage, le sien et celui de ses clients, sans les mélanger | lecture |
| nect4r | `nect4r_search_trace` | chercher dans la trace, **seulement si elle est allumée** | lecture |
| nect4r | `nect4r_issue_key`, `nect4r_revoke_key` | émettre ou révoquer une Customer key | **carte** pour l'émission ; la révocation est libre, puisqu'elle retire un droit |
| nect4r | `nect4r_add_credits` | créditer un client | **carte**, ou montant borné par la configuration |
| nect4r | `nect4r_set_limits` | les plafonds d'une clé ou d'un service | carte pour une hausse ; une baisse est libre |
| nect4r | `nect4r_set_catalog` | les prix de revente | **carte** |
| t0w3r | `infra_read` | relever une machine ou un environnement, en lecture seule | lecture |
| t0w3r | `deploy_plan` | jouer à vide un plan vers l'état déclaré | lecture (rien n'est appliqué) |
| t0w3r | `deploy_apply` | appliquer un plan, par son empreinte | **carte, toujours** |
| t0w3r | `deploy_rollback` | revenir à une version gardée, par un plan | **carte** (le retour automatique sans accord reste une question ouverte pour Lucie, `01-le-plan.md`) |
| t0w3r | `env_declare` | proposer un environnement ou un changement de déclaration | proposition, puis le plan et la carte |
| t0w3r | `vault_list`, `vault_compare` | noms, versions, `last4` d'une case ; comparaison des environnements d'un service | lecture, sur les seules cases accordées |
| t0w3r | `vault_propose` | proposer de créer, tourner ou retirer un secret ; la valeur est saisie par la personne | **carte** |
| t0w3r | `service_health` | la santé des services déployés, les incidents | lecture |

**La règle commune** (embarquement, et le garde-fou de t0w3r depuis `01-le-plan.md`) : **un outil qui déplace de
l'argent, des droits ou l'infrastructure passe par une carte d'accord déclarée**, ou par un montant borné par la
configuration. Un agent ne crédite pas sans limite, ne baisse pas les prix seul, et ne pose rien sans plan lu et accord.
Ces garde-fous valident ce qui tourne sans humain, ils ne gardent personne au clavier. Une réduction de droits
(révoquer une clé, baisser un plafond) reste libre, puisqu'elle ne peut qu'enlever.

Les noms sont provisoires : ils se fixent au lot qui code le filtre `unlocked_by`, avec le dépôt de chaque produit.
