# Mesures : Infrared (Melody + Drum Midi) de JRHITMAKER

Mesuré le 2026-12-24 sur les 135 MIDI du kit, gardés hors du dépôt
(`Documents/Rendu/tresi-sources/jrhitmaker-infrared`). Seuls les chiffres sont ici, jamais les notes.

## Ce que contient le kit

| Dossier | Fichiers | Tempo | Ce qu'on en tire |
| --- | --- | --- | --- |
| Mélodies | 100 | 140 (un fichier à 149) | Gammes, registre, ressenti du thème |
| Charleston | 25 | 140 à 173 | Densité et roulements |
| Snare | 10 | 140 | Coups d'appel |

Les titres des mélodies nomment la trap d'Atlanta (le quartier Zone 6, des producteurs et des rappeurs de la ville).
Chaque mélodie est une boucle de 8 mesures pour un seul instrument (Omnisphere) : thème, accords et basse joués
ensemble, quantifiés sur la grille. Ce n'est pas une ligne de lead seule.

## Mélodies

- **Gamme la plus proche** (poids des notes, durée comprise) : mineur 47, phrygien 26, majeur 14, mineur harmonique
  13 ; aucune note hors de la gamme dans 3 mélodies sur 4.
- **La ligne du dessus** (la plus haute note de chaque attaque, au-dessus du do 4) : 2,6 attaques par seconde
  (quartiles 2,2 et 3,2), 4,5 par mesure, durée médiane 0,43 s, 22 % de croches ou moins, 16 % de notes de deux temps
  ou plus ; registre de mi 4 à mi bémol 6 (médianes 65 et 87) ; 8 hauteurs différentes.
- Ses intervalles : 26 % de pas conjoints, 4 % de répétitions, 53 % de sauts d'une quarte ou plus (dont l'octave,
  9 %).
- Ses départs : sur les temps (0, 4, 8, 12 : 73 %), puis les croches ; aucune double croche impaire.
- Sous la ligne : 3,8 notes par mesure ; un accord (une basse tenue) par mesure, parfois deux.

## Charleston

- 10 coups par mesure, 75 % sur les croches ; 25 % des écarts en roulements (triples croches 38 %, triolets de
  doubles croches 32 %, quadruples croches 10 %). Les 25 fichiers changent de hauteur.

## Snare

- Les coups d'appel seuls, sans le clap : pas 2 (34 %), 14 (32 %), 10 (12 %), 12 (8 %).

## Pour Tresi

- **Gammes de la fiche trap** (`crates/tresi-style/src/records/trap.rs`) : réglées sur ces mesures (mineur 9,
  phrygien 5, majeur 3, harmonique 3, pentatonique mineure 1 en convention). Avant, elles étaient une convention
  (mineur 2, les autres 1).
- **Registre du lead** : la ligne du dessus (65 à 87) tient dans le registre mesuré de la fiche (67 à 91).
- **Ressenti du lead : rien ne change.** Les 1,24 attaque par seconde de la fiche viennent d'un lead seul (moteur
  41). La ligne du dessus d'une boucle d'instrument est un autre objet, plus dense (2,6) : la mettre dans la fiche
  ferait jouer au lead le rôle du sample.
- La charleston (10 par mesure, triples croches et triolets) et la snare (coups d'appel sur 2 et 14) confirment la
  trap 4.
