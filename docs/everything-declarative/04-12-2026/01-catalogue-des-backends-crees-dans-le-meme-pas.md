# Le contrat du backend créé devient visible dans le même pas

Source qualifiée **d5f6cf1392be3c7fbec136e499d440b5a4f4830a**,
branche cx-ed-created-catalogue-04dec-r1, base master d5beef3300.
WT luciepc : /home/lucied/git_workspaces/ed/04-12-2026-created-catalogue.
[Ticket existant](../../banc/tickets/2026-12-04-le-catalogue-du-pas-ne-revele-pas-le-backend-qu-il-vient-de-creer.md).
Rouge public Banc b4303eb781/preuves067999047d conservés, sans transfert de verdict.

## Mécanisme et autorité

Etanche relit les backends de la tâche à chaque tool_defs en réutilisant
**defs_with_created_backends**. **read_declaration** et **list_declarations**
passent par **call_on_created_backend**, porte commune aux trois entrées
call/call_in/call_with. Pas de second adaptateur ni d'élargissement de racine :
nom parmi les créations de CETTE tâche, chemin toujours relatif.
Sans backend, l'origine demeure inchangée. Catalogue rafraîchi idempotent.
L1/Usage, UI, routage enfant séparé et jalon site sont hors lot.

## Rouge puis vert

Témoin publié avant fix : 16b78fcb1199dfc6c766ff266d5c6b81af2f9149.
Premier essai : filtre exact sans module parent teammate_tools, **0 joué**,
non probant ; journal et diagnostic conservés en red-v1.
Recette corrigée, même source : **0/1/0 en 0.44s**, vraie création notebook
réussie, enum backend absent à la génération suivante. Scope validation-onvb791v
ROUGE/code101/restes[]/nettoyé. Arrêt, diagnostic avant correction.

Tête fixe : 2 tests façade (dont le nouveau), 1 routage, 4 création,
12 politiques outils : **19/0/0**. Le nouveau témoin crée réellement via
Etanche.call_with, liste/lit backend.json et ses outils par la façade, vérifie
les trois entrées, l'origine sans backend, et refuse un backend EXISTANT créé
par une autre tâche ainsi que les chemins absolu et parent. Il ne prouve pas
le parcours public/échantillon Banc ni la réussite métier d'une concession.
Features **9/9** exactes/arbre propre. Aucun extra imposé par required_suites
pour ces chemins. Pas de lib entière/NAV auteur ni fournisseur payé.

## Confinement et preuves

Portée commune validation-g_mnzu8k : **VERT/code0/restes[]/nettoyé**,
32G, swap0, j8, budget1800. Réemploi du seul target ED connu :
/home/lucied/.cache/rag3weaver-build/target-ed-design-reader-env,
garde commune réelle et maintenance bornée consignées. SDK2589 : quatre
empreintes comparées avant/après, aucune modification de lib en place.
Scan indépendant exe/cwd final : found[], 1026 lectures protégées ; aucune
attestation négative des FD/GPU ni des processus non lisibles.

Trois paquets sur luciepc seulement sous
/home/lucied/.cache/rag3weaver-build/journaux-ed/
created-catalogue-20261204-{red-v1,red-v2,green-v1}.
[Manifeste](catalogue-cree-manifest.json) : tailles/empreintes ; reçus privés
sur PC, aucune copie de preuves vers tablette.

## Reprendre

Produit figé et branche distante vérifiée. Banc conserve
concession_vertex_tests.rs et le parcours public/échantillon ; C7 transmet le
pin, aucune messagerie intersession nécessaire ici. Aucun dépôt, mutation de
file, paiement, service ou essai DeepSeek supplémentaire. Ticket ouvert.
Ce rapport est sur une branche de preuves séparée : son HEAD n'est pas la
source runtime qualifiée et aucun vert ne se transfère à une composition.
