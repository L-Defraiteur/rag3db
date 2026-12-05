# Politique de contexte projet dans les gabarits de tour

## Migration bornée du 5 décembre

Base compatible 05bd1411fe (bootstrap7671 + projection contexte e4ec + corrélation des observations par manifeste). TTY consulté avant diff : aucun verrou sur projects.rs/teammate.rs/gabarits, aucun préfixe Rust à conserver pour son double ; sa sélection interactive reste un autre jalon. C7 garde Step::tool_defs et famille browser : ces blocs ne sont pas modifiés.

Source produit df0c24cf48912ba72e0800720c19c88eed1193a5, branche codex/archi-project-context-templates-05dec. Réemploi du mécanisme existant prompts::Texts / prompt_texts : clés livrées dans templates/teammate/prompts/texts.json, surcharges dans <config>/templates/teammate/prompts/texts.json relues à chaque pas. Aucun nouveau chargeur, registre, hiérarchie, API ou droit. projects.rs::task_project_context reste strictement inchangé : l’hôte fournit les faits structurés root/candidates/selected/source ; l’erreur de lecture est une donnée {available:false,error}, pas une prose concurrente.

Clés de formulation/politique déclarées :
- context.project, variable {$project} : JSON des faits. Le texte livré distingue données/instructions/permissions, explique selected, interdit le choix automatique et demande de proposer les candidats à la personne lorsqu’un choix est nécessaire.
- context.workspace, variables {$tree}/{$folder} : mêmes chemins et instruction de présentation que le texte Rust retiré.
- context.expected_report et context.expected_approval : mêmes instructions de livrable/attente déplacées sans changer leur protocole.

Le montage Rust sélectionne les données et le nom de clé, remplit le gabarit et compose le message. Plus de formulation concurrente projet/workspace/livrable dans ce bloc Rust. Aucun changement de la route mailbox, du setter, du catalogue, de Step::tool_defs, browser, scout, index ou moteur. La formulation « proposer » n’implémente pas une capacité de sélection : le refus PTY TTY9f0a4864e5 (réponse reçue sans affectation) reste ouvert et distinct.

## Rouge puis même parcours vert

Témoin prépublié 4495e4d7fd37ac1c0a45b8b9871b2ada02ed9006, ajouté à teammate_tests/prompt_templates.rs. Deux tours natifs de la même tâche/hôte, même binaire : un fichier privé texts.json déclare POLITIQUE-A puis est édité en POLITIQUE-B entre les tours ; surcharge workspace aussi. Deux projets pour la même racine synthétique, pas de choix, callback local qui rend un texte et step_done. Preuves écrites avant assertions.

Rouge sur produit précédent :0/1/0,1.20s, validation-_52ehok5. Les deux tours existent mais les surcharges projet n’atteignent pas le message, texte Rust maintenu. Brut intact dans rouge/.

Correctif df0c, témoin inchangé byte pour byte. Un refus de recette intermédiaire est conservé dans vert/ : SHA concaténé trop long lors de génération du script, contrôle de tête refusé AVANT Cargo/test/modèle (validation-nzznwb7a). Erreur de montage comprise et réparée en recette privée sans modifier source ni assertions.

Exercice effectif du même témoin après correctif :1/0/0,1.10s, validation-_mw4wg6p VERT/code0/restes=[]/nettoye=true, sous poste cpu/32G/j8/confineur. Deux callbacks : message1 contient A seulement, message2 B seulement. Même hôte, deux ended ; aucune recompilation ni relance de l’hôte ENTRE A et B. Les deux IDs des projets et selected:null sont conservés dans les deux messages, variables workspace remplies, ancien texte Rust absent. Tache.project reste None. Zéro fournisseur réel. Ce parcours qualifie la surcharge à chaud projet + workspace ; pas les branches expected_report/approval (leur texte/protocole est conservé en lecture de diff), ni tous les comportements métier d’un modèle.

## Reprise et preuves

WT PC /home/lucied/git_workspaces/archi/05-12-2026-project-context-templates ; branche codex/archi-project-context-templates-05dec. Preuves PC seules à conserver : /home/lucied/.cache/rag3weaver-build/archi-project-templates-20261205/{rouge,vert,vert-source-exacte}. Manifeste rouge SHA256 f3414b56720ac29d5a800e5093068de385dd282fddfe23579a47b9d6b8e9152d ; refus de recette8a6f8036e632b1925ff6b5ea92f8cf1478d8df898b8f9dc522f6bf32f30c1fbb ; vert effectif7cde5f4a0b9a5a8d379223236240f834b42113d5478a5339d0b35d7121668f08. run.sh fixe la source exacte, run.log et evidence-7b1f.json conservent messages et boîte (nom historique de recette, pas ancienne source7b1f). Aucun job restant, WT conservé.

Prochain résultat utile : transmettre ce contrat déclaré à TTY/C7 pour composition de leur parcours, sans conserver un préfixe Rust dans le double. La sélection effective suite à un choix humain, la présence et la livraison restent des travaux distincts, pas une promesse du texte. Pas de F9/matrice de routine, UI, client TTY, service, Sairen, appel payant, file ou déploiement. Ticket parent ouvert.
