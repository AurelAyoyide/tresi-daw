# Les recettes

Une recette dit au moteur : « fais ceci, et tu obtiens ce genre ». La batterie est assemblée à chaque boucle, au lieu
de partir d'une fiche unique. Deux formes existent.

## Recette écrite (`world/recipe.rs`)

Chaque ingrédient a ses façons de faire et leurs poids, écrits dans la fiche (UK underground 4, `UK-UNDERGROUND.md` ; drift phonk 4 et
drift funk 1, `DRIFT-PHONK.md`).
C'est la forme à utiliser pour un nouveau style.

Validées à l'écoute le 2027-01-02 : `crunk-4`, `lofi-4`, `threestep-3`, `house-4`, `afrohouse-3`, `techhouse-4`,
`gqom-4`, `ukgarage-4`, `dnb-4` et `kompa-4`. Elles ont une forme (`FORME.md`) : des sections A, B, C au lieu des mêmes deux
mesures. Les versions 1 et 2 de chacun restent jouables avec leur code. Quinze styles déjà validés ont aussi
une nouvelle version avec une forme, validée le même jour : `memphis-4`, `pluggnb-4`, `swag-6`, `driftphonk-6`, `dancehallmcgregor-3`, `coupedecale-2`,
`phonk-4`, `brphonk-5`, `funkcent-4`, `mandelao-4`, `bregafunk-4`, `jerk-4`, `hyphy-4`, `neptunes-6`, `gfunk-3`.
Les sons permis par style sont dans `INSTRUMENTS.md`.

Piège appris avec elles : si aucune façon tirée n'a de coup non sûr (poids sous 99), les huit mesures se répètent à
l'identique et le contrôleur le refuse. Chaque combinaison doit garder au moins une petite variation.

## Recette tirée des modèles (`world/mix.rs`)

Pour les styles bâtis sur un modèle par source : chaque rôle vient d'un modèle tiré à part. Le clap et la caisse claire
restent ensemble, les deux charlestons aussi ; le kick apporte sa basse, son swing et le micro-placement. Rien n'est
inventé : tout vient des sources déjà lues du style ; seules les combinaisons sont nouvelles.

Les 18 versions ci-dessous passent les mêmes contrôles automatiques que les autres. **Validées à l'écoute les 2027-01-01 et 02 : Memphis
(`memphis-3`), phonk sombre (`phonk-3`), jerk (`jerk-3`), pluggnb (`pluggnb-3`), phonk brésilien (`brphonk-4`), Neptunes (`neptunes-5`), 2000s swag (`swag-4`), West Coast d'aujourd'hui (`westcoast-3`), West Coast club (`ratchet-3`), West Coast trap (`newwest-3`), R&B West Coast (`rnbwest-2`), jersey club (`jerseyclub-4`), jersey drill (`jerseydrill-4`), funk carioca (`funkcarioca-3`), funk 150 (`funkcent-3`), mandelão, automotivo (`mandelao-3`), brega funk (`bregafunk-3`), West Coast hyphy (`hyphy-3`).** La version d'avant de chacune reste jouable avec son code.

Le drift phonk (`driftphonk-3`, mélange de `driftphonk-2`), écouté le 2027-01-02, n'était pas bon : remplacé par une
recette écrite, `driftphonk-4`, et un style voisin, le drift funk (`driftfunk-1`), tous deux validés le 2027-01-02 (`DRIFT-PHONK.md`).

| Style | Recette | Version d'avant, validée |
| --- | --- | --- |
| jerk | `jerk-3` | `jerk-2` |
| pluggnb | `pluggnb-3` | `pluggnb-2` |
| phonk sombre | `phonk-3` | `phonk-2` |
| Memphis rap (années 90) | `memphis-3` | `memphis-2` |
| phonk brésilien | `brphonk-4` | `brphonk-3` |
| Neptunes (boom bap léger et futuriste des années 2000 : Clipse, Nelly, Jay-Z) | `neptunes-5` | `neptunes-4` |
| 2000s swag (son prodbycircus, Lil Tecca : stabs, shakers qui rebondissent, 90-110 BPM) | `swag-4` | `swag-3` |
| West Coast d'aujourd'hui (Shoreline Mafia, Fenix Flexin, Larry June) | `westcoast-3` | `westcoast-2` |
| West Coast club (ratchet) | `ratchet-3` | `ratchet-2` |
| West Coast trap (new west) | `newwest-3` | `newwest-2` |
| R&B West Coast | `rnbwest-2` | `rnbwest-1` |
| jersey club | `jerseyclub-4` | `jerseyclub-3` |
| jersey drill | `jerseydrill-4` | `jerseydrill-3` |
| funk carioca (tamborzão) | `funkcarioca-3` | `funkcarioca-2` |
| funk 150 | `funkcent-3` | `funkcent-2` |
| mandelão, automotivo | `mandelao-3` | `mandelao-2` |
| brega funk | `bregafunk-3` | `bregafunk-2` |
| West Coast hyphy (Bay Area) | `hyphy-3` | `hyphy-2` |

## Règles (apprises en corrigeant)

1. **Un nouveau style naît en recette** : des ingrédients avec leurs façons de faire et leurs poids. Les sources
   (tutos, MIDI, morceaux) nourrissent les ingrédients ; elles ne sont pas rejouées.
2. **Jamais un modèle entier par boucle** dans la version par défaut (`tests/recettes.rs` le vérifie ; ne pas affaiblir
   ce test), et jamais des mesures recopiées : le moteur ne sait plus en jouer.
3. **Avant de dire « validé » ou « terminé »**, se demander : « si je supprime les fichiers sources, le moteur
   sait-il encore faire ce genre ? » et « deux boucles de suite sont-elles vraiment différentes ? ». Mesurer la
   seconde (nombre de batteries différentes sur 1 000 graines, et zéro défaut du critique).
4. **Tout changement de son est une nouvelle version**, en bêta jusqu'à l'écoute ; la version validée ne bouge pas.
5. **Dans un mélange** : clap et caisse claire ensemble, les deux charlestons ensemble ; la basse, le swing et le
   micro-placement viennent de la source du kick (un retard venu d'ailleurs sort de la grille) ; retirer au sort
   s'il n'y a plus rien de variable (sinon les huit mesures se répètent).
6. Après un « oui » à l'écoute : poser `validated_on` et `missing` dans la fiche, ajouter
   le style, sa version et le jour à `docs/STYLES-VALIDES.txt` (l'utilisateur pose l'étiquette `oreille-ok` sur la PR), puis mettre à
   jour `CATALOGUE.md` et la page d'état (`cargo run -p tresi-ecoute -- etat`).
7. **Dire ce qui est vérifié et ce qui ne l'est pas.** Les contrôles automatiques ne remplacent pas l'oreille.
8. **Jamais une boucle plate** : un style en recette prend une forme (`form::SHAPED`, `FORME.md`).
9. **Chercher le tempo sans limite** (62 à 180 BPM) et le comparer à celui qu'affichent les tutos : une plage trop étroite
   a donné 112 au lieu de 84 pour le kompa (piège des 4/3).
