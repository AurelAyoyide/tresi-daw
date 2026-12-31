# Le phonk brésilien et le drift phonk, version 2 (PAS FINIS, 2026-12-31)

Fichier `crates/tresi-rhythm/src/world/data/phonk2.rs`, un modèle par morceau (`world/model.rs`), même méthode que
le funk brésilien (`FUNK-BRESILIEN.md`) : le son de la page YouTube enregistré (tm3.js), l'énergie en trois bandes
(grave sous 100 Hz, médium vers 1,8 kHz, aigu au-dessus de 7 kHz) repliée sur 32 pas ; le tempo est celui où le
repli sur une mesure est le plus net (« netteté » : 1 = flou, plus de 2 = net). La version 1 (`trapvar.rs`) venait
de moyennes de kits ; elle reste en `-1-`.

| Style | Code | Tempo | Ce que disent les sources |
| --- | --- | --- | --- |
| Phonk brésilien (montagem, São Paulo) | `brphonk-2-…` | 110 à 142 (130) | grave sur chaque temps (+ un 3) ou grosse 808 sur le 1 ; cloche en clave 0, 3, 6, 10 (+ 12 ou 14), sinon sur les croches ; peu de clap |
| Drift phonk | `driftphonk-2-…` | 105 à 132 (118) | kick sur 0 (+ 6, 8 ou 14) ; clap sur 4 et 12 ; cloche sur les croches |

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

- Phonk brésilien : **80 sur 100**. Tempo sûr (130 dans six morceaux sur neuf), clave de la cloche dans cinq ; mais
  les grilles viennent de morceaux mixés (voix, 808 saturée qui couvre le grave), aucun tuto ne montre une grille, le
  clap séparé de la cloche est incertain. Hors batterie : voix découpées, sample « montagem ».
- Drift phonk : **65 sur 100**. Trois grilles nettes seulement, le versant « à la brésilienne » (drift funk) n'est
  pas mesuré (Scary Garry, Brodyaga Funk : grilles floues), la cloche en triolets n'est pas encore rendue (le moteur
  joue des croches droites).
- Règle : pas d'écoute sous 85. Les deux restent **BÊTA** (**PAS FINIS**).
