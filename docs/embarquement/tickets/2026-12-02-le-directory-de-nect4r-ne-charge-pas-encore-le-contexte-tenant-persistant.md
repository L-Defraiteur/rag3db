# Le Directory de nect4r ne charge pas encore le contexte tenant persistant

- **État** : ouvert (2 décembre 2026, suite du lot3 ; le contrat des clés a été livré par nect4r PR38)
- **Pour** : embarquement, backend déclaré du lot3 ; arbre principal pour le raccord HTTP3d
- **Famille** : produit
- **Gravité** : moyenne : la mémoire seule ne restaure pas l'identité ni les politiques après arrêt, et ne suffit pas aux réponses de clés complètes
- **Atteignable en service** : oui, le serveur utilise MemoryDirectory par défaut ; aucune persistance de tenant n'est qualifiée
- **Touche rag3weaver** : oui, son usage en bibliothèque par nect4r ; ne pas ajouter de logique métier nect4r dans son runtime

## Acquis et manque

nect4r PR38, mainaa12fbb264f7abbc851b8b8d1d75f83df5d01574 : Directory/NewKey,
PATCH, rotation atomique, politiques conservées et appliquées au chemin HTTP,
Money6 strict ;107tests locaux et CI verte avant fusion. Rapport
`docs/embarquement/02-12-2026/03-nect4r-key-directory-qualified.md`.

Le contrat n'est pas une implémentation persistante. Les deux étages de bases,
Tenant/Account/Service (dont Account.external_id), le chargement du cache et sa
mise à jour depuis les événements du catalogue restent à réaliser selon le plan.
Directory::tenant_currency peut être absent ; MemoryDirectory exige un contexte
explicitement enregistré avant émission, sans EUR/USD ni prix de fournisseur
utilisé comme défaut. KeyRecord.account est une chaîne, pas une preuve
d'existence ou d'appartenance de compte.

Key.currency est requis par le draft d'API, et Current demande spend/tokens/reserved.
Les vrais compteurs sont une dépendance séparée du lot5. Ni une devise ni des
zéros ne doivent être fabriqués pour déclarer3d complet. Les clés portant un
plafond refusent503 key_limits_unavailable avant fournisseur en attendant les
réservations ; ne pas retirer ce refus avant qualification de leur remplacement.

## Suite autorisée à préparer et critères de fin

Composer les backends déclarés de rag3weaver : cœur séparé, base par tenant,
connexions respectant le buffer_pool du manifeste, cache mémoire sur le chemin
chaud, et lectures/événements pour le tenir. Reprendre le plan nect4r et les
mesures déjà conservées ; la primitive mémoire PK chez hotfixs est un chantier
moteur distinct, pas un prétexte pour figer87Mio comme coût normal par tenant.

Témoins rouges avant fix : restaurer le Directory après réouverture de bases
privées (empreintes, révocations, expiration finale/grâce, modèles, réseaux,
trace, Money6/devise), aucun secret clair conservé ; compte/service étranger
404 sans ouverture de sa base ; mutations transactionnelles et échec d'écriture
sans admission fantôme. Prouver que resolve/key ne lisent pas une DB dans le
chemin chaud. Choix de plafond de bases ouvertes à mesurer, pas extrapolé sans borne.

Le raccord3d doit refuser le contexte absent, ou déclarer son indisponibilité dans
le contrat HTTP sans faux champ observé. La devise est une donnée explicite du
tenant, pas un arbitrage implicite depuis un exemple de documentation.
Le lot5 qualifie les compteurs/réservations avant toute activation de plafonds.
Aucun déploiement, clé réelle ou essai fournisseur payant sans autorisation séparée.
