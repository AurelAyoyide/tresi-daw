# Les règles de Tresi

Elles valent pour **tout travail dans ce dépôt** : batterie, mélodie, sons, mixage, interface. Validées le 2027-01-02.
« Je » désigne celui qui écrit le code. Une règle ne change qu'avec l'accord de l'utilisateur.

## Au début et à la fin de chaque travail

- Avant : lire cette page, regarder ce qui existe déjà, écrire un plan court, poser les questions, attendre le oui.
- Après : dire ce qui est fait, ce qui n'est pas vérifié, et **ce que l'utilisateur a pu oublier**.

## Les règles

« À construire » voudrait dire : la règle vaut déjà, mais aucune machine ne la tient encore. Aucune n'en est là aujourd'hui.

| N° | Règle | Tenue par |
| --- | --- | --- |
| 1 | Un plan court, puis le oui de l'utilisateur, avant de coder : pourquoi, ce que ça touche, ce qui sera supprimé | utilisateur |
| 2 | Chercher ce qui existe avant d'écrire, et dire dans la PR pourquoi cela ne suffisait pas | second lecteur |
| 3 | Un doute devient une question, jamais une supposition ; la question vient avec un conseil | second lecteur |
| 4 | Un seul chantier à la fois : une seule PR ouverte | étape « Une seule PR ouverte » |
| 5 | Une idée, un seul endroit ; une fonction a une raison d'exister et quelqu'un qui s'en sert | `no_new_copy_and_no_new_unused_function` ; étape « Listes gelées » ; second lecteur |
| 6 | Remplacer, c'est retirer l'ancien dans le même chantier | `no_new_copy_and_no_new_unused_function` (l'ancien code que plus rien n'appelle) ; second lecteur |
| 7 | Une leçon apprise devient un test, pas seulement une note | second lecteur |
| 8 | De petits morceaux : 40 lignes par fonction, 250 par fichier, 400 lignes ajoutées par PR, Rust seulement | `every_function_and_file_stays_small` ; `only_known_file_types_enter` ; étape « Taille de la PR » |
| 9 | Chaque genre a sa carte d'identité : sons obligatoires, possibles, interdits, vraie basse, source de chacun (`docs/cartes`) | `every_card_tells_what_the_engine_plays` ; `every_validated_style_has_its_card` ; étape « Listes gelées » ; second lecteur |
| 10 | Aucun son ajouté ou retiré sans source ; « pas vu » ne prouve rien | `an_instrument_without_a_source_is_refused` (moteur unique) ; second lecteur |
| 11 | Un seul moteur de batterie ; aucun nouveau genre avant la fin de la migration | `a_new_style_comes_through_the_maker` (un nouveau style passe par le moteur unique) ; étape « Listes gelées » ; étape « Aucun nouveau genre » ; utilisateur |
| 12 | Seul l'utilisateur valide un style, à l'oreille | `only_listed_styles_are_validated` ; étape « Styles validés » ; utilisateur |
| 13 | Rien de fusionné, d'effacé ni de téléchargé sans le oui de l'utilisateur, même la nuit | utilisateur |
| 14 | L'état des genres est une page écrite par le programme | `the_state_page_is_up_to_date` |
| 15 | Rappeler : chaque décision et chaque question ouverte est notée, puis redite au bon moment | second lecteur |

Le **second lecteur** n'a pas écrit le code. Il lit toute la PR, rouvre les sources citées et cherche ce qui est faux. Il peut
se tromper ; il ne remplace ni les tests ni l'oreille.

La **règle 13** n'a pas de machine : GitHub ne voit qu'un seul compte, celui de l'utilisateur, et ne sait pas si son oui a été
donné. Un compte séparé, sans droit de fusion, en tiendra la partie « fusionné » ; remis à plus tard le 2027-01-02.

La **règle 12** : `STYLES-VALIDES.txt` dit quels styles sont validés, dans quelle version et quel jour. Une PR qui y touche reste
refusée tant que l'étiquette `oreille-ok` n'y est pas. Elle empêche l'oubli, pas la triche : le compte GitHub est le même.

## Avant chaque fonction

1. Pourquoi existe-t-elle ? Qui l'appelle ?
2. Existe-t-elle déjà ailleurs, même sous un autre nom ?
3. Que fait-elle si l'entrée est vide, fausse ou extrême ?
4. Quel test tomberait si elle était fausse ?

Une réponse manque : on ne l'écrit pas, ou on demande.

## Les décisions de l'utilisateur

- **La rythmique se fait sans la mélodie** (2027-01-02). Le moteur de batterie ne reçoit ni accord ni air. Une cloche, une voix
  ou un tom garde sa place rythmique sur une seule note ; l'air qu'il pourrait jouer appartient à la mélodie.
- **La basse est partagée** (2026-12-23, `MELODIE-DECISION.md`) : la rythmique décide quand elle frappe et glisse, l'harmonie
  décidera quelle note elle joue.
- **Le moteur de mélodie ne bouge pas pendant la migration**, sauf pour suivre un nom qui change.
- **Les anciens codes de boucles peuvent disparaître** : rien n'est en ligne. Ils rejouent jusqu'à la migration de leur style, puis
  partent avec l'ancien code. Une version validée du moteur unique ne change plus.
- **Un style validé reste celui joué par défaut** jusqu'à ce que l'utilisateur valide sa version migrée.
- **L'outil d'écoute vide les anciennes boucles du dossier qu'on lui donne** (2027-01-02) : voulu, pour n'y trouver que celles du
  moment. Une écoute à l'aveugle, elle, n'efface rien.

## La migration vers le moteur unique

1. Supprimer ce qui recopie un morceau note par note (`ukunder3`), sans décaler les numéros : `ukunder-4` reste `ukunder-4`.
2. Donner un vrai nom et un vrai son à chaque instrument : basse, 808 et log drum séparés, plus de « percussion » vague.
3. Écrire la carte d'identité des 68 genres validés, sources rouvertes : trap et Memphis faites, les 66 autres
   (`crates/tresi-rhythm/tests/sans_carte.txt`) avant la migration de leur famille.
4. Élargir le moteur unique, qui ne connaît que la trap et ses cousines, et lui apprendre les mesures autres que 4/4. Le 6/8
   d'abord : le chaabi, le khaleeji et les corridos l'imitent aujourd'hui en 4/4 (demandé le 2027-01-02).
5. Migrer famille par famille : contrôles, second lecteur, écoute de l'utilisateur, puis suppression de l'ancien code.
6. Supprimer les anciens moteurs, puis seulement reprendre les genres en bêta et ceux pas commencés.
