# Les drills hors du Royaume-Uni (PAS FINIES)

> **2026-12-27** : les quatre styles ont une version 2, refaite d'après des projets de producteurs lus sur YouTube.
> Relevés, mesures et traits mélodiques : `docs/rythmes/DRILL.md`, section « Les drills hors du Royaume-Uni,
> version 2 ». Ce document garde les mesures de kits de la version 1.

Moteur commun, fiches dans `crates/tresi-rhythm/src/world/data/drillvar.rs`. La UK drill garde son moteur (`drill`).

| Style | Code | Tempo | Ce qui le distingue |
| --- | --- | --- | --- |
| Drill de New York | `nydrill-1-…` | 138 à 152 (144) | mesuré : kick rare (le 1, puis le 3 de la 2e mesure dans 58 % des cellules), contre-snares sur 0, 3, 6, 11, 14, 808 tenue qui glisse |
| Sexy drill | `sexydrill-1-…` | 138 à 152 (145) | mesuré : snare sur le 3 puis sur le 4, contre-snare en bégaiement, charleston 0, 3, 6 |
| Drill de Chicago | `chicagodrill-1-…` | 124 à 145 (132) | 808 longue, snare sur le 3, roulements en triolets |
| Afro-drill (Asakaa) | `afrodrill-1-…` | 138 à 150 (144) | la drill de New York et des percussions afro (shaker, congas) |

## Sources

- Mesures locales (moyennes par pas, rien de recopié) : « HELLSCAPE DRILL » (21 MIDI), « LEGION DRILL » (6, 143 à
  151 BPM), « HELLSCAPE SEXY DRILL » (5).
- Red Bull Music Academy et Complex sur la drill de Chicago (Young Chop, Chief Keef, 2012).

**Reste à faire** : l'écoute ; la drill française, irlandaise, australienne… restent des réglages de la UK drill
(catalogue, ligne 23).

## Contrôle : SYFER DRILL MIDI PACK (2026-12-26)

926 MIDI de UK drill découpés par élément. Moyennes par pas (rien de recopié) :

- « Main Kicks » (57 fichiers, 88 cellules) : le 1 dans 64 %, l'avant du 2 dans 30 % ; 2e mesure : le 3 dans 47 %,
  le 4 dans 40 %. Même dessin que la drill de New York mesurée (kick rare, le 3 de la 2e mesure souvent).
- « Main Snares » (50) : le 3 dans la 1re mesure (55 %), le 4 dans la 2e (54 %), comme la sexy drill mesurée.
- « Rhythms/Snares » (85, les contre-snares) : 0, 3, 6, 8, 11, 14 dans 20 à 31 % des cellules, les mêmes pas que les
  contre-snares de New York.

Les fiches `nydrill` et `sexydrill` gardent leurs poids : SYFER les confirme.

## La snare : le 3, puis le 4 (2026-12-26)

Trois sources s'accordent : la snare tombe sur le 3 de la première mesure et sur le 4 de la seconde. Ce sont « Main
Snares » de SYFER (55 % puis 54 %), « JACKBOYS, Pop Smoke & Travis Scott - GATTI » et « Pop Smoke - Dior » du kit
Billboard (le 3, puis le 4), et la sexy drill mesurée. La drill de New York et l'afro-drill passent de « le 3 deux fois »
à « le 3 puis le 4 ». Les kicks de Pop Smoke confirment aussi le 1 de la 1re mesure et le 3 de la 2e.
