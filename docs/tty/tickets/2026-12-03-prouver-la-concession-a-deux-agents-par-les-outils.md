# Prouver la concession à deux agents par les outils

- **État** : en cours — préparation et premier témoin discriminant, capacités à vérifier
- **Famille** : produit
- **Gravité** : parcours de démonstration ; aucune réussite sans outils et livrable réellement vérifiés
- **Atteignable en service** : oui, équipe construisant un backend de données depuis ses pièces
- **Touche rag3weaver** : oui, témoins équipe et fixture demo-concession
- **Pour** : tty, coordination Banc pour capture IDE ; propriétaires des capacités manquantes à solliciter sur preuve
- **Signalé par** : Lucie,3décembre ; page05 orchestration du2décembre, §4

## Périmètre et frontières

Préparation ET témoin exécutable concession à deux agents en plusieurs tours,
en doubles uniquement, aucun Vertex. WT tty/03-12-2026-concession,
branche cx-tty-concession-two-agents, fichiers distincts du prévol Banc.
Témoin magasin livré PR1232/da818e1fda, à réutiliser comme précédent d'outillage,
pas comme backend préconstruit fourni aux agents. A2 atterri reste immuable.

Les agents ne reçoivent que but et pièces demo-concession. attendu.json reste
côté juge, backend/ historique jamais copié à l'entrée. L'agent inspecte
réellement le XLSX, découvre les prix sur demande (à ajouter via générateur
déterministe s'ils manquent), signale ; l'orchestrateur crée puis attribue
un vrai ticket Ruche. Le backend se construit par les outils, ses noms et son
découpage sont libres. Déclarer le chemin utile permet au juge de retrouver
le livrable. Vérifier filtre prix puis ouverture fiche ; si échec, retour à
l'équipier, réparation puis nouvelle preuve avant clôture du ticket.
Le script pilote les réponses modèle, jamais sorties d'outil, états ou tickets.

## Incréments exécutables

1. Préflight discriminant des capacités accessibles dans un vrai équipier :
   inspection XLSX, coordination/ticket et construction déclarative. Prouver
   le premier manque observable, sans se satisfaire d'une fonction non exposée.
2. Pièces prix sur demande déterministes, oracle juge séparé, deux agents et
   plusieurs tours réels avec découverte et attribution dans la Ruche.
3. Backend construit et catalogue vérifié ; branche de vérification refusée,
   retour correctif à l'équipier, clôture uniquement après preuve. Capture IDE
   coordonnée avec Banc après preuve exécutable, sans doublon de prévol.

## Fin et preuves attendues

Témoins prépubliés, rouge observé sur SHA figé pour tout correctif, vert sur
source poussée ; aucun skip ni zéro test présenté vert. Journaux de vrais
appels/outils/tickets, trace des deux agents, livrable et oracle séparés,
preuve filtre+fiche et reprise après refus. Un premier blocage observable
reste ouvert et est transmis à son propriétaire avec ce ticket et les bruts ;
les parties non réalisées ne sont pas déclarées livrées. Builds/tests sur
luciepc sous poste CPU32G, target tty existant, hôte jetable sans données réelles.
