"""Écrit les fiches `ukunder3.rs` et `ukunder3b.rs` depuis les MIDI du kit de retranscription de « Rebel ».

Les MIDI ne sont pas dans le dépôt (ils appartiennent à leur auteur) ; il faut le dossier `REBEL` du kit, un
sous-dossier par morceau.

    python -I -X utf8 scripts/gen_ukunder.py <dossier REBEL> <dossier de sortie>
    rustfmt --edition 2024 <dossier de sortie>/ukunder3.rs <dossier de sortie>/ukunder3b.rs

La sortie est `crates/tresi-rhythm/src/world/data/`. Les places et les longueurs sont en sixièmes de double croche.
"""

import os
import sys

SIXTHS = 6
BARS_IN_STEPS = 8 * 16

# Les pistes, dans l'ordre d'export ; les ornements ne jouent pas dans toutes les boucles.
TRACKS = ["Kick", "Clap", "Snare", "Hat", "OpenHat", "Tom", "Perc", "Rim", "Cowbell"]
ORNAMENTS = {"OpenHat", "Tom", "Perc", "Rim", "Cowbell"}
SOFT = {"Hat", "Perc", "Rim"}

# Les morceaux du premier fichier ; les suivants vont dans le second (250 lignes au plus par fichier).
FIRST_FILE = 6

# (constante, titre, BPM, dossier du morceau, {piste: [fichiers MIDI]}, fichier de la 808)
SONGS = [
    ("CALI", "Cali Man", 195, "CALI MAN", {"Clap": ["Clap"], "Snare": ["Snare"], "Perc": ["Vox", "OKAY"]}, "808"),
    ("LV", "LV Sandals", 190, "LV SANDALS",
     {"Clap": ["Clap"], "Snare": ["Snare"], "Tom": ["Tom"], "Perc": ["Vox"]}, "808"),
    ("MIST", "Mist", 195, "MIST",
     {"Clap": ["Clap"], "Snare": ["Snare"], "Tom": ["Stomp"], "Perc": ["Vox"], "Rim": ["Perc"]}, "808"),
    ("PHANTOM", "Phantom", 140, "PHANTOM",
     {"Clap": ["Clap"], "Snare": ["Snare"], "Hat": ["Hat"], "OpenHat": ["Op Hat"], "Perc": ["Vox", "Zap"]}, "808"),
    ("RAWS", "4 Raws", 144, "4 RAWS", {"Snare": ["Snare", "Snare (Roll)"], "Perc": ["Vox"]}, "808 PT_2"),
    ("DIRTY", "Dirty", 145, "DIRTY",
     {"Snare": ["Snare"], "Hat": ["Hat"], "Perc": ["Vox", "Perc Zap"]}, "808 PT_2"),
    ("ROTTWEILER", "Rottweiler", 140, "ROTTWEILER",
     {"Kick": ["Kick"], "Clap": ["SnClap"], "Snare": ["Snare"], "Hat": ["Hat"], "Cowbell": ["Cowbell"]}, "808"),
    ("TARTAN", "Tartan", 140, "TARTAN",
     {"Kick": ["Kick"], "Clap": ["Clap"], "Snare": ["Snare"], "Hat": ["Hat"], "Tom": ["Stomp"]}, "808"),
    ("PRAGUE", "Prague", 140, "PRAGUE",
     {"Kick": ["Kick Main"], "Snare": ["Snare Main", "Snare PT_2"], "Hat": ["Hat"], "Rim": ["Triangle"]},
     "808 Main"),
    ("PANIC", "Panic", 170, "PANIC", {"Kick": ["Kick"], "Clap": ["Clap"], "Snare": ["Snare"], "Hat": ["Hat"]}, "808"),
    ("FIVE", "5AM", 160, "5AM",
     {"Snare": ["Snare"], "OpenHat": ["Op Hat"], "Perc": ["Vox #1", "Vox #2"], "Rim": ["Perc"]}, "808"),
]


def template(name):
    """Un gabarit Rust de `scripts/templates/`."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "templates", name)
    with open(path, encoding="utf-8") as file:
        return file.read()


def variable_length(data, at):
    """Un nombre MIDI de longueur variable : (valeur, place suivante)."""
    value = 0
    while True:
        byte = data[at]
        at += 1
        value = value << 7 | byte & 127
        if byte < 128:
            return value, at


def read_notes(path):
    """Les notes d'un fichier MIDI : (début, hauteur, longueur), en doubles croches."""
    with open(path, "rb") as file:
        data = file.read()
    step = int.from_bytes(data[12:14], "big") / 4
    notes, chunk = [], 14
    while chunk + 8 <= len(data):
        tag, size = data[chunk : chunk + 4], int.from_bytes(data[chunk + 4 : chunk + 8], "big")
        at, end = chunk + 8, chunk + 8 + size
        chunk = end
        if tag != b"MTrk":
            continue
        tick, status, held = 0, 0, {}
        while at < end:
            delta, at = variable_length(data, at)
            tick += delta
            if data[at] & 128:
                status = data[at]
                at += 1
            if status == 255:
                length, at = variable_length(data, at + 1)
                at += length
            elif status in (240, 247):
                length, at = variable_length(data, at)
                at += length
            elif status & 240 in (192, 208):
                at += 1
            else:
                kind, pitch, velocity = status & 240, data[at], data[at + 1]
                at += 2
                if kind == 144 and velocity:
                    held[pitch] = tick
                elif kind in (128, 144) and pitch in held:
                    start = held.pop(pitch)
                    notes.append((start / step, pitch, (tick - start) / step))
    return sorted(notes)


def read_songs(root):
    """Tous les MIDI du kit : {morceau: {fichier: notes}}."""
    songs = {}
    for folder in os.listdir(root):
        name = folder.encode("ascii", "ignore").decode().strip().split(" ", 1)[1].split(" (")[0]
        for directory, _, files in os.walk(os.path.join(root, folder)):
            for file in files:
                if file.endswith(".mid"):
                    part = file.split(" [")[0].split(" MIDI ]")[0]
                    songs.setdefault(name, {})[part] = read_notes(os.path.join(directory, file))
    return songs


def eight_bars(notes):
    """Un fichier de une, deux, quatre ou huit mesures tourne jusqu'à remplir les huit."""
    last = max(int(start + 0.25) for start, *_ in notes) // 16 + 1
    size = next(bars for bars in (2, 4, 8) if last <= bars) * 16
    return [(note[0] + offset, *note[1:]) for offset in range(0, BARS_IN_STEPS, size) for note in notes]


def find(files, suffix, title):
    """Le seul fichier du morceau dont le nom finit par `suffix`."""
    found = [name for name in files if name == suffix or name.endswith(" " + suffix)]
    if suffix == "Hat":
        found = [name for name in found if not name.endswith("Op Hat")]
    if len(found) != 1:
        sys.exit(f"{title} : fichier « {suffix} » introuvable ou ambigu parmi {sorted(files)}")
    return files[found[0]]


def wrap(items):
    """Les éléments d'un tableau Rust, repliés à 100 caractères."""
    lines = [""]
    for item in items:
        if len(lines[-1]) + len(item) > 100:
            lines.append("")
        lines[-1] += item + ", "
    return "\n            ".join(line.rstrip() for line in lines).rstrip(",")


def model_code(song, files):
    """La fiche Rust d'un morceau."""
    const, title, bpm, _, parts, low = song
    rows = {
        track: sorted({round(start * SIXTHS) for name in names for start, *_ in eight_bars(find(files, name, title))})
        for track, names in parts.items()
    }
    bass = eight_bars(find(files, low, title))
    root_pitch = bass[0][1]
    # Deux notes au même départ : la dernière gagne.
    line = {
        round(start * SIXTHS): (max(1, round(length * SIXTHS)), pitch - root_pitch)
        for start, pitch, length in sorted(bass)
    }
    body = []
    for track in TRACKS:
        if track not in rows:
            body.append(f"        off({track}),")
            continue
        force = "SOFTLY" if track in SOFT else "LOUDLY"
        presence = 80 if track in ORNAMENTS else 100
        places = wrap([str(place) for place in rows[track]])
        body.append(f"        written({track}, &[{places}], {force}, {presence}),")
    notes = wrap([f"({at}, {length}, {semitones})" for at, (length, semitones) in sorted(line.items())])
    return (
        f"/// « {title} » ({bpm} BPM).\n#[rustfmt::skip]\npub const {const}: Spec = model(\n    &[\n"
        + "\n".join(body)
        + f"\n    ],\n    &[{notes}],\n);\n"
    )


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    root, out = sys.argv[1], sys.argv[2]
    songs = read_songs(root)
    models = [model_code(song, songs[song[3]]) for song in SONGS]
    second_names = ", ".join(sorted(song[0] for song in SONGS[FIRST_FILE:]))
    all_names = ", ".join("&" + song[0] for song in SONGS)
    first = (
        template("ukunder3_head.rs.in").replace("SECOND_FILE", second_names)
        + "\n"
        + "\n".join(models[:FIRST_FILE])
        + template("ukunder3_foot.rs.in").replace("ALL_MODELS", all_names)
    )
    second = template("ukunder3b_head.rs.in") + "\n".join(models[FIRST_FILE:])
    for name, text in (("ukunder3.rs", first), ("ukunder3b.rs", second)):
        with open(os.path.join(out, name), "w", encoding="utf-8", newline="\n") as file:
            file.write(text)


if __name__ == "__main__":
    main()
