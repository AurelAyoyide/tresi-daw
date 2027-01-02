# Le funk brésilien (funk carioca, funk 150 et mandelão VALIDÉS le 2026-12-30 ; brega funk VALIDÉ le 2026-12-31)

Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/brasil.rs`.

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Funk carioca (tamborzão) | `funkcarioca-1-…` | 125 à 136 (130) | kick 1, avant du 2, 3, avant du 4 ; clap entre (3, 10, 12) ; toms |
| Funk 150 | `funkcent-1-…` | 145 à 155 (150) | le tamborzão accéléré, plus sec |
| Mandelão, automotivo | `mandelao-1-…` | 125 à 140 (130) | kick en tresillo appuyé, cloche en clave, 808 qui glisse |
| Brega funk | `bregafunk-2-…` | 160 à 188 (170) | kick 0 et 8, caisse « 6 et 12 » ou « 4 et 8 », sur les croches (Recife) |

## Brega funk, version 5 : au moteur unique (à écouter)

`bregafunk-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Mandelão, version 5 : au moteur unique (à écouter)

`mandelao-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Funk 150, version 5 : au moteur unique (à écouter)

`funkcent-5` : les ingrédients de la version 4, tirés à part comme avant. La 4 reste validée et jouée par défaut.

## Funk carioca, version 4 : au moteur unique (à écouter)

`funkcarioca-4` : les ingrédients de la version 3, tirés à part comme avant. La 3 reste validée et jouée par défaut.

## Sources

- musicproductionwiki, « How to make Brazilian funk » : cellule de kick et clap tirée du surdo, sub saturé, 125 à 135.
- Wikipedia, « Funk carioca » : Voltmix, puis tamborzão (DJ Luciano Oliveira, vers 1998).
- Melodigging, « Tamborzão ».
- Le phonk brésilien local mesuré (cloche 0, 3, 6, 10, 12).

**Reste à faire** : l'écoute ; aucune transcription exacte du tamborzão trouvée, à confirmer à l'oreille.

Recherche du 2026-12-26 : aucune source ne donne le tamborzão pas par pas (musicproductionwiki le montre seulement
en image) ; la fiche ne change pas.

## Le funk relevé dans un guide vidéo (2026-12-26)

**PMM (avec WAY 2), « O Guia Definitivo dos Beats de Funk »** (63 k vues, kit « Funk Archives ») : le funk classique
est à **130 BPM** (150 pour certains styles, 80 à 85 pour le rasteiro de São Paulo, jusqu'à 170-180 pour d'autres).
Le rythme de base : « une marque initiale grave, deux au contretemps plus aiguës, et une marque sur le 4e temps,
aiguë aussi ». Dans sa grille FL Studio : grave sur le pas 0 (et 10 en variante), aigu sur 3, 6 et 12. Il ajoute que
la plupart des producteurs **avancent légèrement les deux premiers aigus** (« microritmos ») pour un jeu plus
naturel, sauf dans le tambor classique de Rio et le rasteiro, plus carrés ; et que l'automotivo met le kick sur
chaque temps. <https://www.youtube.com/watch?v=X17tuYXbiP4>

Le tamborzão et le funk 150 prennent ce grave et cet aigu (avant : kick 0, 6, 8 ; clap 3, 10, 12). Le moteur ne sait
pas encore avancer un coup de quelques millisecondes : les « microritmos » restent à faire.

## Le funk 150 expliqué par PMM (2026-12-26)

**PMM, « COMO FAZER UM BEAT DE FUNK 150BPM (Estilo Medley da Gaiola) »** (748 k vues). D'après la transcription :
le funk se jouait à 130 BPM ou moins, puis Rio l'a accéléré à 150 ; la voix chante comme à la moitié du tempo (150
se sent comme 75). La batida est un échantillon (« beat bom », « tamborzão ») posé en clips, pas une grille de pas :
la vidéo ne donne donc aucune position à relever. Elle laisse souvent la voix seule, sans batterie, et répète la
dernière syllabe de la batida avec un delay pour les transitions. <https://www.youtube.com/watch?v=wgXAwg8kNSw>

Cela confirme le tempo de la fiche (145 à 155, défaut 150) et le tamborzão partagé avec le funk carioca. Les trous
où seule la voix reste relèvent de l'arrangement, pas du motif de deux mesures.

## Version 2 : la grille lue dans le son (2026-12-30)

Fichier `crates/tresi-rhythm/src/world/data/brasil2.rs`, un modèle par base ou morceau (`world/model.rs`). Méthode :
flux de la page YouTube enregistré à vitesse 2, daté à l'échantillon (`tm3.js`), énergie en trois bandes (grave sous
100 Hz, médium vers 1 800 Hz, aigu au-dessus de 7 kHz) repliée sur 32 pas. « Très net » = repli plus de 4 fois plus
pointu que le hasard. Les tempos 140,62 / 148,02 / 160,72 qui sortent partout sont des échos, écartés.

| Style | Modèle | Source | Vues | Tempo | Grille |
| --- | --- | --- | --- | --- | --- |
| `funkcarioca-2` | tamborzinho | base `gvNttM2eIsQ` | 1,46 M | 130,00 | grave 0, 10 ; frappes 3, 6, 12 (la cellule de PMM) |
| | seca | base `S0waggyiDpE` | 813 k | 130,00 | grave 0 ; frappes 3, 6, 12 |
| | tamborzão plein | base `fZNvDz4p2sQ` | 2 M | 128 | grave 0, 4, 10 ; frappes 3, 6, douces 4, 8, 10, 12, 14 |
| | raiz | base `yv9dXwWucc0` | 247 k | 130,00 | grave 0, 4, 6, 10 ; frappes 3, 6, douces 4, 8, 10, 12, 14 |
| | « Tá OK » (Dennis, Kevin O Chris) | instrumentale `LQhOgfUQSdA` | 200 M (clip) | 130,00 | tamborzão plein sous la 808 |
| `funkcent-2` | « Medley da Gaiola » (Kevin O Chris, Dennis DJ) | instrumentale `7xFW58YGz4Y` | 85 M (remix) | 152,02 | grave 0, 12 ; frappes 6, 12, douces 8, 10 |
| | Rei dos Beats | base `dxqd2Ye3SSM` | 84 k | 150,00 | frappes 0, 3, 6, 8, 10, 12 ; grave 0, 3, 8, 12 |
| | tamborzão puro RJ | base `c8KROlQ7h-0` | 37 k | 150,00 | frappes 0, 3, 6, 10, douces 8, 12, 14 ; grave 0, 4, 7, 12 |
| `mandelao-2` | DJ Miltim, beat mandelão | base `IlKLiRRw3yg` | 5,7 M | 130,00 | grave 0, 8 (+10, 12) ; frappes 3, 6, 10, 12 |
| | mandelão 2020-2021 | base `ksByu2ZbXjM` | 177 k | 132,00 | grave 0, 4, 10 ; frappe 12 ; coups 2, 6, 7, 8, 14 |
| | « Automotivo Bibi Fogosa » | instrumentale `MW2r0fwDfMI` | 3,9 M | 135,00 | kick sur chaque temps sous une basse saturée ; frappes 3, 6, 10 |
| | DJ Miltim, berimbau automotivo | base `TsWaVDoLTlk` | 345 k | 130,00 | kick sur chaque temps ; frappes 3, 6, 10 |
| | « Baile de Favela » (MC João) | instrumentale `jNqpMv5wBG8` | 370 k | 130,00 | grave 0 et levée 15 ; frappes 3, 6, 10, 12 |

Écartés : « Tubarão Te Amo » (`fkcXVt-pXkE`, 130 BPM mais grille brouillée), DJ Pedro Beat 150 (`8-rJKHKxKHY`, 150
BPM, le 1 introuvable), « Batida de funk » (`BVP2dwkq1xI`, tempo flou), une base 150 avec atabaque (`XN8xsk7rqy4`,
trop chargée).

Ce qui en sort :
- La cellule de PMM se retrouve partout : un grave sur le 1, des frappes sur 3, 6 et 12 (souvent aussi 10). À 150, le
  1 est pris au début de la figure « x..x..x » (deux bases sur trois le demandent ; la Gaiola l'a déjà).
- Le tamborzão « plein » ajoute des frappes douces sur 4, 8, 10, 14 : elles vont sur la piste Tom (carioca) ou Snare
  (funk 150).
- L'automotivo met bien le kick sur chaque temps (deux sources sur deux, comme le dit PMM) ; la version 1 (tresillo,
  cloche en clave) était fausse : aucune source ne montre de cloche en clave, la piste Cowbell se tait en version 2.
- Aucune charleston régulière nulle part : la piste Hat se tait.
- Des morceaux célèbres de Rio sont à 130 et non à 150 (« Tá OK ») ; la Gaiola est à 152.

**Limites connues** : les « microritmos » de PMM (les deux premières frappes un peu en avance, à São Paulo) ne sont
pas mesurés ni joués ; le timbre (un échantillon de tamborzão d'un seul tenant) est remplacé par des coups séparés
(kick, clap, tom) : le choix des sons reste au producteur. Phonk brésilien : pas encore repris ; brega funk : voir
plus bas.

## Validation (2026-12-30)

L'utilisateur a écouté la version 2 : « c'est ce que je voulais entendre », validée pour les trois styles. Pistes :
kick, clap (les frappes), tom ou snare (les frappes douces), percussion, 808. Rien d'oublié côté batterie d'après les
mesures (aucune charleston ni shaker régulier dans les 13 sources) ; ce qui reste hors batterie : voix découpées,
sirènes, berimbau et synthés de l'automotivo (arrangement et sons, plus tard).

## Brega funk, version 2 : la grille lue dans le son (2026-12-30)

Fichier `crates/tresi-rhythm/src/world/data/brega2.rs`, un modèle par source (`world/model.rs`), même méthode que
la version 2 du funk de Rio. La version 1 (kick en tresillo, snare 2 et 4, 160 BPM) venait de guides écrits : aucune
source ne la montre.

| Modèle | Source | Vues | Tempo | Grille (mesure de 16 pas) |
| --- | --- | --- | --- | --- |
| tuto | `MaxPlay`, « Como fazer brega funk pelo celular » `60Wbsiluk2s` (séquenceur lu à l'image) | 33 k | 170 | kick 0, 8 puis 0, 8, 10, 12, 14 ; caisse 6, 12 puis 0, 2, 8, 10 |
| batteur | boucle « Loop de brega funk » `YWPR--l_MSw` | 10,7 k | 87 = 174, très net | kick 0, 8, 12 ; caisse 6, 12 |
| « Tome Empurradão » (Shevchenko e Elloco) | instrumentale officielle `9aBWrwmdb9Y` | 21 M (clip), 122 k | 170 | kick 0, 8 (+4) ; caisse 6, 12 doublée dans l'aigu |
| diferenciado | base `d-mQmvZzG90` | 723 k | 170,00, très net | kick 0, 8 (+4, 6, 12) ; caisse 6, 12 (+4, 14) |
| beat | base `JOPOJogebT4` | 83 k | 170,00 | kick 0, 8 (+12) ; caisse 6, 12 (+0) |
| « Me Separei » (Shevchenko e Elloco) | clip `jhN8fgmJ7fU` | 33 M | 187 | kick 0, 8 ; caisse 6, 12 puis 2, 6, 8, 12 |
| batida | batterie seule « Só batida bregafunk » `brgVrMlgoXM` | 68 k | 170 | kick 0, 8 (+14) ; caisse 4, 8, 14 ; un coup aigu sur 0 |
| « Tome na Pepeka » (MC Lucy, Biel Xcamoso, Shevchenko e Elloco) | audio `VXJMq-eBrOY` | 71 M (clip) | 170,00 | kick 0, 8 (+14) ; caisse 4, 8, 10 puis 4, 8, 12 |
| « Envolvimento » (MC Loma e as Gêmeas Lacração) | audio `DSoQFuUd0Qk` | 305 M (clip) | 165 | kick 0, 8 ; caisse 4, 12 (+2, 14) |

Écartés (tempo flou, grille brouillée) : « Bota Bota » (`uRfFUCmY770`, 190 ?), « Surtada » remix (`vhPhZbO7OXE`,
154 ?). Second tuto (« Comment créer du funk brésilien comme Brega do Love », 32 k) : pas lu.

Ce qui en sort :
- Le tempo : 170 dans six sources sur neuf (165 à 187 en tout) ; le tuto annonce « 150-170 » et règle 170. Toutes les
  frappes tombent sur les croches : le brega funk se sent comme un 85 BPM.
- Le kick sur 0 et 8 (les temps du 85) partout, avec une montée 10-12-14 ou un 14 en fin de cellule.
- La caisse en deux familles : « 6 et 12 » (six sources, dont le tuto et la boucle de batteur) et « 4 et 8 » (trois
  sources, dont la batterie seule). À 85 BPM, « 6 et 12 » donne 3 et 6 : la cellule de PMM du funk de Rio.
- Aucune charleston régulière : la bande aiguë suit la caisse ; la piste Hat ne joue que dans le modèle « batida ».
- Les chiffres des grilles sont des chances de jouer (100 = toujours), pas des forces.

**Limites connues** : le « chicote » (fouet) et les voix découpées, très présents dans le genre, ne sont pas des
pistes de la version 1 (hors batterie) ; le second tuto n'est pas lu. Ma note technique : 85.

## Validation du brega funk (2026-12-31)

L'utilisateur a écouté les trois boucles et validé : les boucles 01 (« Envolvimento ») et 02 (« Diferenciado »)
« vont bien » ; la 03 (boucle de batteur) « sonne un peu reggaeton ». C'est dans les sources : la cellule « kick 0 et
8, caisse 6 et 12 » à 170 est la cellule du dembow jouée deux fois plus vite (six sources sur neuf) ; le kick en plus
sur 12 de la boucle de batteur la renforce. Gardé tel quel.

## Funk 150, mandelão et brega funk, versions 4 (validés le 2027-01-02)

`funkcent-4`, `mandelao-4` et `bregafunk-4` : les ingrédients des modèles lus, avec une forme (`FORME.md`). La cellule du funk (la
frappe sur le 6) et le kick 0 et 8 du brega ne bougent jamais. Les versions 3 restent validées.
