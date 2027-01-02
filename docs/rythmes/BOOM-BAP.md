# Rythmique : le moteur de boom bap (version 1)

> Document de conception repris du projet web Tresi le 2026-12-23. Les chemins `src/…` et `tests/…` y désignent
> l'ancien moteur JavaScript de ce projet, qui sert de référence ; ici, le style vit dans
> `crates/tresi-rhythm/src/styles/boombap/`.

Date : 20 décembre 2026. Page `rythme.html` (onglet Rythmique, style Boom bap), moteur `src/rhythm/boom-bap-rhythm.js`,
styles `src/rhythm/rhythm-styles.js`, export `src/rhythm/rhythm-midi.js`, lecture `src/rhythm/rhythm-audio.js`,
test `tests/rhythm/boom-bap-rhythm.test.mjs`.

## Boom bap, version 4 : au moteur unique (à écouter)

`boombap-4` : la même batterie que la version 2, relevée sur 2 000 boucles et jouée par le moteur commun, avec une histoire sur 8
mesures. Le shaker sort de la piste `perc` et prend son nom. Le swing est le même pour toutes les boucles (53, la médiane mesurée) : la
version 2 le tirait entre 51 et 58. La 2 reste validée et jouée par défaut.

## Ce que fait la page

- Le menu Style propose UK drill et Boom bap. Une boucle de boom bap fait 8 mesures (cellules de deux mesures A, B, A, B',
  comme la drill), en cinq pistes : kick, snare, charleston, shaker, basse. Chaque piste a son canal MIDI (1 à 5).
- Réglages : tempo 80 à 100 (90 par défaut), Énergie 0 à 100, tonalité de la basse.
- **Code du rythme**, par exemple `boombap-2-123456-90-50-0` : moteur, graine, tempo, énergie, tonalité. Même code,
  même boucle. Le champ du code accepte aussi les codes de drill : il change de style tout seul.
- Le swing est tiré par la graine, entre 51 et 58 % (voir plus bas). Il est écrit dans les notes : le MIDI exporté
  swingue déjà, il ne faut pas en remettre dans le logiciel.
- La 5e piste s'appelle Basse (Bass dans l'export), la 4e Shaker. Le son intégré de la basse est plus rond et plus
  court que celui de la 808, sans glissé.

## Combien d'éléments, et lesquels

Les guides de production décrivent les mêmes éléments ([Native Instruments](https://blog.native-instruments.com/what-is-boom-bap),
[Attack Magazine](https://www.attackmagazine.com/technique/beat-dissected/90s-boom-bap-hip-hop/),
[Beats To Rap On](https://beatstorapon.com/blog/how-to-make-a-boom-bap-beat/),
[RouteNote](https://create.routenote.com/blog/how-to-make-boom-bap-hip-hop/)) :

1. le **kick** (le « boom »), qui porte la variation ;
2. la **snare** sur le 2 et le 4 (le « bap »), avec des coups doux ;
3. la **charleston**, en croches, avec du swing, parfois une charleston ouverte ;
4. une **percussion** légère : shaker ou tambourin ;
5. une **basse** jazzy, souvent une contrebasse ou une basse samplée, pas une 808.

Cinq éléments, donc, comme les cinq pistes de la page.

## D'où viennent les règles

Un kit de boucles audio de boom bap (WAV, 80 à 97 BPM) se trouve dans `ref/` sur l'ordinateur de l'utilisateur. Sa
licence interdit de le **redistribuer** : `ref/` reste hors de git, et aucun motif n'est recopié. Le kit n'a pas de MIDI :
chaque boucle a été lue dans le zip sans l'extraire, coupée en trois bandes (grave pour le kick, médium pour la snare,
aigu pour la charleston), puis chaque coup a été placé sur la grille de doubles croches selon le tempo du nom du fichier.

- **99 boucles de batterie** (1 à 8 mesures) :
  - snare forte sur le 2 et le 4 dans **94 boucles sur 99** ;
  - kick sur le 1 (toujours), sur le 3 dans 8 mesures sur 10, puis le « et » du 3 (57 %), les pas 11, 1, 7, 2, 3, 9 (27 à 37 %) ;
  - coups doux de snare surtout aux pas 10, 6, 2, 7, 14, 15 (11 à 31 %), environ 1,5 par mesure. Les pas 0 et 8 sortaient
    aussi, mais c'est le kick qui déborde dans le médium : le moteur les laisse au kick ;
  - charleston : les croches presque partout, quelques doubles croches, surtout aux pas 7 et 15 ; 7 à 8 coups par mesure ;
  - **swing des croches** (retard de la croche entre deux temps) : médiane **53 %**, la moitié des boucles entre 51 et
    56 %, 9 sur 10 sous 60 %. Mesuré sur 90 boucles.
- **Boucles de percussion** : hors charlestons, surtout des **shakers** (12), puis claps (2), tambourin (1), rim (1),
  congas, bongos, toms et bruitages. Les 11 boucles de shaker mesurées jouent en doubles croches, appuyées sur les
  croches, environ 8,5 coups par mesure.
- **Basse** : le kit n'a pas de boucle de basse (une seule boucle de 808). La règle vient des guides : une ligne
  jazzy (fondamentale, quinte, septième, octave) qui part avec le kick.

## Les règles du moteur

| Piste | La règle |
| --- | --- |
| Kick | Sur le 1 de chaque cellule (et 3 fois sur 4 sur le 1 de la 2e mesure), 1 à 4 autres coups tirés selon les fréquences du kit. **Jamais sur la snare.** Deux kicks collés seulement avec de l'Énergie : le premier est un coup doux (le « ba-boom »). La cellule B change un kick de sa 2e mesure. |
| Snare | Le 2 et le 4 de chaque mesure, fort. Coups doux aux pas mesurés, jamais sur un kick. Avec de l'Énergie, un remplissage sur la fin de la dernière mesure. |
| Charleston | Les 8 croches, plus fortes sur les temps, quelques doubles croches selon l'Énergie. Une charleston ouverte une fois sur deux en fin de cellule ; la dernière change parfois (enlevée ou ouverte). |
| Shaker | Une mesure type en doubles croches, appuyée sur les croches, avec une variante aux mesures 4 et 8. |
| Basse | Sur les kicks forts, tient jusqu'à la note suivante (une noire et demie au plus), fondamentale au début de chaque cellule, puis quinte, septième, octave, quarte ou tierce. Parfois une note d'approche un demi-ton sous la fondamentale avant le retour de la cellule. Pas de glissé. |
| Swing | Tiré par la graine entre 51 et 58 %. La croche entre deux temps arrive en retard ; les doubles croches entre les deux se placent au milieu. |

## Deuxième kit : Clark Audio (moteur boom bap 2, 2026-12-20)

Le kit « Clark Audio - Boom Bap Drum Kit » livré avec FL Studio : 11 boucles de batterie complètes (WAV, hors de git).
Deux sont écartées : la boucle 12 (trop de bruit dans le grave pour compter les kicks) et la boucle 13 (144 BPM, en
demi-temps). Restent 9 boucles, 34 mesures, lues par bandes de fréquences comme le premier kit.

- Snare forte sur le 2 et le 4 : comme le premier kit.
- Swing : les croches entre les temps arrivent environ 0,06 double croche en retard, soit 51 à 53 %, dans la plage
  du moteur (51 à 58 %) : rien à changer.
- Kick (part des mesures, seuil de force 0,5) : pas 0 100 %, pas 2 71 %, pas 8 53 %, pas 10 85 %, pas 6 29 %.
  La différence avec le premier kit : le kick sur le « et » du 1 (pas 2), le « boom-boom… bap », 71 % contre 30 %.

Le moteur 2 prend pour le kick la moyenne des deux kits, 2/3 pour Samplephonics (99 boucles) et 1/3 pour Clark Audio
(9 boucles d'un seul producteur) : à l'Énergie 50, le kick sur le pas 2 passe de 0,20 à 0,29 coup par mesure, sur
le pas 10 de 0,34 à 0,41. Les codes `boombap-1-…` rejouent exactement leur boucle d'origine (vérifié sur 900 boucles).

## Écoute

Validé à l'écoute par l'utilisateur sur beaucoup de boucles, boom bap 2 compris (confirmé le 2026-12-23). Les règles
sont aussi vérifiées par le test sur 900 boucles (snare, kick, charleston, basse, swing, plages par mesure).
