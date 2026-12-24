# Mesures : Sinister Drum Midi Kit (ProofOnTheTrack)

Mesuré le 2026-12-24 sur les 64 MIDI du kit, gardés hors du dépôt (`Documents/Rendu/tresi-sources/proof-sinister`).
Seuls les chiffres sont ici, jamais les notes. Un pas est une double croche ; une cellule fait deux mesures.

## Ce que contient le kit

| Dossier | Fichiers | Tempo (médian) | Ce qu'on en tire |
| --- | --- | --- | --- |
| 808 | 25 | 127 à 189 (150) | Rythme et hauteurs de la 808, 8 mesures chacun |
| Charleston | 31 | 125 à 189 (148) | Densité et roulements |
| Snare | 8 | 127 à 161 (144) | Place du clap et des coups d'appel |

Pas de kick ni de groove complet : chaque fichier est seul, les numéros ne vont pas ensemble. Quelques fichiers
portent un nom de style : « Wheezy Type » (2), « 4Pf Type » (1), « 4Pf, Lil Baby Type » (1), tous de la trap
d'Atlanta ; « Flint Type » (2, à 189 BPM), le hood trap de Flint.

## 808 (24 fichiers de 125 à 170 BPM)

- **5,2 notes par cellule** (médiane 5, quartiles 3 et 6,75) : deux fois plus que la trap 4 (2,2 dans ses stems).
- La cellule commence sur la fondamentale au pas 0 (84 % des cellules).
- Départs : 0 (20,8 %), 20 (17,1), 6 (13), 26 (8), 30 (6,9), 12 et 14 (6,5), 28 (6,3), 29 (4,6), 24 (3), 22 (2,2) ;
  88 % sur un pas pair.
- Durée médiane 6 pas (quartiles 2 et 8), écart médian entre deux départs 6 pas.
- Hauteurs, depuis la note la plus jouée : fondamentale 63 %, quinte 11 %, tierce mineure 6,6 %, seconde 5,6 %,
  quarte 4,6 %, triton 2,8 %, sixte mineure du dessous 2,6 %.
- Aucun chevauchement de notes : les glissés ne se lisent pas dans ces MIDI.

## Charleston

- 12 coups par mesure (médiane 11,6) ; 66 % sur les croches.
- 36 % des écarts entre deux coups sont des roulements : quadruples croches 49 %, triolets de doubles croches 22 %,
  triolets de triples croches 14 %, triples croches 7 %.
- 30 fichiers sur 31 changent de hauteur dans leurs roulements (Tresi garde la batterie sur do 5).

## Snare

- Le clap sur le 3 (pas 8) : 58 % des coups ; puis 14 (18 %), 2 (7 %), 12 (6 %), 6 (4 %).
- Sans le fichier « Ghost Snare Only » (des coups fantômes seuls, pas un motif de clap) : 61 % sur le pas 8, 16 % sur
  14, 8 % sur 2. Même conclusion.
- Les chiffres de la charleston comptent aussi le fichier « Flint Type » à 189 BPM ; la 808, elle, ne garde que les
  fichiers de 125 à 170 BPM (le fichier Flint n'y est pas).

## Pour Tresi

- La 808 de la trap : voir `docs/rythmes/TRAP.md`, version 5.
- La snare et la charleston confirment la trap 4 (clap sur le 3, coups d'appel sur 14 et 2) ; les roulements, eux,
  changent d'un producteur à l'autre (voir les autres kits).
