//! Les 22 shrutis : les plus petits intervalles que distingue la théorie indienne ancienne.
//!
//! Deux choses sûres, et une lecture discutée :
//! - **la répartition** (sûre) : chez Bharata (*Natya Shastra*), *Sa*, *Ma* et *Pa* ont quatre shrutis, *Re* et
//!   *Dha* trois, *Ga* et *Ni* deux, soit 22 (Wikipédia en, « Swara », section « Relationship to shruti », qui cite
//!   le vers) ;
//! - **les places** (sûres) : les spécialistes de la vina placent *sa* sur la 4e shruti, *re* la 7e, *ga* la 9e,
//!   *ma* la 13e, *pa* la 17e, *dha* la 20e, *ni* la 22e (Wikipédia en, « Shruti (music) », d'après Ramanathan
//!   1992, p. 79) : chaque note sur la dernière de ses shrutis ;
//! - **les rapports** (lecture moderne, discutée) : trois intervalles, *poorna* 256/243, *nyuna* 25/24 et *pramana*
//!   81/80, placés entre les shrutis selon Wikipédia (« Poorna, pramana and nyuna shrutis », passage que Wikipédia
//!   marque « source peu fiable »). Le nombre et les rapports des shrutis sont disputés (même page, « Controversy » ;
//!   Krishnaswamy 2003 : les notes entendues dans le jeu actuel ne montrent pas 22 shrutis ; les notes d'un même
//!   raga varient d'un artiste à l'autre, Komaragiri 2005). Les rapports servent de repère, pas de vérité du jeu.

/// Le nombre de shrutis de chaque note, de *Sa* à *Ni* (Bharata).
pub const PER_SWARA: [u8; 7] = [4, 3, 2, 4, 4, 3, 2];

/// La shruti (de 1 à 22) où se pose chaque note, de *Sa* à *Ni* (Ramanathan 1992).
pub const SWARA_SHRUTI: [u8; 7] = [4, 7, 9, 13, 17, 20, 22];

/// Les trois tailles de shruti de la lecture moderne : nom, rapport.
pub const SIZES: [(&str, (u64, u64)); 3] = [("poorna", (256, 243)), ("nyuna", (25, 24)), ("pramana", (81, 80))];

/// La taille de chacun des 22 intervalles, en partant de *Sa* : 0 = poorna, 1 = nyuna, 2 = pramana (Wikipédia :
/// poorna entre 0-1, 4-5, 8-9, 12-13, 13-14, 17-18, 21-22 ; nyuna entre 2-3, 6-7, 10-11, 15-16, 19-20 ; pramana
/// ailleurs).
pub const STEPS: [u8; 22] = [0, 2, 1, 2, 0, 2, 1, 2, 0, 2, 1, 2, 0, 0, 2, 1, 2, 0, 2, 1, 2, 0];

/// Les noms des shrutis de la table de Sushan Konar, « The Sounds of Music: Science of Musical Scales », partie III
/// (arXiv 1910.06375, 2019), avec leur rapport. La table en donne vingt, *Sa* compris ; il lui manque 81/64 et
/// 27/20, que la suite de [`STEPS`] contient : ces deux-là restent sans nom ici.
pub const KONAR_NAMES: [(&str, (u64, u64)); 20] = [
    ("Chandovati", (1, 1)),
    ("Dayavati", (256, 243)),
    ("Ranjani", (16, 15)),
    ("Ratika", (10, 9)),
    ("Raudri", (9, 8)),
    ("Krodha", (32, 27)),
    ("Vajrika", (6, 5)),
    ("Prasarini", (5, 4)),
    ("Marjani", (4, 3)),
    ("Rakta", (45, 32)),
    ("Sandipani", (729, 512)),
    ("Alapini", (3, 2)),
    ("Madanti", (128, 81)),
    ("Rohini", (8, 5)),
    ("Ramya", (5, 3)),
    ("Ugra", (27, 16)),
    ("Ksobhini", (16, 9)),
    ("Tivra", (9, 5)),
    ("Kumudvati", (15, 8)),
    ("Manda", (243, 128)),
];

/// Les rapports des 22 shrutis depuis *Sa* (la première vaut 1/1), en fractions réduites, d'après [`STEPS`].
#[must_use]
pub fn ratios() -> [(u64, u64); 22] {
    let mut out = [(1, 1); 22];
    for i in 1..22 {
        let (n, d) = out[i - 1];
        let (sn, sd) = SIZES[usize::from(STEPS[i - 1])].1;
        out[i] = reduce(n * sn, d * sd);
    }
    out
}

/// Le rapport atteint après les 22 intervalles : l'octave, 2/1, si la lecture est cohérente.
#[must_use]
pub fn octave() -> (u64, u64) {
    let (n, d) = ratios()[21];
    let (sn, sd) = SIZES[usize::from(STEPS[21])].1;
    reduce(n * sn, d * sd)
}

/// Les 22 shrutis en cents depuis *Sa*.
#[must_use]
pub fn cents() -> [f64; 22] {
    #[expect(clippy::cast_precision_loss, reason = "des rapports de moins de 2^20")]
    ratios().map(|(n, d)| 1200.0 * (n as f64 / d as f64).log2())
}

/// Le nom de la shruti de rapport `ratio` dans la table de Konar, s'il en a un.
#[must_use]
pub fn name(ratio: (u64, u64)) -> Option<&'static str> {
    KONAR_NAMES.iter().find(|k| k.1 == ratio).map(|k| k.0)
}

fn reduce(n: u64, d: u64) -> (u64, u64) {
    let g = gcd(n, d);
    (n / g, d / g)
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
