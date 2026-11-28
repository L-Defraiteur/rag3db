# Rapport de la journée du 28 novembre 2026

Lucie a relancé toutes les sessions le matin. Deux chantiers en parallèle, sur Gemini : **la présentation de
rag3weaver** (l'IDE d'après la maquette, l'éditeur de graphe d'abord ; everything declarative) et **les petites mains**
(rag3weaver archi). L'orchestration a assigné, tranché, surveillé le poste et le pousseur, et itéré la maquette avec
Lucie.

## Posé sur master : 30 lots (PR 759 à 788)

- **Docs de l'orchestration** : tickets du 24 au 28, rapports, vision « un gros modèle qui décide, un petit qui écrit »
  (759, 761, 762).
- **Les correctifs du 24, repris par archi en lots propres, rouge d'abord** : les consignes vues d'un tour à l'autre
  (766), la notice d'index (772), « l'index en premier » (777), le travail en place (779) ; le refus « contexte plein »
  qui demande `chemin:ligne` (763), le plan perdu (776), l'époque de l'hôte (782), les noms de la porte en anglais (784),
  le prix de flash-lite dans le gabarit (778).
- **tty** : le terminal relance l'hôte (760), la réflexion du modèle (764), `/model` lit les modèles du dossier (765),
  quitter marche toujours (768), la reprise sur un hôte relancé (785), les premiers mots retrouvés (788).
- **everything declarative** : le juge des lots (767, 774, 775), l'éditeur de graphe en lecture (770), un nœud-graphe
  s'ouvre (786), les types vérifiés au chargement (787), les prix retombent sur le gabarit modèle par modèle (773),
  chaque ligne « À intervenir » porte son action (780).
- **recherche** : un message envoyé pendant un tour du chat n'est plus refusé, il devient une note du tour (781).
- **G** : la voie du pousseur réservée à son service (771). **Le juge des lots est allumé depuis 15 h 43** (modèle
  `small`, 0,18 centime au premier essai réel ; ne bloque rien).

## Décisions de Lucie

- On reste sur **Gemini**, avec les petites mains et l'IDE d'après la maquette ; les questions Claude Code attendent.
- **Rôles de modèles** (`large`, `small`, plus tard `hands`, `vision`) : les gabarits parlent en rôles, une config les
  relie aux modèles, sans imposer de fournisseur.
- **MVP en « bring your own key »** ; à terme, vendre aussi l'accès. Licences : Apache, MIT, BSD ; GPL à éviter ; AGPL,
  Elastic et clauses anti-concurrence exclues (OCRia-1 abandonné).
- **Tout en graphe, en briques minimales** ; un DAG actif est une **instance** de son gabarit, ses valeurs vivent dans
  le backend ; créer un graphe dans l'éditeur écrit le `.mmd` (positions dans `<nom>.layout.json`).
- **Garder le layout des maquettes**, avec « bientôt » sur ce qui manque ; des **cartes** partout, dépliables, en
  densité réglable.
- Un message envoyé pendant un tour **ne se perd jamais** (comme dans le terminal).

## Incidents

- **La file du poste faussée** : des scripts d'archi et de tty lançaient leurs essais par la voie réservée au pousseur
  (`POSTE_VOIE=pousseur`) ; deux lots d'ED ont attendu plus de 30 min. Corrigé chez eux, puis par G dans `poste`.
- **Un témoin instable** (la seconde carte d'accord) a fait rougir une passe ; la cause, mesurée par recherche, était le
  refus de l'hôte pendant la relance d'un tour : corrigée par la note du tour (781).
- Des identifiants français à trois reprises chez tty : renommages en un lot, règle rappelée.

## La maquette (artefact « La ruche rag3weaver »)

Copie locale à jour : `~/Documents/rag3weaver-presentation/maquette/` (à recopier depuis l'artefact après cette
journée). Écrans ajoutés le 28 : **l'accueil** (projets et leurs dépôts, vue globale, tickets en cartes sur quatre
colonnes, priorités et dépendances, chemin discret vers le graphe de chaque lot), **les workflows** (une carte par
workflow), **le fil d'un ticket** (la conversation avec les outils, le graphe, le schéma, l'accord), **les tickets
depuis les mails** (un gabarit pour toute équipe) et **l'orchestrateur qui assigne** (dépendances, priorité, affinité,
capacité). Les éditeurs de graphe de l'archiviste et de l'agent ont reçu les ports typés, les deux vues, les widgets, le
nœud valeur et le formulaire d'un nœud-graphe.

## À la reprise

1. archi : le reste de sa pile (l'éclaireur, la réécriture par paquets, les rôles, la politique de contexte), puis les
   petites mains (mesure de base avec banc, puis la main d'édition).
2. ED : les ports cibles et les widgets, puis le ValueNode ; l'accueil ruche quand Lucie valide la maquette.
3. tty : `--plain` après une relance, puis les renommages en anglais.
4. Réinstaller chez Lucie un hôte et un terminal à jour quand la pile d'archi est posée (l'installé date du 24) ; la
   surcharge de `system.md` est déjà retirée (renommée `.avant-28-11-2026`).
