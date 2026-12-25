# Contrôles de la batterie sur les kits du 2026-12-25

Les kits de boom bap, de UK drill et de rage du 2026-12-25 n'ont que de la batterie, sans mélodie. Ils servent donc
à contrôler le rythme, pas la mélodie. Rien n'est changé dans le moteur de rythme. À l'écoute, ces trois styles
« sont bons » (l'utilisateur, 2026-12-25), et ces mesures ne le contredisent pas assez pour le justifier.

Médianes par boucle, 24 boucles d'écoute de Tresi par style. La snare et le clap sont comptés ensemble. Les
positions de snare sont la part des snares qui tombent sur chaque temps.

| Source | Boucles | Kicks par mesure | Snares par mesure | Charlestons par mesure | Snare sur le 2 / 3 / 4 |
| --- | --- | --- | --- | --- | --- |
| Boom bap : Dopesonix, 100 morceaux titrés (9th Wonder, Alchemist…) | 100 | 4,0 | 2,0 | 8,0 | 47 / 0 / 46 % |
| Tresi boom bap | 24 | 3,2 | 3,1 | 8,9 | 31 / 0 / 31 % |
| UK drill : collection, kits consolidés à 140 BPM | 50 | 1,8 | 1,2 | 6,6 | 2 / 52 / 18 % |
| Tresi UK drill | 24 | 1,8 | 2,0 | 8,6 | 0 / 40 / 16 % |
| Rage : 2093 (Yeat), un fichier par instrument | 18 | 2,8 | 1,2 | 7,4 | 16 / 48 / 16 % |
| Tresi rage | 24 | 2,2 | 1,5 | 7,7 | 14 / 60 / 7 % |

## Ce que ça dit

- **Rage** : proche du kit 2093 sur tout. Un peu moins de kicks (2,2 contre 2,8).
- **UK drill** : les kicks et la snare sur le 3 sont justes. Tresi a plus de snares (2,0 contre 1,2 : des notes
  fantômes) et plus de charlestons (8,6 contre 6,6).
- **Boom bap** : le plus grand écart. Les vrais morceaux posent la snare sur le 2 et le 4 (93 % des snares), avec 2
  snares par mesure. Tresi en joue 3, dont un tiers ailleurs (des notes fantômes), et un kick de moins.

## À décider à l'écoute

Un changement de batterie demande une nouvelle version du moteur de rythme. Les anciens codes doivent rester
identiques. Deux pistes, si l'oreille les confirme : moins de notes fantômes de snare en boom bap, et moins de
snares et de charlestons en UK drill. Le hood trap (jugé « pas bon ») n'a aucune source sûre dans ces kits.

Script : `drumctl.py`, hors du dépôt, sur les kits extraits dans `tresi-sources/`.
