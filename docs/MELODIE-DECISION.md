# Dossier de décision : le moteur de mélodie en Rust

État : **validé par l'utilisateur le 2026-12-23.** Le code suit l'ordre de travail de la section 8.

## 1. La décision en bref

- **On ne traduit pas le moteur de mélodie JavaScript ligne à ligne, et on ne repart pas de zéro.** On construit une
  architecture neuve en Rust et on y reprend le savoir du moteur actuel : les données de style, les règles écrites et
  les mesures.
- **Le moteur ne produit plus une mélodie : il produit une session.** Une session contient un groove commun, une piste
  d'harmonie, une batterie, une basse et des couches qui ont chacune un rôle. La batterie et la mélodie lisent le même
  groove : elles vont ensemble par construction.
- **La basse est partagée.** La batterie décide quand elle frappe, l'harmonie décide quelle note elle joue.
- **On commence par les genres dont la rythmique est finie** (drill, boom bap, trap), pas par les 136 styles.
- **Un genre n'est fini qu'après l'écoute de l'utilisateur**, comme pour le rythme. Tant qu'il ne l'est pas, le code et
  ce dépôt le disent.

## 2. Ce que fait le moteur JavaScript aujourd'hui

Mesuré sur le moteur 47 (projet web, `src/`), hors interface et hors rythmique :

| Partie | Fichiers | Lignes | Rôle |
| --- | --- | --- | --- |
| Chaîne de génération | 13 | 1 593 | lit les réglages, tire le style, la gamme, la suite d'accords, le tempo, puis appelle chaque couche |
| Générateurs | 6 | 2 950 | accords, basse, mélodie, contre-mélodie, humanisation |
| Composition | 11 | 1 523 | hook de deux mesures, appel et réponse, mi-vitesse, ornements, tensions |
| Théorie | 16 | 2 147 | gammes, accords, couleurs harmoniques, conduite des voix, rythmes d'accompagnement |
| Morceau | 5 | 1 458 | sections, arrangement, modulation, validation |
| MIDI | 12 | 1 103 | export, courbes de jeu (glissés, vibrato), import |
| Données | 46 | 5 529 | les fiches de style, les gammes, les suites d'accords, les profils de jeu |
| Contrôle qualité | 9 | 1 393 | 12 contrôles par boucle, score de musicalité, écoute à l'aveugle |

La chaîne, dans l'ordre : réglages, tirage du style et de l'humeur, plan harmonique, sections, puis pour chaque
section les accords, la basse, la mélodie et la contre-mélodie. Viennent ensuite l'humanisation, les contrôles, le tri
de plusieurs candidats (le meilleur score est gardé) et l'export MIDI avec le jeu de l'instrument.

## 3. Ce qui a de la valeur et que l'on reprend

1. **Les 136 fiches de style** : tempo, gammes, suites d'accords pondérées, couleur des accords, densité et contour de
   la mélodie, swing, profil de jeu. C'est le savoir le plus cher à refaire.
2. **La théorie** : 52 gammes et modes, le dictionnaire d'accords, la conduite des voix à mouvement minimal, les
   renversements, les appoggiatures. Ce sont des règles stables, connues en musique.
3. **Les idées de composition qui marchent** : le hook de deux mesures avec appel et réponse, la respiration à la fin
   des phrases, la mélodie à mi-vitesse en drill et en trap (moteur 41), le motif rapide de cloche en drill (moteur 43).
4. **Les mesures** : attaques par seconde, durée des notes, part de notes courtes et longues (rapport de ressenti du
   moteur 41), le score de musicalité et ses dimensions (hook, harmonie, groove, arc de phrase, conversation entre les
   couches).
5. **Le tri de candidats** : générer plusieurs propositions et garder la meilleure selon des mesures. C'est une bonne
   idée de produit, à garder.
6. **Le jeu des instruments** : glissés, notes tirées, vibrato, par profil de style, dans les données et pas dans le
   code.

On les reprend comme connaissance (valeurs, règles, mesures), réécrites en Rust propre. On ne garde pas leur code.

## 4. Ce qui est fragile et que l'on ne reproduit pas

1. **Des fonctions géantes** : 72 fonctions de plus de 40 lignes, dont 20 de plus de 100 (la composition du hook fait
   656 lignes, la chaîne de génération 373). Une règle de cette taille ne se teste pas seule.
2. **Un style éparpillé** : ajouter un style demande d'écrire dans environ 14 tables de fichiers différents (voir le
   guide d'ajout de style du projet web). Un oubli ne se voit pas.
3. **L'interface mêlée au moteur** : la chaîne de génération connaît les verrous, les variations, le mode Pro et les
   éditions de section. Le moteur doit recevoir une demande claire, pas l'état d'un écran.
4. **Quatre couches figées** : accords, basse, mélodie, contre-mélodie. Sans la basse, il reste trois couches, et le
   résultat sonne souvent vide.
5. **Deux moteurs qui ne se parlent pas** : la mélodie ne connaît pas la batterie, et la basse de la mélodie ne connaît
   pas la 808 de la rythmique. Une mélodie « trap » peut tomber à côté d'une vraie batterie de trap.
6. **Des nombres magiques** dans le code (poids, seuils) au lieu de données nommées et documentées.
7. **Des calculs à virgule** (`sin`, `exp`, `pow`) qui peuvent différer d'un système à l'autre au dernier bit. Le Rust
   utilise des fonctions mathématiques identiques sur toutes les plateformes (crate `libm`), sinon un même code de
   session ne redonnerait pas la même musique sur téléphone et sur ordinateur.

## 5. L'architecture cible

### 5.1 La session, modèle commun

Une session est ce que le DAW ouvre quand tu appuies sur play.

| Élément | Contenu | Qui le décide |
| --- | --- | --- |
| Demande | style, humeur, énergie, ambiance, point de départ (mélodie ou rythmique), accords à la main ou automatiques, graine | l'utilisateur |
| Groove | tempo, mesure, ressenti (normal ou mi-vitesse), swing, grille des appuis forts et faibles | le style |
| Harmonie | tonalité, gamme, suite d'accords placée dans le temps | le style ou l'utilisateur |
| Batterie | les coups de chaque pièce | `tresi-rhythm`, à partir du groove |
| Basse | les notes de la basse | quand : la batterie ; quelle note : l'harmonie |
| Couches | une liste de couches, chacune avec un rôle, un registre et ses notes | les compositeurs de rôle |

Partir de la mélodie ou de la rythmique ne change que l'ordre d'affichage et de réglage : les deux partent du même
groove, donc l'une va toujours avec l'autre.

### 5.2 Les rôles

| Rôle | Ce qu'il fait | Registre habituel | Densité habituelle |
| --- | --- | --- | --- |
| Mélodie principale | le hook, ce qu'on retient | aigu | moyenne |
| Accords | l'harmonie, joués ou tenus | médium | selon le style |
| Contre-mélodie | répond à la mélodie dans ses silences | médium aigu | faible, par endroits |
| Nappe | une texture tenue qui remplit l'espace | médium, large | très faible, notes longues |
| Arpège ou motif | un rebond régulier, répété | médium aigu | forte et régulière |
| Doublure | la mélodie principale à l'octave ou sur un autre son | aigu ou suraigu | celle de la mélodie |
| Basse | la fondamentale, sur les coups de la batterie | grave | celle du kick |

Le style dit quels rôles il utilise et avec quel poids. L'énergie et, plus tard, la section (intro, couplet, refrain)
allument ou éteignent des rôles. Chaque rôle a son registre : deux couches ne se marchent pas dessus.

Les valeurs de ce tableau sont des conventions de production, pas des mesures. Elles seront réglées à l'écoute, et
mesurées sur de vrais beats en MIDI si l'utilisateur en obtient plus tard.

### 5.3 Les crates

| Crate | Contenu | Dépend de |
| --- | --- | --- |
| `tresi-core` | existe : temps, hasard, MIDI, conversions | rien |
| `tresi-theory` | gammes, accords, intervalles, conduite des voix ; aucun hasard | `tresi-core` |
| `tresi-session` | le modèle commun : demande, groove, harmonie, couche, rôle, session | `tresi-core`, `tresi-theory` |
| `tresi-style` | les fiches de style, une fiche par style dans un seul endroit, vérifiées par des tests | `tresi-core`, `tresi-rhythm`, `tresi-session` |
| `tresi-harmony` | choisir et placer la suite d'accords, ses couleurs, ses renversements | `tresi-session`, `tresi-style` |
| `tresi-rhythm` | existe : la batterie ; lira le groove de la session | `tresi-core` |
| `tresi-melody` | les compositeurs de rôle (un module par rôle) et la basse partagée | `tresi-session`, `tresi-style` |
| `tresi-checks` | les mesures musicales et les règles, utilisées par les tests et par le tri de candidats | `tresi-session` |

Plus tard, à part : `tresi-arrange` (intro, couplet, refrain), le son, le DAW, la liaison mobile.

### 5.4 Les règles de code

Les mêmes que pour le rythme, sans exception :
- fonctions de 40 lignes au plus et fichiers de 250 lignes au plus, vérifiés par `tresi-guard` ;
- clippy strict, aucun `unsafe`, conversions vérifiées ;
- aucune lecture de JavaScript ;
- chaque compositeur de rôle est une fonction pure : même session et même graine, mêmes notes ;
- chaque valeur de réglage a un nom et vit dans une fiche ou une table de données, jamais en dur dans une fonction.

## 6. Les trois questions de l'utilisateur

- **Faut-il garder la basse dans la mélodie ?** Non : une seule basse, partagée. Le moteur de mélodie ne fait plus sa
  propre basse. La 808 de la rythmique prend ses notes dans les accords, donc elle ne se cogne plus contre eux.
- **Trois couches sonnent vide.** Le remède n'est pas d'ajouter des notes partout. Il passe par des rôles qui
  remplissent sans encombrer (nappe, arpège, doublure), des registres séparés, et plus tard le son lui-même
  (réverbération, pad, un instrument qui résonne).
- **Un genre écrit sur une mélodie trompe.** Le genre n'est plus une étiquette posée sur la mélodie : c'est le réglage
  de la session entière, groove compris. Un test vérifie que la mélodie s'appuie sur les temps forts du groove.

## 7. Comment on prouve que c'est mieux

1. **Des règles musicales, testées sur des milliers de sessions** : la basse joue une note de l'accord en cours ; la
   mélodie reste dans la gamme sauf ornement voulu ; les registres ne se chevauchent pas ; chaque rôle reste dans sa
   densité ; en mi-vitesse, les appuis tombent sur la pulsation lente ; le hook revient.
2. **Des mesures comparées au moteur JavaScript, style par style** : attaques par seconde, durée des notes, score de
   musicalité. On exporte une fois les mesures du moteur gelé en données (le seul pont, comme pour le rythme). Le
   nouveau moteur doit faire au moins aussi bien sur chaque mesure, ou expliquer par écrit pourquoi un écart est voulu.
3. **L'écoute à l'aveugle** : l'utilisateur écoute des paires (ancien et nouveau) sans savoir lequel est lequel. Un
   genre passe à « fini » sur son verdict, noté avec sa date.
4. **Le déterminisme** : un même code de session redonne la même musique, sur toutes les plateformes. Un test le
   vérifie.

## 8. L'ordre de travail

Chaque étape finit par des tests verts, un commit, et un point avec l'utilisateur.

1. Valider ce dossier.
2. `tresi-theory` : gammes, accords, conduite des voix, avec leurs tests. **Fait le 2026-12-23** : 52 gammes, 139
   qualités d'accord (le même dictionnaire que le moteur 47), accords sur un degré, conduite des voix en entiers.
3. `tresi-session` et le groove ; `tresi-rhythm` lit le groove (ses sorties de référence ne changent pas). **Fait le
   2026-12-23** : le groove (tempo, mesure, ressenti, swing, appuis), l'harmonie, les couches et leurs rôles, la
   demande ; le swing du boom bap et la longueur de chaque boucle viennent du groove, et un test vérifie que le clap
   ou la caisse claire tombe sur chaque contretemps fort du groove.
4. `tresi-style` : les fiches de drill, boom bap et trap. **Fait le 2026-12-23** : une fiche par style, en un seul
   fichier ; chaque valeur dit si elle est mesurée (ressenti de la mélodie, accords tenus de la trap) ou une convention
   à régler à l'écoute (rôles des couches) ; un test vérifie que chaque fiche dit le même groove que sa rythmique.
5. `tresi-harmony` : la suite d'accords de ces trois genres. **Fait le 2026-12-23** : tonalité, suite tirée et
   penchée par l'ambiance, un accord par mesure de mélodie (deux mesures de batterie en mi-vitesse), gamme de la
   mélodie qui contient les notes des accords ; accords écrits joués tels quels. **Constat à juger à l'écoute** : avec
   les suites actuelles, la mélodie de la drill n'est jamais en phrygien ni en mineur harmonique (aucune suite ne
   contient leur second degré abaissé ou leur septième haussée) ; pour les entendre, la fiche devra recevoir des
   suites écrites dans ces gammes.
6. La basse partagée, d'abord en trap (808 tenue et glissée, sur les accords).
   **Fait le 2026-12-23** (`tresi-melody::bass`) : la 808 garde le rythme, les durées, la force et les glissés
   validés à l'écoute ; chaque coup prend la note de l'accord qui sonne la plus proche de sa figure, et un glissé ne
   dépasse jamais une octave. Vérifié pour les trois genres. **À juger à l'écoute** : le grave descend jusqu'au fa#0
   (la figure de la rythmique, deux octaves sous l'échantillon) ; l'octave exacte dépendra des sons du DAW.
7. La mélodie principale de ces trois genres, puis l'écoute. **Écrite le 2026-12-23** (`tresi-melody::lead`) :
   accroche, réponse, retour et conclusion selon la forme tirée dans la fiche ; grille mi-vitesse en drill et en trap ;
   appuis sur les notes de l'accord, pas dans la gamme, aucune note tenue qui frotte. Le ressenti mesuré colle aux
   fiches à Énergie 50 (drill : 1,27 attaque par seconde pour 1,24 mesurée, 36 % de notes courtes pour 37 ; boom
   bap : 1,61 pour 1,58). Écart connu : moins de notes de deux temps que mesuré (1 % au lieu de 3 à 6 %).
   **L'écoute reste à faire** : `cargo run --release -p tresi-ecoute -- ecoute 6` écrit 18 boucles complètes ; les
   fiches restent « non finies » tant que l'utilisateur ne les a pas validées.
8. Les autres rôles (contre-mélodie, nappe, arpège, doublure), puis l'écoute. **Écrits le 2026-12-23** : les accords
   du style (voix, septième ou neuvième prise dans la gamme, quinte omise, deux notes ; tenus en trap, rejoués sur un
   motif d'une mesure en drill et en boom bap), la contre-mélodie qui répond dans les silences sous la mélodie, la
   nappe tenue, l'arpège en croches, la doublure à l'octave. Chaque couche joue selon sa présence dans la fiche,
   deux fois moins au calme et une fois et demie à fond. **Retour d'écoute de l'étape 7** : rythmique et mélodie
   aimées, mélodie « bien mais basique », mélodie plus forte que la batterie (à régler au mixage du DAW).
9. Le jeu de l'instrument (glissés, vibrato) et le tri de candidats. **Écrits le 2026-12-23** : `tresi-checks` note
   une mélodie de 0 à 1 sur six dimensions ; la mélodie est écrite 8 fois et la mieux notée est gardée (note moyenne
   de 0,73 à 0,85, aucune dimension ne recule). Le jeu (glissé, scoop, vibrato) est dans la fiche de chaque style et
   devient du pitch bend ; drill, trap et boom bap gardent une mélodie droite (profil « dry » du moteur 47), et les
   glissés de la 808 sont enfin écrits dans les fichiers d'écoute (amplitude de 12 demi-tons). Avant, une vérification
   de la gamme : la mélodie sur un accord emprunté prend sa note altérée, la contre-mélodie ne frotte plus. **Retour
   d'écoute de l'étape 8** : « mid, une production lambda », mais un beat complet se génère.
10. Les autres styles, famille par famille, chacun fini à l'écoute. **Commencée le 2026-12-23 par la rage** : c'est
   le seul autre style dont la rythmique est déjà en Rust (pas finie). Sa fiche reprend le profil plugg / rage du
   moteur 47 et le ressenti mesuré au moteur 41 (1,27 attaque par seconde, 20 % de notes longues). Elle a révélé un
   défaut commun : la mélodie ne tenait jamais deux temps (le plafond de tenue et le relâchement de 75 % l'en
   empêchaient). Les notes longues jouent maintenant à la part du style, et le test du ressenti vérifie aussi qu'il
   n'en manque pas. Les autres styles attendent leur rythmique en Rust.

## 9. Ce qui reste ouvert

- **Les reprises et la suite d'accords** (2026-12-24) : mesurées sur 127 vraies mélodies de trap et de UK drill
  (`docs/mesures/MELODIES-REPRISES.md`). La mélodie reprend maintenant sa figure comme elles, et la suite d'accords
  revient toutes les quatre mesures le plus souvent ; à juger à l'écoute.

- **Le lead de synthé de la rage** (écoute du 2026-12-24) : comparée aux type beats de rage, notre rage n'a
  qu'une différence, la mélodie de synthé ; la rythmique tient. C'est un cas à servir dans le chantier de la mélodie.

- **Les familles et les sous-genres** (décidé le 2026-12-24) : un style appartient à une famille (drill, boom bap,
  trap) ; chaque sous-genre a sa propre fiche. La drill d'avant est devenue la UK drill, sans rien changer à ce
  qu'elle joue. Un sous-genre ne naît que d'une source sûre : le kit JayStacksBeats donne 59 grooves de UK drill et 8
  de NY drill reconnus par leur titre (`docs/mesures/JAYSTACKS.md`), trop peu pour une NY drill, dont la batterie
  diffère d'ailleurs peu (un peu plus de triolets au charleston, quelques coups de snare doux). Ses 331 fichiers
  « drill » sans titre ne servent qu'au contrôle.

- **Les anciens codes de boucle** : le nouveau moteur ne rejouera pas les boucles du moteur 47. Le projet web garde son
  moteur JavaScript pour elles ; les codes du nouveau moteur auront leur propre version.
- **Le son** : une partie du vide se règle avec le son, pas avec les notes. C'est le chantier du DAW, pas de ce moteur.
- **Des beats réels en MIDI** : aucun pour l'instant. Les tableaux de rôles partent de conventions, à confirmer à
  l'écoute.
