# Le jerk récent (validé le 2026-12-31)

Fiche de la version 2 (2026-12-31), dans `crates/tresi-rhythm/src/world/data/jerk2.rs`. La version 1
(`trapvar.rs`, moyennes de kits) reste pour les anciens codes. Références choisies par l'utilisateur : LEGION
« JERK », JayStacks « HOODTRAP JERK », l'album « Rebel » d'EsDeeKid.

## Jerk, version 5 : au moteur unique (à écouter)

`jerk-5` : les ingrédients de la version 4, tirés à part comme avant. Le tambourin et le tom, qui partageaient la piste `perc`, ont
chacun la leur. Chaque boucle finit maintenant par un remplissage de caisse claire ou un petit changement. La 4 reste validée et jouée
par défaut.

## Ce que les sources disent ensemble

- La caisse claire tient la signature, sur deux mesures : 0, 6, 12 puis 2, 4, 10 (ou 4, 10).
- Un clap sur le 3 de chaque mesure, ou sur chaque temps.
- Le grave est seul (la 808 sert de kick) : sur le 1, parfois le 4, puis sur le 2 de la mesure suivante.
- Souvent aucune charleston.
- Tempo : surtout 150 BPM (MIDI de LEGION 130 à 152, tuto 150, instrumentales mesurées autour de 149 à 152).

La version 1 n'avait ni clap ni cette figure nette : ses moyennes mélangeaient la basse et la caisse claire.

## Les modèles

| Modèle | Source | Caisse claire | Clap | Grave | Autres |
| --- | --- | --- | --- | --- | --- |
| 1 | LEGION « Jerk Snare », « Simple Jerk Bounce » (MIDI) | 0, 6, 12 / 2, 4, 10 | 3 | 0, 12 / 4 | |
| 2 | « Rebel » : « CALI MAN », « LV SANDALS » (MIDI) | 0, 6, 12 / 2, 4, 10 | 3 | 0 | tom sur le 1, parfois |
| 3 | Money Pack « HOODTRAP JERK » (MIDI) | la figure + 12, 14 | 3 | 0, 12 / 4 | |
| 4 | « Rebel » : « PHANTOM » (MIDI) | 0, 6, 12 / 4, 8, 10 | 3 | 0 / 4 | ouverte sur le 2 |
| 5 | Tuto SlipperyHaze `9A5phzdIe54` (grille lue) | 0, 6, 12 / 4, 10 | chaque temps | 0, 12 / 4 | tambourin |
| 6 | Tuto `vagqoJ-qAas` (grille lue) | 0, 6, 14 / 4, 10 | 3 | 0, 12 / 4 | charleston en croches |
| 7 | Tuto `4trPh3mBANo` (xaviersobased) | 0, 6, 12 / 2, 4, 10 | chaque temps | 0 / 4 | charleston rare |

## Limites

- Le grave des tutos est lu sur les kits et l'album : leurs pistes de 808 sont des notes longues.
- Les triolets de charleston de « PHANTOM » ne sont pas rendus.
- Le « ambient jerk » (vers 100 BPM) n'est pas traité.
- Les instrumentales mesurées dans le son donnent un tempo ambigu et aucune grille nette : elles n'ont servi qu'au
  tempo.

**Validé** à l'écoute par l'utilisateur le 2026-12-31. Reste hors batterie : arrangement et sons.

## Version 4 (validée le 2027-01-02)

`jerk-4` : les ingrédients des sept modèles, avec une forme (`FORME.md`). La figure de caisse claire garde 0 et 6, puis 4 et 10 ; la
charleston reste absente de six boucles sur dix. La version 3 reste validée.
