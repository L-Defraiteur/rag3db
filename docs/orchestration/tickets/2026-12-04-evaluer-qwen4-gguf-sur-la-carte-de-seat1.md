# Évaluer Qwen4 GGUF comme modèle local pour les tests d’agents

- **État** : ouvert, piste différée sans lancement automatique
- **Famille** : produit
- **Gravité** : planification d’un essai de coût et de qualité
- **Atteignable en service** : non, essai envisagé sur hôte jetable
- **Touche rag3weaver** : oui, boucle d’agent et outils réellement proposés
- **Pour** : orchestration, puis Banc lors d’un créneau libre de seat1
- **Signalé par** : Lucie le 4 décembre, à partir de l’annonce Unsloth

## Candidat

[Qwen4-35B-A3B-GGUF](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF) en UD-Q4_K_XL. La [fiche des engrams](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/blob/main/engram/README.md) décrit leur substitution. L’annonce transmise cite 36,2 GB au téléchargement, jusqu’à 250 jetons décodés/s sur RTX 5090 et une amélioration du décodage. Aucun débit AMD ni gain pour la tâche complète n’est établi. Commencer par une seule quantification et son engram par défaut. Épingler les révisions du modèle, du moteur et du gabarit d’appel d’outils.

## Créneau et isolation

Sur luciepc, les scripts de session seat1 sélectionnent card0. Le 4 décembre, cette carte correspond à la Radeon AI PRO R9700 au PCI 0000:07:00.0, renderD130, environ 31,9 Gio exposés. L’autre R9700 est au 04:00.0. logind n’annonce que seat0 au relevé, ce qui ne suffit pas à conclure que la carte est disponible.

Avant de télécharger, vérifier le SSD disponible et le support réel de cette architecture, des appels d’outils et du déport engram/MoE par la version HIP ou Vulkan choisie. Ne lancer que sur un créneau seat1 effectivement libre. Vérifier session graphique/jeu, utilisateurs du périphérique, verrou poste gpu et identité PCI de la carte réellement sélectionnée par le moteur. En cas d’ambiguïté s’abstenir. Écoute loopback sur port jetable hors 7991, aucun repli sur la seconde carte ni fournisseur distant. Prévoir un arrêt borné avant la reprise de seat1, ne jamais arrêter une session de Lucie. Aucun cache de modèle sur tablette.

## Critère utile à la décision

Reprendre la petite tâche A17 à deux agents sur données synthétiques, avec la même demande, les mêmes outils et le même juge que la référence scriptée. Démarrer la capture et la trace avant le premier appel réel. Vérifier délégation, lecture effective par l’équipier, rapport de résultat écrit par le parent et clôture vérifiée. Le modèle ne voit pas le résultat attendu. Garder aussi les échecs. Mesurer le temps jusqu’au premier appel d’outil valide et jusqu’au résultat, les appels invalides ou répétés, le débit de décodage, le contexte, la VRAM maximale, la RAM et les lectures SSD. Distinguer à froid et à chaud si le premier passage justifie un second.

Clore avec un verdict borné au matériel et au scénario, les preuves, et la confirmation de libération du GPU. Un problème de compatibilité documenté avant chargement est également un résultat utile. Aucun téléchargement, achat, build ni essai demandé au titre de cette prise de note.

## Créneau précisé par Lucie et préchargement

Préchargement sur le SSD de luciepc autorisé immédiatement. Pour l’inférence, préférer minuit inclus à 9 h exclues, heure de Paris. Ce créneau ne dispense jamais du contrôle que seat1 est libre. Ne pas commencer si la durée bornée de l’essai et du nettoyage dépasse 9 h. Prévoir la libération anticipée si Lucie reprend le jeu. Le décideur Qwen et les modèles d’embedding occupent déjà l’autre R9700 (04:00.0 selon le relevé matériel) ; ne jamais lui allouer de couche, y déporter un expert ou arrêter ses services. Vérifier l’exclusion de ce GPU du processus avant chargement et son absence d’allocation par le processus pendant l’essai. À défaut d’isolation vérifiable, suspendre.

Révision Hugging Face épinglée à 85a51187d937d87d799be9a10fa30732ee31432c. Deux shards texte UD-Q4_K_XL, 36 239 364 384 octets attendus en tout, sans projection vision ni engram alternatif. Répertoire privé de travail sur le PC :
`/home/lucied/models/unsloth/Qwen4-35B-A3B-GGUF/85a51187d937d87d799be9a10fa30732ee31432c/UD-Q4_K_XL/`.
Le préchargement qwen4-seat1-preload-04dec écrit en .part et vérifie taille et SHA-256 LFS avant de publier chaque fichier sous son nom final. Ce transfert ne charge aucun modèle en VRAM et ne programme pas de service d’inférence récurrent.

## Repère externe sur R9700 communiqué par Lucie

Le 4 décembre, un tiers rapporte des mesures sous Linux avec un Ryzen 9 5950X et une Radeon AI PRO R9700 de 32 Go. Le graphique transmis porte sur la génération après une entrée d’environ 19 700 jetons. Lecture approximative des barres Qwen4 : 60 jetons/s sous HIP, 80 sous Vulkan, 107 sous Vulkan avec MTP. Le gain publié de 2,87× a pour référence l’ancienne configuration de production Qwen3.8. Sur Qwen4, les deux barres Vulkan suggèrent un gain voisin de 34 % avec MTP. Q6_K est rapporté par l’auteur ; la répartition VRAM/RAM/SSD, les taux d’acceptation MTP et les journaux bruts ne sont pas fournis dans l’extrait. Le graphique ne mesure ni la vitesse d’ingestion du prompt ni la qualité d’une tâche d’agent.

Garder le UD-Q4_K_XL déjà en préchargement. Si l’essai court réussit, comparer Vulkan sans/avec MTP sur le même moteur compatible, GGUF, engram, prompt, contexte, cache et budget de sortie. Consigner séparément les jetons d’entrée traités/s et les jetons de sortie acceptés/s. Une entrée d’environ 19,7k sert de comparaison complémentaire si la VRAM et le créneau le permettent. L’oracle A17 reste le test d’usage. Aucune variante Q6 ni mesure locale déduite de ce témoignage.
