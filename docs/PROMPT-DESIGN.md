# Prompt pour une IA de design : l'interface de Tresi DAW

À copier tel quel dans l'IA de design. Écrit le 2026-12-30 d'après la vision du projet (`docs/ARCHITECTURE.md`,
`docs/FEATURES.md`) et les choix de l'utilisateur.

---

Tu es designer produit et designer d'interface, spécialisé dans les logiciels de création musicale. Je veux que tu
conçoives **toute la partie visuelle** de Tresi DAW : un logiciel pour faire des beats et des morceaux, qui doit
permettre à n'importe qui de réussir **intuitivement**, sans tutoriel long, tout en restant assez puissant pour un
producteur confirmé.

Avant de dessiner quoi que ce soit, lis tout ce brief. Si un point est flou ou si deux exigences se contredisent,
pose-moi tes questions d'abord (au plus 5, groupées). Ensuite, travaille par étapes et montre-moi chaque étape avant
de passer à la suivante.

## 1. Ce qu'est Tresi

- Une **station de travail audio (DAW)** native : une application installée, pas un site web. Elle est écrite en Rust
  et son interface sera dessinée par le GPU (bibliothèque d'interface native, de type egui). Évite donc les effets qui
  n'existent que dans un navigateur ; les animations, dégradés, ombres et arrondis sont possibles.
- Sa particularité : un **moteur de génération musicale sans IA**. Il écrit la batterie, la basse 808, les accords,
  la mélodie et des couches d'accompagnement à partir de règles musicales, de mesures faites sur de vrais morceaux et
  d'un hasard contrôlé. Il n'y a aucune IA dans le logiciel : il faut le dire dans l'interface (c'est un argument).
- **Le code d'un beat.** Chaque beat généré a un code court, par exemple `trap-7-118743-140-50-0`
  (style, version, graine, tempo, énergie, tonalité). Le même code redonne toujours exactement le même beat. On peut
  donc le copier, l'envoyer à un ami, le coller et retrouver le beat. Ce code est un objet central de l'interface :
  visible, copiable en un geste, partageable, collable.
- **147 styles** de rythme, du monde entier : trap, UK drill, boom bap, rage, jersey club, jersey drill, reggaeton,
  afro (afrobeats, amapiano…), West Coast, funk brésilien, gwoka, et beaucoup d'autres. Certains sont validés,
  d'autres en bêta : l'interface doit pouvoir montrer cet état (par exemple un badge « bêta »).
- **Le producteur décide toujours.** Tout ce qui est généré reste modifiable note par note. Rien ne s'applique au
  mixage ou au mastering sans qu'il l'ait demandé. Les aides automatiques sont désactivées par défaut.

## 2. Ce que le logiciel doit contenir

Toutes ces fonctions doivent avoir une place dans l'interface (la liste complète est dans `docs/FEATURES.md`) :

**Générer**
- Choisir un style (avec pré-écoute), le tempo, l'**Énergie** (calme → intense), la tonalité, l'ambiance (sombre ↔
  lumineuse).
- Générer, regénérer, faire une **variation** (proche de l'actuel), **verrouiller** une piste et regénérer le reste,
  revenir au beat précédent.
- Générer une partie seule : batterie, 808, accords, mélodie, couches (contre-mélodie, nappe, arpège, doublure).

**Composer et éditer**
- **Séquenceur à pas** pour la batterie (kick, caisse claire, clap ou snap, charleston fermée, charleston ouverte,
  percussions) : vélocité, probabilité par pas, roulements de charleston (doubles croches, triolets), décalage humain.
- **Piano roll** : notes, accords, glissés de la 808 visibles et réglables, renversements d'accords, gammes affichées
  (les notes hors gamme se voient).
- **Accords** : bibliothèque de progressions à glisser sur une piste, degrés affichés (I, IV, V…).
- **Arrangement** : sections (intro, couplet, refrain, pont, outro) qui activent ou coupent des pistes ; dupliquer
  et déplacer une section entière.
- **Automation** de n'importe quel paramètre par une courbe.
- **Sampler** : découpe automatique aux attaques, une tranche par touche, hauteur, durée, boucle.
- **Layering** : plusieurs sons sur un même instrument (par exemple deux kicks sur les mêmes coups).
- **Synthé** soustractif d'abord (oscillateurs, filtre, enveloppes, LFO, matrice de modulation), additif plus tard.
- **Resampling** : transformer une piste en audio et la recharger dans le sampler en une action.

**Sons**
- Le producteur choisit ses sons : un **navigateur** avec dossiers, recherche, favoris, étiquettes et pré-écoute au
  tempo du projet.

**Mixage** (outils, jamais imposés)
- Console de mixage : volume, panoramique, muet, solo, envois.
- EQ paramétrique avec analyseur de spectre, compresseur (avec sidechain kick → basse), saturation, reverb, delay
  synchronisé, image stéréo, indicateur de corrélation, gain d'entrée et alerte de saturation.
- Morceau de référence : comparaison A/B à volume égal, spectres superposés.

**Mastering**
- Limiteur, clipper, mesures LUFS, true peak, plage dynamique, balance tonale comparée à une cible, largeur par bande.
- Cibles proposées et modifiables (par exemple −14 LUFS pour le streaming).

**Exporter**
- WAV, FLAC, MIDI, pistes séparées (stems), avec les réglages courants faciles et les autres repliés.

**Partout**
- Annuler et rétablir sur chaque action, avec un historique visible.
- Transport : lecture, arrêt, boucle, tempo, métronome.

**Hors périmètre pour l'instant** : l'enregistrement au micro. Prévois seulement qu'une piste audio puisse recevoir
un fichier importé.

## 3. Pour qui : deux modes dans la même application

- **Mode simple** : pour quelqu'un qui n'a jamais fait de beat. En moins de 2 minutes, il doit choisir un style,
  générer, écouter, changer un peu, et exporter. Il ne voit que l'essentiel (style, Énergie, tempo, générer,
  variation, verrouiller, volumes par piste, exporter) et des mots simples.
- **Mode expert** : pour quelqu'un qui connaît FL Studio ou Ableton. Tout est accessible, dense, rapide, avec
  raccourcis clavier, glisser-déposer, menus contextuels.
- On passe d'un mode à l'autre **à tout moment**, sans perdre son travail. Le mode simple n'est pas un autre
  logiciel : c'est le même projet, avec moins de choses à l'écran. Montre comment une fonction « avancée » se dévoile
  quand on en a besoin (dévoilement progressif), sans obliger à changer de mode.

## 4. Pour quels appareils : un design par appareil

Je veux l'ordinateur et le mobile, mais **pensés séparément** : ce n'est pas la même interface étirée.

- **Ordinateur** (Windows, macOS, Linux) : souris, clavier, grand écran, plusieurs fenêtres ou panneaux. Plugins
  externes possibles (VST3, CLAP ; AU sur macOS) : prévois leur place (liste, chargement, fenêtre du plugin).
- **Tablette** (iPad, tablettes Android) : le doigt, mais de la place. Sur iPad, des plugins AUv3 sont possibles.
- **Téléphone** (iPhone, Android) : petit écran, une main, le doigt. Pas de plugins externes sur Android, très peu
  sur iPhone : le téléphone s'appuie sur les instruments et effets intégrés de Tresi. Le téléphone sert surtout à
  générer, écouter, ajuster, partager un code et commencer une idée qu'on finira sur ordinateur.
- Un projet commencé sur un appareil s'ouvre sur l'autre. Pour chaque appareil, dis ce qui est montré, caché ou
  remplacé, et pourquoi.

## 5. Ambiance visuelle : très colorée et ludique

- Je veux une interface **colorée, ludique, qui donne envie de jouer**, loin de l'aspect gris et technique des DAW
  classiques. Mais on y passe des heures : elle doit rester lisible et reposante.
- Une couleur par instrument ou famille, stable dans tout le logiciel : la même dans le séquenceur, le piano roll,
  l'arrangement et la console.
- Des retours visuels vivants : les pas qui s'allument à la lecture, l'Énergie qui se voit, une petite animation à la
  génération, les glissés de 808 dessinés comme des courbes.
- Thème sombre et thème clair.
- **Accessibilité** : contrastes suffisants (WCAG AA pour le texte), la couleur n'est jamais le seul signal (forme,
  icône ou texte en plus), tailles de cible tactiles d'au moins 44 points sur mobile, tout faisable au clavier sur
  ordinateur.
- Propose **2 ou 3 directions visuelles** dans cet esprit, avec pour chacune une planche (couleurs, typographie, un
  écran d'exemple). Je choisis avant que tu continues.

## 6. Langues

- **Français et anglais** dès le départ, choix dans les réglages.
- Le français est souvent 20 à 30 % plus long : prévois la place.
- Les mots du métier restent souvent en anglais dans les deux langues (kick, snare, 808, hi-hat) ; propose une règle
  claire (mot anglais, et une bulle d'aide qui explique en mode simple).

## 7. Faire réussir l'utilisateur sans effort

C'est le point le plus important. Pour chaque écran, dis comment tu aides l'utilisateur à comprendre seul :
- Le premier lancement : de l'ouverture au premier beat entendu, en le moins d'étapes possible.
- Les états vides (aucun projet, aucune piste, aucun son), la génération en cours, les erreurs (un code invalide, un
  son introuvable) : toujours un message clair qui dit quoi faire.
- Des bulles d'aide courtes, des exemples, des valeurs par défaut sensées.
- Une seule action principale évidente par écran.

## 8. Ce que j'attends de toi, dans cet ordre

1. Tes questions, s'il y en a.
2. **Le parcours utilisateur** : les tâches principales (premier beat, retoucher un beat, partager un code, finir un
   morceau, mixer, exporter), en étapes, pour le mode simple et le mode expert.
3. **La carte de navigation** : tous les écrans et panneaux, et comment on passe de l'un à l'autre, pour chaque
   appareil.
4. **Les 2 ou 3 directions visuelles** (voir section 5). J'en choisis une.
5. **Le système de design** : couleurs (avec leurs codes), couleurs des instruments, typographie, espacements,
   icônes, composants (boutons, molettes, curseurs, pas du séquenceur, notes du piano roll, vumètres, onglets,
   bulles d'aide, badge bêta, carte de style, affichage du code), et leurs états (normal, survol, appuyé, désactivé,
   sélectionné, en lecture).
6. **Les maquettes** de chaque écran, en mode simple et en mode expert, sur ordinateur, tablette et téléphone :
   accueil et nouveau beat, choix du style, séquenceur, piano roll, accords, arrangement, automation, sampler, synthé,
   navigateur de sons, console de mixage et effets, mastering, export, historique d'annulation, réglages, premier
   lancement.
7. **Les notes d'interaction** : gestes, raccourcis, glisser-déposer, animations (durée, rôle), ce qui se passe à
   chaque clic important.

Pour chaque choix important, dis en une phrase pourquoi tu l'as fait. Si une fonction de la liste te semble mal
placée ou inutile pour un public, dis-le plutôt que de la cacher.
