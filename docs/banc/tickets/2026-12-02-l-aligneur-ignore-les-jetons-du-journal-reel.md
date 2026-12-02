# L'aligneur ignore les jetons du journal réel

- **État** : en cours, identifié le 2 décembre 2026 à la reprise
- **Famille** : produit
- **Gravité** : réponse fausse ; le compte rendu du banc affiche zéro jeton malgré une consommation renseignée
- **Atteignable en service** : non, outil d'analyse des traces d'agent utilisé par le banc
- **Touche rag3weaver** : oui, scripts/agent_path_align.py et contrat Event::LlmCall de src/events.rs
- **Pour** : banc
- **Signalé par** : préparation de la comparaison DeepSeek prévue dans le rapport banc du 2 décembre

## Constat et preuve à acquérir

Event::LlmCall sérialise prompt_tokens et completion_tokens dans les journaux réels. L'aligneur de la branche du témoin1 lit usage.input_tokens/output_tokens ou input_tokens/output_tokens à la racine ; les champs réels passent donc à zéro. Un témoin CLI sur un journal synthétique conforme au contrat, sans appel de modèle, doit exiger les totaux renseignés. Garder la compatibilité des traces anciennes input/output et usage.

## Fin

Témoin rouge sur SHA poussé, correctif limité à la lecture des alias de jetons, puis témoin vert et trace legacy toujours verte. Reporter la preuve dans la reprise du banc. Aucun appel cloud ni coût réel autorisé par ce ticket ; la passe DeepSeek attend le témoin1 déposé, son budget et la file.
