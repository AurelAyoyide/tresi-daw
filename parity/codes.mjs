// Les codes de rythme de la parité Rust / JavaScript : une liste déterministe (aucun hasard de la machine).
// 9 moteurs × 250 codes valides, plus des codes que les deux moteurs doivent refuser.

/** Les moteurs portés : préfixe, versions acceptées, plage de tempo et tempo par défaut. */
export const ENGINES = Object.freeze([
    { prefix: 'drill', version: 1, tempo: [130, 155, 140] },
    { prefix: 'drill', version: 2, tempo: [130, 155, 140] },
    { prefix: 'boombap', version: 1, tempo: [80, 100, 90] },
    { prefix: 'boombap', version: 2, tempo: [80, 100, 90] },
    { prefix: 'trap', version: 1, tempo: [130, 160, 140] },
    { prefix: 'trap', version: 2, tempo: [130, 160, 140] },
    { prefix: 'trap', version: 3, tempo: [130, 160, 140] },
    { prefix: 'trap', version: 4, tempo: [130, 160, 140] },
    { prefix: 'rage', version: 1, tempo: [130, 170, 145] },
]);
export const CODES_PER_ENGINE = 250;

const SPECIAL_SEEDS = [0, 1, 2, 7, 42, 118743, 4294967295, 4294967296, 2 ** 52, 9007199254740991];
const SPECIAL_ENERGIES = [0, 1, 50, 99, 100];

/** Générateur à congruence linéaire sur 32 bits, seulement pour construire la liste. */
function lcg(state) {
    let s = state >>> 0;
    return () => { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; return s; };
}

function seedAt(next, i) {
    if (i < SPECIAL_SEEDS.length) return SPECIAL_SEEDS[i];
    // Graines petites, moyennes et sur 53 bits, à parts égales.
    const kind = i % 3;
    if (kind === 0) return next() % 1000000;
    if (kind === 1) return next();
    return (next() & 0x1fffff) * 4294967296 + next();
}

function engineCodes({ prefix, version, tempo: [min, max, def] }, index) {
    const next = lcg(0x7e51 + index * 977);
    const codes = [];
    for (let i = 0; i < CODES_PER_ENGINE; i++) {
        const seed = seedAt(next, i);
        const tempo = i % 10 === 0 ? min : i % 10 === 1 ? max : i % 10 === 2 ? def : min + (next() % (max - min + 1));
        const energy = i < SPECIAL_ENERGIES.length * 4 ? SPECIAL_ENERGIES[i % SPECIAL_ENERGIES.length] : next() % 101;
        const key = i % 12;
        codes.push(`${prefix}-${version}-${seed}-${tempo}-${energy}-${key}`);
    }
    return codes;
}

/** Les codes valides, moteur par moteur. */
export function validCodes() {
    return ENGINES.flatMap(engineCodes);
}

/** Des codes que les deux moteurs doivent refuser, avec le même message. */
export function invalidCodes() {
    const out = [
        '', ' ', 'drill', 'drill-2', 'drill-2-1-140-50', 'drill-2-1-140-50-0-1', 'DRILL-2-1-140-50-0',
        'jazz-1-1-140-50-0', 'drill-3-1-140-50-0', 'drill-0-1-140-50-0', 'boombap-3-1-90-50-0', 'trap-5-1-140-50-0',
        'trap-0-1-140-50-0', 'rage-2-1-145-50-0', 'rage-0-1-145-50-0',
        'drill-2-1-129-50-0', 'drill-2-1-156-50-0', 'boombap-2-1-79-50-0', 'boombap-2-1-101-50-0', 'trap-4-1-129-50-0',
        'trap-4-1-161-50-0', 'rage-1-1-129-50-0', 'rage-1-1-171-50-0', 'drill-2-1-99-50-0', 'boombap-2-1-099-50-0',
        'drill-2-1-140-101-0', 'trap-4-1-140-101-0', 'rage-1-1-145-101-0', 'boombap-2-1-90-101-0',
        'drill-2-1-140-50-12', 'boombap-2-1-90-50-12', 'trap-4-1-140-50-12', 'rage-1-1-145-50-12',
        'drill-2-1-140-50-99', 'drill-2-9007199254740992-140-50-0', 'trap-4-9999999999999999-140-50-0',
        'rage-1-12345678901234567-145-50-0', 'drill-2--1-140-50-0', 'drill-2-1.5-140-50-0', 'drill-2-1-140-50-0x',
        'drill-2-1-14o-50-0', 'drill-2-1-1400-50-0', 'drill-2-1-140-1000-0', 'drill-2-1-140-50-100',
        'drill-2-١-140-50-0', 'drill-2-1-140-50-٠', 'drill-2-1-140-٥0-0', 'boombap-2-1-9-50-0', 'boombap-2-1-1000-50-0',
        'drill-2-1-140-50-0\u0000', 'drill-2 1-140-50-0', 'drill_2-1-140-50-0', '-drill-2-1-140-50-0',
        'drill-+2-1-140-50-0', 'drill-2-+1-140-50-0', 'trap-01-1-140-50-0x', 'rage-1-1-145-50--1',
    ];
    // Espaces autour d'un code valide : acceptés tous les deux (trim), donc ils vont dans les codes valides, pas ici.
    return out;
}

/** Codes valides écrits avec des espaces, des zéros de tête ou un BOM : ils doivent donner la même boucle que leur forme nette. */
export function oddValidCodes() {
    return [
        ' drill-2-1-140-50-0', 'drill-2-1-140-50-0 ', '\tdrill-2-1-140-50-0\n', '\u00a0trap-4-5-140-50-3\u00a0',
        '\ufeffrage-1-9-145-50-2', '\u2003boombap-2-77-90-50-1\u3000', 'drill-02-1-140-50-0', 'drill-2-0001-140-050-00',
        'trap-004-123-140-50-7', 'boombap-1-0-090-0-0', 'rage-01-0000000000000001-145-100-11',
    ];
}
