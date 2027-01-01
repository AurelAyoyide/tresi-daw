"""Marque une recette mélangée comme validée à l'écoute, depuis la racine du dépôt :
python scripts/valider_recette.py <style> <AAAA-MM-JJ>, puis cargo test.

Vaut pour les 18 styles déjà validés avant leur recette. Le drift phonk, jamais validé, se fait à la main."""
import re, subprocess, sys
style, date = sys.argv[1], sys.argv[2]
BEFORE = "8314cf0"
def rd(p): return open(p, encoding="utf-8", newline="").read()
def wr(p, s): open(p, "w", encoding="utf-8", newline="").write(s)
def git(*a): return subprocess.run(["git", *a], capture_output=True, check=True).stdout.decode("utf-8")
BETA = 'missing: "écoute de la recette mélangée (la version d\'avant est validée)",'
path = git("grep", "-l", 'id: "%s",' % style, "--", "crates/tresi-rhythm/src/world/data").strip()
s = rd(path)
meta = lambda t: re.search(r'id: "%s",.*?\r?\n\};' % style, t, re.S)
here = meta(s)
block = here.group(0)
label = re.search(r'label: "((?:[^"\\]|\\.)*)"', block).group(1)
new_date = 'validated_on: Some("%s"),' % date
if "validated_on: None," in block:
    block = block.replace("validated_on: None,", new_date)
else:
    # La fiche hérite de BASE : la date se pose avant `..BASE`.
    block, k = re.subn(r"(\r?\n)(    \.\.BASE)", lambda m: m.group(1) + "    " + new_date + m.group(1) + m.group(2), block)
    assert k == 1
old = re.search(r'missing: "(?:[^"\\]|\\.)*",', meta(git("show", "%s:%s" % (BEFORE, path))).group(0))
block = block.replace(BETA, old.group(0)) if old else re.sub(r"\r?\n    " + re.escape(BETA), "", block)
wr(path, s[:here.start()] + block + s[here.end():])

p = "crates/tresi-rhythm/tests/world.rs"; s = rd(p)
n = int(re.search(r"const VALIDATED: \[&str; (\d+)\]", s).group(1)) + 1
s = re.sub(r"const VALIDATED: \[&str; \d+\] = \[(\r?\n)", lambda m: 'const VALIDATED: [&str; %d] = [%s    "%s",%s' % (n, m.group(1), style, m.group(1)), s)
wr(p, s)

p = "docs/ARCHITECTURE.md"; s = rd(p)
row = next(l for l in s.split("\n") if l.startswith("| %s |" % label))
new, k = re.subn(r"\*\*BÊTA\*\* \(\*\*PAS FINIE\*\*\) : recette `(%s-\d-…)` pas encore écoutée \(`docs/rythmes/RECETTES.md`\) ; version d'avant validée le [0-9-]+ :" % style,
                 lambda m: "**finie** le %s : recette `%s` validée à l'écoute (`docs/rythmes/RECETTES.md`) ; avant :" % (date, m.group(1)), row)
assert k == 1
wr(p, s.replace(row, new))

done = [i for i, _ in re.findall(r'\("(\w+)", (\d)\),', rd("crates/tresi-rhythm/src/world/mix.rs"))]
listed = rd("crates/tresi-rhythm/tests/world.rs")
left = sum(1 for i in done if i != "driftphonk" and '    "%s",' % i not in listed)
p = "docs/rythmes/RECETTES.md"; s = rd(p)
s, k = re.subn(r"\(`(\w+-\d)`\)\.\*\*", lambda m: "(`%s`), %s (`%s`).**" % (m.group(1), label.split(" (")[0], re.search(r'"%s", (\d)' % style, rd("crates/tresi-rhythm/src/world/mix.rs")).expand(style + r"-\1")), s); assert k == 1
s, k = re.subn(r"Les \d+ autres ne", "Les %d autres ne" % left, s); assert k == 1
wr(p, s)
p = "docs/rythmes/CATALOGUE.md"; s = rd(p)
s, k = re.subn(r"dernière version de \d+ styles", "dernière version de %d styles" % left, s); assert k == 1
wr(p, s)
print(style, "validé ;", n, "validés,", left, "à écouter")
