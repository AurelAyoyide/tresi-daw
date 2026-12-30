# Fonctionnalités à intégrer au DAW

**À ne jamais oublier** (demande de l'utilisateur, 2026-12-30). Tout ce que cette liste contient doit entrer dans
tresi-daw, sauf le recording. Ce n'est pas la tâche en cours : les batteries passent d'abord
(`docs/rythmes/CATALOGUE.md`). Chaque case sera cochée quand son critère « Fini quand » est rempli.

Source : vidéo « Master These Skills for… » (6 catégories de 9 compétences). On en garde 5, soit 45 éléments.

## Les choix de l'utilisateur

- **Recording** : hors périmètre pour le moment, peut-être plus tard. Une piste audio doit quand même pouvoir recevoir
  un fichier importé, pour ajouter l'enregistrement sans refaire le moteur.
- **Sound selection** : le producteur choisit ses sons ; le DAW lui donne un bon navigateur.
- **Mixage et mastering** : le DAW fournit les outils, chacun fait ce qu'il veut. Les aides automatiques sont
  facultatives et désactivées par défaut.

## Avant de commencer

1. Lire le code existant. Ne rien réécrire qui fonctionne déjà (la théorie est en grande partie faite :
   `crates/tresi-theory` ; la batterie aussi : `crates/tresi-rhythm`).
2. Pour chaque case : déjà fait / en partie / absent, avec le fichier concerné.
3. Proposer l'ordre de travail, puis attendre la validation de l'utilisateur.
4. Un module à la fois, avec ses tests.

## Règles

- **Aucune IA dans le logiciel** : des règles, des tables, du hasard contrôlé et du traitement du signal.
- **Le producteur décide.** Tout ce qui est généré reste modifiable. Rien ne s'applique au mix ou au master sans qu'il
  l'ait demandé.
- **Hasard reproductible** : chaque générateur reçoit une graine. Même graine et mêmes réglages = même résultat.
- **Thread audio** : pas d'allocation, pas de verrou bloquant, pas de lecture de fichier, pas de log. File sans verrou
  vers l'interface.
- **Un seul rendu** : la lecture et l'export utilisent le même graphe audio.

## Doublons : à coder une seule fois

| Sujet | Apparaît dans | Module unique |
|---|---|---|
| Chord progressions | Production, Theory | `theory` |
| Layering | Production, Sound design | `instrument` |
| Automation | Production, Mixing | `automation` |
| Reference tracks | Mixing, Mastering | `analysis` |
| Stereo image / Stereo width | Mixing, Mastering | `dsp` |

## Découpage proposé (à adapter aux crates existantes)

| Module | Rôle | Dépend de |
|---|---|---|
| `theory` | Notes, gammes, accords, tonalités. Aucun audio | rien |
| `generate` | Batterie, mélodie, basse, arrangement | `theory` |
| `dsp` | Oscillateurs, filtres, enveloppes, effets | rien |
| `instrument` | Synthé, sampler, couches | `dsp` |
| `automation` | Courbes de paramètres dans le temps | rien |
| `analysis` | Volume, true peak, spectre, stéréo | `dsp` |
| `engine` | Transport, pistes, graphe audio, export | tout sauf `generate` |

---

## 1. Music theory (9)

- [ ] **Scales** : une gamme = liste de demi-tons depuis la tonique. Majeure `0 2 4 5 7 9 11`, mineure naturelle
  `0 2 3 5 7 8 10`, pentatonique mineure `0 3 5 7 10`, blues `0 3 5 6 7 10`.
- [ ] **Intervals** : différence en demi-tons entre deux notes, avec son nom.
- [ ] **Chord construction** : empiler des tierces dans la gamme (degrés 1-3-5, puis 7 et 9).
- [ ] **Chord progressions** : table de probabilités de passage entre degrés, une par style. Bibliothèque de
  progressions prêtes en plus.
- [ ] **Chord inversions** : monter la note basse d'une octave. Choisir le renversement le plus proche de l'accord
  précédent.
- [ ] **Modes** : rotation de la gamme majeure (dorien, phrygien, lydien, mixolydien, éolien, locrien).
- [ ] **Melodic phrasing** : motif, répétition, variation, question/réponse, silences, fin de phrase sur une note de
  l'accord.
- [ ] **Rhythm** : grille en ticks, swing, triolets, rythmes euclidiens.
- [ ] **Key signatures** : tonique majeure `pc` (do = 0), `n = (pc * 7) mod 12`, puis `n - 12` si `n > 6`. Positif =
  dièses, négatif = bémols. En mineur, partir de `pc + 3`.

**Fini quand** : les 12 tonalités sont testées, do majeur donne do-mi-sol au degré 1, sol majeur 1 dièse, fa majeur 1
bémol, et E(3,8) donne `x..x..x.`.

## 2. Music production (9)

- [ ] **Sound selection** : navigateur : dossiers, recherche, favoris, étiquettes, pré-écoute au tempo du projet.
- [ ] **Drum programming** : séquenceur à pas, patterns par style, vélocité, probabilité par pas, roulements de
  hi-hat, décalage humain réglable.
- [ ] **Melody writing** : générateur utilisant `theory`. Notes de l'accord sur les temps forts, petits intervalles.
- [ ] **Chord progressions** : voir `theory`. Ici, l'interface : glisser une progression sur une piste.
- [ ] **Bass design** : ligne qui suit la fondamentale et se cale sur le kick, glissando 808, version sub + saturée.
- [ ] **Arrangement** : sections (intro, couplet, refrain, pont, outro) qui activent ou coupent les pistes. Dupliquer
  et déplacer une section entière.
- [ ] **Layering** : plusieurs sources par instrument, chacune avec sa zone de notes, son volume, son accordage et son
  filtre (par exemple deux kicks sur les mêmes coups, comme le « Drillinz CS » du tuto Sdot).
- [ ] **Sampling** : détection des attaques, découpe automatique, une tranche par touche, hauteur et durée, boucle.
- [ ] **Automation** : n'importe quel paramètre pilotable par une courbe (points, droites, courbes), lissée.

**Fini quand** : une même graine redonne exactement le même beat, tout résultat généré s'édite dans le piano roll, et
l'annulation fonctionne sur chaque action.

## 3. Sound design (9)

- [ ] **Oscillators** : sinus, scie, carré, triangle, bruit, avec anti-repliement (PolyBLEP ou table d'ondes).
  Unisson et désaccord.
- [ ] **Filters** : passe-bas, passe-haut, passe-bande, coupe-bande, avec résonance. Filtre à variable d'état, stable
  quand la fréquence bouge vite.
- [ ] **Envelopes** : ADSR avec segments courbes.
- [ ] **LFOs** : formes multiples, vitesse en Hz ou synchronisée au tempo, redémarrage à chaque note au choix.
- [ ] **Modulation** : matrice source → destination → quantité. FM et ring modulation.
- [ ] **Subtractive synthesis** : oscillateurs → filtre → amplitude. Premier synthé à livrer.
- [ ] **Additive synthesis** : somme de partiels, chacun avec son niveau et son enveloppe. Ignorer ceux au-delà de la
  moitié de la fréquence d'échantillonnage.
- [ ] **Layering** : voir section 2.
- [ ] **Resampling** : rendre une piste en audio, puis la recharger dans le sampler en une action.

**Fini quand** : aucun clic au début et à la fin des notes, pas de repliement audible sur une scie aiguë, et le vol de
voix est propre quand la polyphonie est dépassée.

## 4. Mixing (9)

Outils à la disposition du producteur. Préréglages et aides automatiques facultatifs, désactivés par défaut.

- [ ] **EQ** : paramétrique, au moins 6 bandes, avec analyseur de spectre.
- [ ] **Compression** : seuil, ratio, attaque, relâchement, knee, gain de sortie, sidechain (kick → basse).
- [ ] **Saturation** : courbe non linéaire (`tanh` pour commencer), suréchantillonnage, dry/wet.
- [ ] **Reverb** : réseau de délais (FDN), taille, durée, pré-délai, amortissement.
- [ ] **Delay** : libre ou synchronisé, `échantillons = 60 / bpm * temps * sample_rate`. Feedback filtré, ping-pong.
- [ ] **Stereo image** : panoramique à puissance constante, largeur mid/side, indicateur de corrélation.
- [ ] **Reference tracks** : charger un morceau, A/B à volume égal, spectres superposés. Jamais dans l'export.
- [ ] **Automation** : voir section 2.
- [ ] **Gain staging** : gain d'entrée par piste, crête et moyenne, alerte de saturation. « Aligner les niveaux »
  facultatif.

**Fini quand** : un effet contourné laisse passer le son à l'identique, la latence des effets est compensée entre les
pistes, et chaque réglage est automatisable et sauvegardé.

## 5. Mastering (9)

- [ ] **Limiting** : anticipation (lookahead) de quelques millisecondes, plafond réglable.
- [ ] **True peak** : mesure entre les échantillons par suréchantillonnage ×4 au minimum.
- [ ] **Clipping** : doux ou dur, suréchantillonné, avant le limiteur.
- [ ] **Dynamic range** : crest factor et loudness range (LRA).
- [ ] **Tonal balance** : spectre moyen comparé à une courbe cible ou à la référence.
- [ ] **Stereo width** : largeur par bande, graves en mono au choix.
- [ ] **Loudness matching** : LUFS intégré (ITU-R BS.1770). Cibles modifiables, par exemple -14 LUFS et -1 dBTP.
- [ ] **Reference tracks** : voir section 4.
- [ ] **Export format** : WAV 16, 24 et 32 bits flottant, 44,1 et 48 kHz, FLAC, stems, MIDI. Dither en 16 bits.

**Fini quand** : la mesure LUFS correspond à `ffmpeg` (filtre `ebur128`) à 0,1 près, l'export ne dépasse jamais le
plafond true peak, et deux exports du même projet sont identiques.

---

## Hors périmètre pour le moment : Recording

Gain staging à la prise, mic placement, room acoustics, vocal performance, comping takes, recording levels, pop
filters, proximity effect, double tracking.

## Ordre conseillé

1. **Socle** : transport, pistes, graphe audio, sauvegarde du projet, undo.
2. **Theory** (déjà en grande partie faite).
3. **Synthé soustractif + sampler** : pour entendre quelque chose.
4. **Batterie, accords, mélodie, basse** : premier beat complet.
5. **Automation et arrangement** : premier morceau complet.
6. **Export WAV**, tôt, pour partager et tester.
7. **Mixing.**
8. **Mastering.**
9. **Le reste du sound design** : additive, FM, resampling, couches avancées.

## Crates Rust à étudier

Vérifier la version, la maintenance et la licence avant de les adopter.

| Besoin | Crate |
|---|---|
| Entrée/sortie audio | `cpal` |
| Clavier MIDI | `midir` |
| Fichiers MIDI | `midly` |
| Lecture WAV, MP3, FLAC | `symphonia` |
| Écriture WAV | `hound` |
| Changement de fréquence d'échantillonnage | `rubato` |
| Spectre (FFT) | `realfft` |
| LUFS et true peak | `ebur128` |
| File sans verrou | `rtrb` |
| Allocations dans le thread audio | `assert_no_alloc` |
| Prototyper du DSP | `fundsp` |
| Hasard reproductible | `rand` + `rand_chacha` |
