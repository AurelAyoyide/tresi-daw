// Écrit les références de parité du rythme à partir du moteur JavaScript gelé (lecture seule de src/rhythm/).
//
//   node rust/parity/dump-rhythm.mjs            empreintes SHA-256 (versionnées) : rust/fixtures/rhythm-parity.jsonl
//   node rust/parity/dump-rhythm.mjs --full     en plus, tout en clair (pas dans git) : rust/fixtures/full/rhythm-parity-full.jsonl
//
// Pour chaque code : le code réécrit par le moteur, la boucle (JSON.stringify), le MIDI complet, le MIDI de chaque piste
// seule et les noms de fichiers ; ou, pour un code refusé, le message d'erreur.
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RHYTHM_STYLES, parseAnyRhythmCode } from '../../src/rhythm/rhythm-styles.js';
import { buildRhythmMidi, rhythmFileName } from '../../src/rhythm/rhythm-midi.js';
import { validCodes, invalidCodes, oddValidCodes } from './codes.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '..', '..');
/** Le moteur gelé : ses empreintes (fins de ligne normalisées) prouvent que la référence vient de lui. */
export const FROZEN_FILES = Object.freeze([
    'src/utils/prng.js', 'src/rhythm/drill-rhythm.js', 'src/rhythm/boom-bap-rhythm.js', 'src/rhythm/trap-rhythm.js',
    'src/rhythm/rage-rhythm.js', 'src/rhythm/rhythm-styles.js', 'src/rhythm/rhythm-midi.js',
]);
const fixtures = join(here, '..', 'fixtures');
const full = process.argv.includes('--full');

const sha = data => createHash('sha256').update(data).digest('hex');
const hex = bytes => Buffer.from(bytes).toString('hex');

function entry(code) {
    let parsed;
    try { parsed = parseAnyRhythmCode(code); } catch (error) { return { code, error: error.message }; }
    const style = RHYTHM_STYLES[parsed.style];
    const rhythm = style.generate(parsed.settings);
    const keys = Object.keys(rhythm.tracks);
    const json = JSON.stringify(rhythm);
    const midi = buildRhythmMidi(rhythm);
    const tracks = keys.map(key => ({ key, midi: buildRhythmMidi(rhythm, [key]), file: rhythmFileName(rhythm, key) }));
    const common = { code, canonical: style.format(parsed.settings), file: rhythmFileName(rhythm) };
    return {
        hashed: { ...common, json: sha(json), midi: sha(midi), tracks: tracks.map(t => ({ key: t.key, midi: sha(t.midi), file: t.file })) },
        plain: { ...common, json, midi: hex(midi), tracks: tracks.map(t => ({ key: t.key, midi: hex(t.midi), file: t.file })) },
    };
}

const codes = [...validCodes(), ...oddValidCodes(), ...invalidCodes()];
const hashedLines = [], plainLines = [];
let accepted = 0, refused = 0;
for (const code of codes) {
    const e = entry(code);
    if (e.error !== undefined) { refused++; hashedLines.push(JSON.stringify(e)); plainLines.push(JSON.stringify(e)); continue; }
    accepted++;
    hashedLines.push(JSON.stringify(e.hashed));
    plainLines.push(JSON.stringify(e.plain));
}
mkdirSync(fixtures, { recursive: true });
writeFileSync(join(fixtures, 'rhythm-parity.jsonl'), hashedLines.join('\n') + '\n');
const frozen = FROZEN_FILES.map(file => ({ file, sha256: sha(readFileSync(join(repo, file), 'utf8').replace(/\r/g, '')) }));
writeFileSync(join(fixtures, 'frozen-js.json'), JSON.stringify(frozen, null, 2) + '\n');
if (full) {
    mkdirSync(join(fixtures, 'full'), { recursive: true });
    writeFileSync(join(fixtures, 'full', 'rhythm-parity-full.jsonl'), plainLines.join('\n') + '\n');
}
console.log(`${codes.length} codes : ${accepted} acceptés, ${refused} refusés${full ? ' (références complètes écrites)' : ''}.`);
