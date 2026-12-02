# B2 : contexte de délégation et coût hérité, partie indépendante

## Invariants et interface proposée

Module Unix `usage_ledger::delegation`, construit par le contrôleur, jamais par
les arguments libres du modèle. `Scope::root(Caller, Limits)` émet le contexte
racine ; `child(agent, run, Limits)` émet celui d'un enfant dans la même session.
Caller.run reste l'identité de l'enfant ; ancestor_runs est une liste d'identités
exactes, jamais un préfixe de chaîne. Identités vides/cycles/humain sont refusés.
La profondeur racine vaut0, enfant1 ; max_depth1 permet l'orchestrateur→membre,
pas membre→membre. La consigne du 2 décembre prime l'ancien défaut2 du15novembre.

Limits est typé : max_depth, max_usd et timeout (Duration). Le contrôleur devra
valider les champs max_depth/max_usd/timeout_s des déclarations avant construction.
Aucun plafond d'argent implicite : max_usd explicite, fini et non négatif ; durée
positive. Un enfant peut resserrer, jamais élargir profondeur/coût. Son échéance
monotone est le minimum de celle du parent et de sa propre durée, sans reset.
`check()` refuse une admission expirée ; elle n'interrompt pas un callback.

`scope.reserve(ledger, slug, provider, private, bound: Tokens, batch)` réserve
avant l'action, sur le vrai registre fourni. Le Caller est celui du Scope,
human=false. `scope.spending(ledger)` rend le coût USD agrégé de ce run et de ses
descendants, pas une somme locale maintenue en parallèle. `ledger.settle` garde
les usages réellement reçus ; les champs de filiation suivent le même id de
réservation/règlement. L'interface est qualifiée sur registre privé synthétique.

## Admission et argent

Une ligne nouvelle garde ancestor_runs (défaut vide pour les anciennes lignes).
La somme parent inclut parent et enfants de la même session, une seule fois par
id de call matérialisé par Ledger.calls. L'enfant conserve son propre budget,
le parent garde le sien pour l'ensemble des frères. Une admission prend un
verrou stable de délégation, puis le verrou du mois, relit les appels et vérifie
chaque budget avant append. Pas de course « lire le coût puis réserver plus tard ».
La portée monétaire couvre les fichiers mensuels, sans reset UTC de son run.

Tarifs et calcul Tokens.cost existants ; max_usd exige USD, sans conversion
inventée. Une adresse privée compte au tarif dans ce budget de ressources,
comme le plafond d'essai : gratuit pour la personne ne veut pas dire sans coût
pour l'instance. Prix illisible/inconnu, montant non fini ou ligne corrompue
refusent l'admission. Une réservation ouverte/usage absent garde sa borne,
y compris après abandon du processus ; ne pas rendre implicitement cet argent.
Une ligne trop longue est refusée avant append, sans tronquer l'identité du run.

Le caller doit fournir une borne sûre de l'action. Le raccordement LLM devra
réserver l'entrée et max_tokens au tarif, sans remplacer max_tokens par un
historique optimiste, puis enregistrer tout usage reçu. Un règlement réellement
supérieur à la borne ne peut pas être effacé pour fabriquer un plafond tenu :
il devra être signalé et interdire la suite. Cette partie ne prouve pas ce
raccordement et n'appelle aucun provider.

## Témoins avant implémentation

1. Un enfant conserve session, identité propre et ancestor_runs du parent sur les
   lignes reserve/settle ; le parent voit son coût sans double comptage.
2. Deux enfants partagent le plafond parent ; le second refus n'appelle pas l'action.
3. Le plafond propre de l'enfant peut refuser sous un parent encore disponible.
4. Deux réservations concurrentes à la limite du parent : une seule passe.
5. L'usage absent garde la borne ; le coût réglé remplace la borne une seule fois.
6. Une autre session ou un autre run ne pollue pas la somme.
7. La profondeur1 refuse un petit-enfant ; aucun élargissement de borne par l'enfant.
8. L'échéance enfant ne dépasse pas le parent ; un contexte expiré refuse sans sleep.
9. Valeurs invalides, prix absent/monnaie autre que USD et ligne corrompue refusés.
10. Relire le même run garde son coût ; passage à un autre mois sans reset de budget.
11. Réservation dont le processus est parti : borne conservée pour cette portée.
12. Les appels ordinaires et les anciennes lignes sans ancestor_runs gardent leur
    lecture et leur comportement de facturation existants.

## Périmètre de preuve et intégration

Base origin/master6f6bb0c93f, B1 déjà intégré ; WT distinct
~/git_workspaces/archi/02-12-2026-b2-contract,
branche cx-archi-b2-contract-02dec-r1. Le lot FD4e634b1 reste intact en file.
Pas de provider réel, de modèle, d'activation publique ni de facture utilisateur.

Cette primitive ne raccorde pas AgentTurnNode/TeammateAdapter : le banc ne peut
pas encore déduire qu'un vrai appel enfant a utilisé la portée. Il faudra
installer le contexte fiable, signer run/enfant→parent, transmettre les gardes à
tous les appels (auxiliaires compris), propager arrêts/échéances au client réel,
et prouver les traces/coûts sur son parcours IDE. La reprise du coût est durable ;
la reprise d'une échéance après redémarrage demande encore le reçu du contrôleur,
pas une nouvelle durée. Le plafond global10USD/jour reste une autre dépendance.

Qualification de cette partie : témoins synthétiques sur le vrai Ledger, puis
régression Ledger et contrôles sans-feature/daemon sous poste cpu à luciepc.
Une partie du target archi pourra être reprise uniquement par la garde commune,
après quiescence de l'ancien WT, jamais partagée. Les deux ensembles de preuves
restent distincts et les intégrations ne sont pas mélangées.
