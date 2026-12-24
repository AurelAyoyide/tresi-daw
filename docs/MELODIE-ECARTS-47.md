# Ce que le moteur 47 savait faire et que le moteur Rust n'a pas encore

Inventaire du 2026-12-24, avant le chantier « finir le moteur de mélodie ». Le moteur 47 est le moteur JavaScript du
projet web (`melodymind/src`, gelé) ; il fait environ 10 000 lignes pour la mélodie, l'harmonie et le jeu, le moteur
Rust environ 1 900. La décision (`docs/MELODIE-DECISION.md`) reprend son savoir, pas son code : aucune parité octet par
octet. Ce tableau dit ce qui reste à reprendre, pour qu'on ne perde rien de ce qui faisait sa qualité.

## Déjà repris

| Savoir du moteur 47 | Où, en Rust |
| --- | --- |
| Accroche, réponse, retour, conclusion (`hook-melody.js`) | `tresi-melody::lead::form` (cinq formes de phrase) |
| Mélodie à mi-vitesse en drill et en trap (`half-time-melody.js`, moteur 41) | grille mi-vitesse de `lead` |
| Entrées décalées, respiration avant la phrase suivante | `lead::rhythm` |
| Appuis sur les notes de l'accord | `lead::pitch` |
| Accords mesurés : voix, étendue, septième ou neuvième (`chords.js`, moteurs 44 et 47) | fiches de `tresi-style`, `tresi-melody::chords` |
| Contre-mélodie qui répond dans les silences (`counter-response.js`) | `tresi-melody::counter` |
| Glissés et vibrato, profil « dry » | `tresi-melody::play` |
| Tri de candidats | `tresi-checks`, la mélodie écrite 8 fois |
| Le motif repris (A, A', B…) — en partie : les formes mesurées reprennent une phrase telle quelle ou avec sa fin changée (2026-12-24) | `lead::form`, `docs/mesures/MELODIES-REPRISES.md` |
| Le motif (`phrase-plan.js`, `melody.js`), sous la forme que mesurent les kits : un rythme gardé d'une phrase à l'autre, les notes qui suivent les accords, la reprise note pour note (2026-12-24) | `lead::replay`, `docs/mesures/MELODIES-REPRISES.md` |

## Pas encore repris (dans l'ordre où on les reprendra)

| # | Savoir du moteur 47 | Fichier JS | Ce que ça apporte |
| --- | --- | --- | --- |
| 1 | Les transformations du motif : A' transposé, B renversé ; sommet placé entre 55 et 80 % de la phrase. Mesuré le 2026-12-24 : rares en trap et en UK drill (transposée dans 6 mélodies de trap sur 100, renversée dans 1 de UK drill sur 27) ; le motif y tient au rythme, repris ci-dessus. À reprendre pour les genres où elles se mesurent | `phrase-plan.js`, `melody.js` (« motif DNA ») | une boucle qui varie sans perdre son accroche |
| 2 | L'ostinato de drill, mesuré sur 27 mélodies de UK drill : 1 mélodie sur 4, motif d'une mesure en croches dans l'aigu, cellule de 4 hauteurs | `drill-ostinato.js` (moteur 43) | la mélodie rapide typique de la UK drill |
| 3 | Appoggiatures et retards : la note au-dessus sur le temps fort, résolue en descendant | `melodic-appoggiaturas.js` (moteur 32) | de la tension sur les temps forts au lieu de tomber toujours droit |
| 4 | Notes de passage chromatiques, brèves, sur un temps faible | `chromatic-passing.js` (moteur 34) | des lignes moins scolaires |
| 5 | Tensions sur les notes tenues (9e, 11e, 13e ; altérées si elles se résolvent) | `melodic-tensions.js` | la couleur soul et R&B ; peu utile pour les genres actuels |
| 6 | L'humanisation : force et placement qui respirent | `humanize.js` | un jeu moins mécanique |
| 7 | Ornements bornés dans la gamme | `ornaments.js` | des fioritures contrôlées |

## Ce qui est nouveau en Rust et n'existait pas en 47

- Les mesures des vrais kits : les 100 mélodies de trap de JRHITMAKER (`docs/mesures/JRHITMAKER.md`) n'ont servi
  qu'aux gammes ; elles serviront de référence pour la densité, les sauts, l'étendue et la manière de varier.
- La fenêtre d'écoute (`tresi-lecteur`) pour juger chaque essai.

Chaque point repris sera vérifié par un test et jugé à l'écoute ; le tableau est mis à jour à chaque reprise.
