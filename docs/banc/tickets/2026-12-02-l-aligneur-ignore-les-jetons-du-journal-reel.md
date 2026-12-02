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

## Rouge puis vert acquis

Témoin CLI poussé 878b91083df22451d5d62c207eeb9c2f3ea77bfa : 2tests,1FAIL (le journal100/20 est affiché0/0),1PASSlegacy,0ERROR/skip,rc1. Correctif 91203956eee3e4873c2b0d08e89bab4fad437da8 : 2PASS/0FAIL/ERROR/skip,rc0,0.055s. Le script donne priorité aux champs du contrat réel prompt_tokens/completion_tokens et conserve les alias des traces anciennes. Tests sur tablette, Python isolé, sans modèle. Archives identiques sur les deux postes : ~/.cache/rag3weaver-build/banc-align-tokens-20261202 ; manifestSHAda89cba4862ea196f91c9e509fdb9c0031c125b8f2e425961fee31b698a71c5f.

Corrigé et poussé sur la branche de sonde banc/02-12-2026-equipe-sonde-depth ; à reprendre avec le témoin1 sans parents après les dépendances. Ticket conservé ouvert jusqu'à atterrissage, pas de vertDeepSeek déduit de ces fixtures.
