# Backend déclaratif : les textes publics d'un site

Une entité `Section` : une section d'une page publique (`page`, `title`, `lang`, `text`), cherchée en plein texte
(lucivy) et par le sens (bge-m3). C'est le backend que sert l'entrée publique de l'hôte (`GET /public/search`), par son
outil `search_sections` ; `put_section` y verse les textes.

**N'y verser que des textes publics** : ce que les pages du site montrent déjà. Jamais une vision, une page de
session ni un ticket : tout ce qui est ici peut être rendu à n'importe quel visiteur.

Les graphes d'écriture et de lecture sont ceux du gabarit `notebook` ; la recherche est l'outil partagé
`tools/search_structured.mmd`. Sans service d'embarquement, la recherche reste en plein texte et le dit.
