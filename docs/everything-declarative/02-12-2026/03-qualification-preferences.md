# Préférences : recette réparée, source qualifiée

Suite de reprise02 et du ticket2026-12-02-qualifier-la-preference-de-langue-de-l-ide.
Premier refus rc2 : cacheXDG isolé déplaçait le magasin implicite, pas de test joué.
Correction de recette : RAG3DB_LIBS_DIR absolu, fc64 épinglé/MD5manifest vérifiés
et SHA consignés, sans toucher la lib en place. Ancien rouge conservé.

Témoin source261 vert1/0/0, puis F8 découvre le manque de cfg code de la fixture.
Reproduction ciblée261 : E0433/rc101 ; correction publiée258df3f81df44ddab35d30bcb7b9a33e6a55a7d9
sur branche neuve ed-ide-preferences-2, une seule garde de test, pas de route changée.

Sur258 : témoin1/0/0 et F8 VERT8/8, logs complets par jeu (reprise4-green),
lib4SHA inchangés avant/après, WTpropre, processus attribués absents à la fin.
Respect posteCPU32G/timeout3000/jobs8/targetpropriétaire existant6.52Go.
Aucun provider partagé, service, données utilisateur ou plafond démo modifiés.
Tous détails/pins/SHAs dans le ticket ; trois rouges distincts conservés :
fonctionnel f389, recetteXDG rc2, fixtureE0433 rc101.

Dépôt demandé au pousseur avec attestation de258 et témoin suite lib ; statut
d'acceptation/fusion à relever avant de parler de présence sur master. La
branche qualifiée peut être donnée ànect4r-main comme provenance distincte ;
la route n'est pas déclarée déployée dans l'hôte vivant. Pas de nouvelle pose.

## Dépôt effectif

Accepté21:58:00 : ed-ide-preferences-2/258df3f81df44ddab35d30bcb7b9a33e6a55a7d9,
ligne queue relue, suite lib. Qualification et acceptation transmises à
nect4r-main et orchestration ; aucune fusion/pose annoncée avant observation.

## Fin de qualification — 3 décembre

PR1213 fusionnée : source258df3f81df44ddab35d30bcb7b9a33e6a55a7d9,
landed6c66ec06efdf28de588c0cbfc2c18b0383171873 ancêtre du master relu.
Socle i18n landedc4f1da484aaff08ff23d6310ba44850144aa57c8 également présent.
Pins transmis à nect4r-main ; [ticket clos](../../tickets/closed/2026-12-02-qualifier-la-preference-de-langue-de-l-ide.md).
Anciennes preuves/rouges conservés ; aucune pose sur l'hôte vivant.
