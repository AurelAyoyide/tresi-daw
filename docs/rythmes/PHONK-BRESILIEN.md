# Le phonk brésilien (version 3, VALIDÉ le 2026-12-31) et le drift phonk (version 2, PAS FINI)

**Le drift phonk a été repris le 2027-01-02 dans `DRIFT-PHONK.md` : ce qui suit sur lui (kick, triolets, 105 à 132 BPM)
est dépassé, gardé pour l'histoire de la version 2.**

Fichier `crates/tresi-rhythm/src/world/data/phonk2.rs`, un modèle par morceau (`world/model.rs`), même méthode que
le funk brésilien (`FUNK-BRESILIEN.md`) : le son de la page YouTube enregistré (tm3.js), l'énergie en trois bandes
(grave sous 100 Hz, médium vers 1,8 kHz, aigu au-dessus de 7 kHz) repliée sur 32 pas ; le tempo est celui où le
repli sur une mesure est le plus net (« netteté » : 1 = flou, plus de 2 = net). La version 1 (`trapvar.rs`) venait
de moyennes de kits ; elle reste en `-1-`.

| Style | Code | Tempo | Ce que disent les sources |
| --- | --- | --- | --- |
| Phonk brésilien (montagem, São Paulo) | `brphonk-3-…` | 110 à 142 (130) | grave sur chaque temps (+ un 3) ou grosse 808 sur le 1 ; cloche en clave 0, 3, 6, 10 (+ 12 ou 14), sinon sur les croches ; peu de clap |
| Drift phonk | `driftphonk-2-…` | 105 à 132 (118) | kick sur 0 (+ 6, 8 ou 14) ; clap sur 4 et 12 ; cloche sur les croches |

## Phonk brésilien, version 6 : au moteur unique (à écouter)

`brphonk-6` : les ingrédients de la version 5. Le clap reste absent de deux boucles sur trois, du début à la fin de la boucle. La 5
reste validée et jouée par défaut.

## Phonk brésilien : les modèles

| Modèle | Source (vues) | Tempo mesuré (netteté) | Grille |
| --- | --- | --- | --- |
| `XONADA` (fiche de la version) | MXZI, Dj Samir, DJ Javi26 « Montagem Xonada » `JjPtDl6EJ3o` (155 M) | 130,02 (3,0) | grave 0, 3, 4, 8, 12 ; cloche 0, 3, 6, 10, 14 doux |
| `TOMADA` | MXZI « Montagem Tomada » `EYaP4h6njtI` (21 M) | 130,00 (2,1) | 808 sur le 1, graves doux 4 et 9 ; cloche 2, 6, 10 + croches ; frappe médium 10 |
| `BAILAO` | « Montagem Bailão » `B9KFb_fmvV8` (128 M) | 130,04 (2,7) | grave sur les temps, croches douces ; cloche 0, 2, 4, 8 / 0, 2, 4, 6 |
| `MYSTERIOUS` | LXNGVX « Montagem Mysterious Game » `dJM5DN1mMls` (10 M) | 130,06 (1,8) | grave sur les temps + 3 ; cloche sur les temps, doublée juste après |
| `COMA` | Andromeda « Montagem Coma » `Sfv6OmOB1W4` (69 M) | 120,02 (1,9) | 808 sur le 1 ; cloche 0, 3, 6, 10, 12, 14 |
| `LOUCA` | Dj Samir, Rodrecci « Louca Encubada » `NWnFhu0JbU0` (74 M) | 130,02 (3,5) | grave fort sur 1, doux sur les temps et 14 ; cloche sur les croches + 5, 13 |
| `BOUNCE` | Ariis « Funk do Bounce » `kWW-jZ6H_LE` (56 M) | 124,02 (2,5) | grave sur chaque temps ; cloche 0, 3, 6, 10 + 2, 8, 14 |
| `ALQUIMIA` | « Montagem Alquimia » `zHm8GFK0m-E` (44 M) | 110,04 (2,0) | grave sur chaque temps ; cloche 0, 3, 6 / 3, 6, 10, 12 |
| `LUA` | Dj Samir, Dj Zarek… « Lua na Praça » `iLfVnU23E34` (32 M) | 131,96 (2,2) | 808 toutes les deux mesures ; cloche 0, 10, 12 / 0, 3, 6, 8, 10, 12 |

Tutos regardés (≥ 30 k vues) : « [FLP] How to make a song like MXZI – Montagem Tomada » `KRMK6q-xIlI` (439 k, projet à
130), N1KO « How to Make Montagem Alquimia » `HMZWygADd9s` (161 k, projet à 130 : le clip mesure 110, à vérifier),
Memphy « How to Brazilian Phonk in 3 minutes » `WE5_oICtZL8` (470 k). Les trois posent la batterie en boucles audio :
aucune grille lisible à l'image ; ils confirment le tempo de 130 et la structure (sample de voix, 808 saturée).

Écarté : « Brazilian Dança Phonk » `D27Cvj1h_qk` (92 M, grille floue, tempo 126 incertain).

## Phonk brésilien, version 3 : une batterie seule et deux confirmations

Fichier `crates/tresi-rhythm/src/world/data/phonk3.rs` : les neuf modèles de la version 2, plus `KIT`.

| Modèle | Source (vues) | Tempo mesuré (netteté) | Grille |
| --- | --- | --- | --- |
| `KIT` | démo « [FREE] Brazil Phonk Drum Kit » `W3R2ZCZjW1E` (263 k), batterie seule | 125,00 (5,0) | grave 0, 5, 7 (+ 2, 8) puis 5 (+ 0, 6) ; clap 2 et 12 ; cloche 2, 9, 12 (+ 0, 6, 14) |

Confirmations (pas de modèle) :
- « Montagem Xonada Drum Cover » `iTb2-JuMC8w` (batteur, 4,5 k) : 130,06, le grave sur chaque temps, comme le
  morceau ; ses frappes aiguës sont à lui (2, 4, 11, 14), pas celles du disque.
- Tuto « How to make phonk like Montagem Fearless » `fTojwPZdVaA` (298 k), 2:46 : la basse joue une note sur chaque
  temps (D, D, F, F, A#, A#, A, A), le grave « sur chaque temps » des mesures.

Écartées : démos « Brazilian Funk Drum Kit » `MTgKQFKc-OY` et « Forest Drum Kit » `VPlbRQ3VABc` (plusieurs boucles
qui changent : tempo flou). Le tuto court « Montagem Tomada » `RT3_45EqboU` (145 k) pose des samples.

## Drift phonk : les modèles

| Modèle | Source (vues) | Tempo mesuré (netteté) | Grille |
| --- | --- | --- | --- |
| `MURDER` (fiche de la version) | Kordhell « Murder in My Mind » `w-sQRS-Lc9k` (244 M) | 120,02 (2,0) ; 160 = écho des triolets | kick 0, 6, 14 ; clap 4, 12 ; cloche 2, 4, 6, 10, 12, 14 |
| `LIVE` | Kordhell « Live Another Day » `7pmUQJ5KAlU` (70 M) | 115,00 (3,0) ; 153 = écho | kick sur chaque temps puis 0 (+ 6, 10) ; clap 4, 12 ; cloche 0, 2, 6, 8, 10, 14 |
| `RAPTURE` | Interworld « Rapture » `i5zR6toPVQ8` (60 M) | 105,02 (4,1) ; 140 = écho | kick 0, 8 (+ 5, 13) ; clap 4, 12 ; cloche 2, 6, 10, 14 (+ 4, 12) |

Tempo seul (grille floue) : Hensonn « Sahara » `pIZ0QRWK0zg` (120 M) 115 ; « Brodyaga Funk » `HMdY9CYBrIU` (51 M) 130 ;
Kordhell « Killers from the Northside » `DK6IRG4CAbw` (132 M) 128 ? ; Interworld « Metamorphosis » `317RHaFF7Xk`
(121 M) 117 ?. Écartés : DVRST « Close Eyes » `ao4RCon11eY`, Playamane « Midnight » `iBv6kB7WxYg`, « Money Rain »
`dqEnqfsko08`, Kaito Shoma « Scary Garry » `MSx4-V0RqW4` (grilles brouillées).

Tutos : J. Rent « How To Drift Phonk » `7MHmQ7nTO3A` (83 k ; piano roll à 5:15 : un coup de « chime » sur le 4 de
chaque mesure, un roulement sur le 12, pas assez net pour un modèle), Kaito Shoma « How to make real drift phonk »
`XBjS0d8TkVs` (41 k, « drift funk » ; batterie en boucles audio).

**Piège du drift phonk** : la cloche joue souvent en triolets ; le repli sur 16 pas donne alors deux tempos à 4/3
l'un de l'autre (120 / 160, 115 / 153, 105 / 140). Le bon est celui où la grille tombe sur les croches.

## Limites et ma note technique

- Phonk brésilien : **85 sur 100** (version 3 ; 80 pour la version 2). Tempo sûr (130 dans six morceaux sur neuf,
  confirmé par trois tutos et une reprise à la batterie), grave sur chaque temps (mesures, reprise, tuto Fearless),
  clave de la cloche dans cinq morceaux, une batterie seule très nette. Reste incertain : le clap séparé de la cloche
  dans les morceaux mixés. Hors batterie : voix découpées, sample « montagem ».
- Drift phonk : **65 sur 100**. Trois grilles nettes seulement, le versant « à la brésilienne » (drift funk) n'est
  pas mesuré (Scary Garry, Brodyaga Funk : grilles floues). Remesurés en grille de triolets (2026-12-31) : « Sahara »
  et « Close Eyes » restent flous. Le moteur pourrait jouer une cloche en triolets (pas 0, 1, 3 de chaque temps,
  `push` [0, 33, 0, −33]) mais aucune source nette ne la montre encore.
- Règle : pas d'écoute sous 85. Le drift phonk reste **BÊTA** (**PAS FINI**).

## Écoute du 2026-12-31

- Phonk brésilien (`brphonk-3`) : **validé** sur les mesures ; l'utilisateur a écouté les trois boucles et suivi mon
  avis (note 85, seul doute : le clap séparé de la cloche).
- Drift phonk (`driftphonk-2`) : **pas validé**, reste PAS FINI. À l'oreille, la boucle 01 (`driftphonk-2-1000-118-30-0`)
  « a des airs de West Coast » : kick qui rebondit à 118, clap sur 2 et 4, sans la cloche en triolets ni la 808
  saturée qui font le drift. À reprendre : sources de drift funk nettes, cloche en triolets (`push` [0, 33, 0, −33]),
  808 plus présente.

## Phonk brésilien, version 5 (validée le 2027-01-02)

`brphonk-5` : les graves et les cloches des dix modèles, avec une forme (`FORME.md`). Le clap à part reste rare. La version 4
reste validée.
