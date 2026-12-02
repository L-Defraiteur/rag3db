# B2 indépendant : interface et preuve synthétique

## Ce qui est qualifié

Source **ef64dae3dd84ca81d297cefe6424559f34871335**, branche
`cx-archi-b2-contract-02dec-r1`, WT distinct `~/git_workspaces/archi/02-12-2026-b2-contract`.
À luciepc, sous poste cpu32G, Cargo-j8, sans provider réel : **42/42,0 échec,
0 ignoré**,0.21s. Ce sont18 témoins B2 et24 régressions du registre existant.
Les18 noms sont comparés au source : aucun absent ou supplémentaire.
Portée validation-3qq0o3ca : VERT/code0/restes[]/nettoyétrue.

Sur le même SHA, `cargo check --tests --no-default-features` et le même avec
`--features daemon` finissent code0. Pas de passe complète ni de check_features9/9
revendiqués pour ce lot ; aucun dépôt au pousseur ne vaut intégration implicite.

La primitive est `usage_ledger::delegation` (Unix). Elle fournit des contextes
parent/enfant, profondeur et échéance héritées, puis des réservations atomiques
sous tous les plafonds de leur chaîne. Le coût enfant reste attribué à son run
et à ses ancêtres dans la même session, via le registre unique.

## Interface pour le banc

- `Limits { max_depth: usize, max_usd: f64, timeout: Duration }` : valeurs explicites,
  USD fini/non négatif, durée positive. Le contrôleur applique le défaut de
  profondeur1 de B2 lorsqu'il lit les déclarations ; aucun budget monétaire implicite.
- `Scope::root(Caller, Limits) -> Result<Scope, String>` : identité agent/session/run
  non vide, human=false. Le contrôleur fournit l'identité, pas les arguments du modèle.
- `scope.child(agent, run, Limits)` : même session, nouveau run, ancêtres exacts,
  aucun cycle/élargissement ; l'échéance est bornée par celle du parent.
- `scope.reserve(&Ledger, slug, provider, private, Tokens, batch)` : une réservation
  avant action, prix existants et plafonds de tous les ancêtres vérifiés sous verrou.
  Le reçu est le `Reservation` ordinaire ; `receipt.line.id`, caller et ancestor_runs
  peuvent lier la trace d'admission. Ne pas reconstruire ou réécrire ce reçu.
- `ledger.settle(&receipt, Some(actual_tokens))` : usage reçu ; `None` garde la borne.
- `scope.spending(&Ledger)` : coût de ressources USD du run et de ses descendants,
  sur les mois du registre. Pas un second compteur ; pas de double comptage reserve/settle.
- `scope.caller()`, `ancestor_runs()`, `bounds()`, `depth()`, `limits()`, `deadline()`
  donnent la provenance et les bornes ; `check()` vérifie l'admission monotone.

Exemple **synthétique**, avec un Ledger privé dont le tarif b2-synthetic vaut
1USD/million de tokens de sortie (la fixture des témoins), sans appel modèle :

```rust
use std::time::Duration;
use crate::usage_ledger::{Caller, Ledger, Tokens};
use crate::usage_ledger::delegation::{Limits, Scope};

fn synthetic_child(ledger: &Ledger) -> Result<f64, String> {
    let parent = Scope::root(
        Caller { agent: "orchestrator".into(), session: "team:sample".into(),
                 run: "parent-run".into(), human: false },
        Limits { max_depth: 1, max_usd: 0.1, timeout: Duration::from_secs(60) },
    )?;
    let child = parent.child("analyst", "child-run",
        Limits { max_depth: 1, max_usd: 0.05, timeout: Duration::from_secs(20) })?;
    let receipt = child.reserve(ledger, "b2-synthetic", "synthetic", false,
        Tokens { output: 30_000, ..Default::default() }, false)?;
    // La seule action ici est un règlement synthétique : aucun generate/provider.
    ledger.settle(&receipt, Some(Tokens { output: 20_000, ..Default::default() }))?;
    parent.spending(ledger) // 0.02 USD ; l'enfant garde son identité propre.
}
```

La ligne JSON garde `caller.run=child-run`, `caller.session=team:sample`,
`caller.agent=analyst`, `ancestor_runs=[parent-run]`. La réserve et son règlement
portent le même id et la même filiation ; une incohérence refuse la lecture de
budget, pas une remise à zéro. Les anciennes lignes et appels ordinaires gardent
ancestor_runs absent ; leur facturation et leur lecture tolérante sont inchangées.

## Ce que les témoins établissent

Coût enfant→parent après règlement ; plafond propre enfant ; plafond commun de
frères ; deux réservations concurrentes, une seule admise à la limite du parent ;
borne maintenue sans usage et après abandon du processus ; séparation des
sessions/runs ; profondeur/cycles/identités/humain ; échéance héritée et expiration
sans sleep ; limites invalides ; coût au tarif des adresses privées ; prix absent,
monnaie autre que USD, ligne corrompue et identité trop longue refusés ; coût
conservé lors d'une relecture du même run et d'un passage de mois ; cohérence de
filiation réserve/règlement et refus d'une paire ambiguë.

Les lectures de budget sont strictes. Elles partagent la matérialisation des
calls du Ledger avec ses rapports ordinaires, mais refusent corruption, réserve
dupliquée, règlement sans réserve ou identité différente. Le règlement peut
changer usage/instant ; pas caller/ancêtres/modèle/provider/jour/free/batch/PID/début.
Une réservation ouverte garde sa borne pour le budget de ressources même si la
facturation générale la classe comme fantôme ; les24 tests existants restent verts.

## Rouges, verts et archives

| Source | Résultat observé | Journal SHA256 |
|---|---|---|
| d3783fa1e2b5b1e2358a76e523c45ff92d6b43a5 | 2PASS/14FAIL/0ignored ; garanties manquantes avant implémentation | f82f77c3bb0d41757c95e803bd7a9d5d4ec4d2c92863d30d682a43820ac34a23 |
| b19d32f25aca8f05a532ac428a87570dd7502028 | 40PASS/0FAIL/0ignored,0.20s ; cas initiaux et compatibilité | a44bc1f92da2674ec871c86c9718613e5ae3a0ab9cd8ac7e05e5b3da4af4cee7 |
| ca4a652b6ce6c27155477511f75de83949583333 | 2FAIL ciblés/0PASS/0ignored avant correction de cohérence | 06e8ec299887453fe104943bcac8ff333f74492f66e0b48e9cbe028d46072d35 |
| ef64dae3dd84ca81d297cefe6424559f34871335 | 42PASS/0FAIL/0ignored,0.21s | 86d6ef5d4d66e94150988281ff151c1a285f623eb9a0f80bfce0ebbdab53db52 |

Preuves, sources exactes, inventaire et portée :
- tablette : `~/.cache/rag3weaver-build/archi-b2-independent-proofs-v1/` ;
- PC : `~/.cache/rag3weaver-build/archi-b2-independent-proofs-copy-v1/`.

**23 entrées + manifeste**, réhashées sur les deux hôtes,0 écart. Manifeste :
`bf42ae80bc0d1098742b3d9bff791a0d4f35ea43d6ea288593ef014eda058ea2`.
Aucun rouge repeint ; les deux contrôles positifs du premier essai ne sont pas
présentés comme des rouges. Les18 derniers témoins sont inchangés entre les
contre-exemples ca4a et leur correction ef64.

## Limites et dépendances maintenues

**Ce n'est pas B2 raccordé au parcours IDE réel.** Aucun AgentTurnNode,
TeammateAdapter, MeteredLlm, fabrique de modèle ou flux IDE n'est modifié ici.
Le banc peut lire/qualifier cette interface ; il ne peut pas déduire qu'un vrai
appel enfant l'a empruntée. Scope.reserve devra **remplacer la réservation
ordinaire du même MeteredLlm**, pas s'empiler autour d'un client déjà métré :
sinon deux réservations compteraient le même appel. Aucun prix/token n'est tenu
dans un compteur parallèle.

Le futur pont devra construire le contexte fiable, signer parent et enfant,
réserver une vraie borne (entrée et max_tokens, pas un historique optimiste),
enregistrer tout usage reçu et signaler un dépassement réel sans effacer son
coût. Il devra aussi propager arrêt/échéance au provider : check() est une garde
d'admission, pas une interruption d'un callback bloqué. La reprise du coût est
durable ; celle d'une échéance après redémarrage requiert encore le reçu du
contrôleur. Capture stricte et cumul journalier10USD restent des prérequis distincts.

FD witness-hosts-close-2/4e634b1 et ed-daily-cap restent des dépendances de
l'intégration et de sa qualification complète ; vérifier leur landed/ascendance
avant de les considérer acquis. Aucun rang de file n'est modifié. Le lot FD
reste figé, ses preuves préservées ; le target archi unique a été repris par la
garde commune après quiescence, sans partage ni purge manuelle.

Ticket B2 fils ouvert :
`docs/rag3weaver-archi/tickets/2026-12-02-b2-contrat-de-delegation-et-budget-herite.md`.
Le parent delegate reste ouvert et les ajouts du banc sur sa branche ne sont pas
écrasés. Intégration par le pousseur seulement après revue des dépendances et
attestation complète appropriée ; aucun provider réel dans cette qualification.
