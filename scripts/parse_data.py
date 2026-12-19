import os, re, glob, json
root = "."
files = []
for base in ["Sección 1","Sección 2","Sección 3","Sección 4","Sección 4;5","Sección 5"]:
    for f in sorted(glob.glob(os.path.join(base,"*.txt"))):
        files.append(f)
print(len(files), "files")
rows = []
problems = []
for f in files:
    sec = f.split(os.sep)[0]
    name = os.path.splitext(os.path.basename(f))[0]
    txt = open(f, encoding="utf-8-sig").read().replace("\r\n","\n").replace("\r","\n")
    blocks = re.split(r"\n\s*\n", txt)
    # re-join: questions start with COD:
    cur = None
    for b in blocks:
        b = b.strip()
        if not b: continue
        if b.startswith("COD:"):
            if cur: rows.append(cur)
            cur = {"sec":sec,"obj":name,"cod":b[4:].strip(),"parts":[]}
        elif cur is not None:
            cur["parts"].append(b)
    if cur: rows.append(cur)

def parse(q):
    parts = q["parts"]
    stem = parts[0]
    opts = {}
    answer = None; norma=""; ref=""
    for p in parts[1:]:
        m = re.match(r"^([A-D])\s+(.*)$", p, re.S)
        if p.startswith("RESPUESTA:"):
            answer = p.split(":",1)[1].strip()[:1]
        elif p.startswith("NORMA:"):
            norma = p.split(":",1)[1].strip()
        elif p.startswith("REFERENCIA DOCTRINAL:"):
            ref = p.split(":",1)[1].strip()
        elif m and m.group(1) not in opts:
            opts[m.group(1)] = m.group(2).strip()
        else:
            problems.append((q["sec"],q["obj"],q["cod"],"unknown part: "+p[:60]))
    if answer not in ("A","B","C","D"):
        problems.append((q["sec"],q["obj"],q["cod"],"bad answer "+str(answer)))
        return None
    for k in "ABCD":
        if k not in opts:
            problems.append((q["sec"],q["obj"],q["cod"],"missing option "+k))
            return None
    clean = lambda s: re.sub(r"\s+"," ",s).strip()
    return [q["sec"], q["obj"], q["cod"], clean(stem), clean(opts["A"]), clean(opts["B"]), clean(opts["C"]), clean(opts["D"]), answer, clean(norma), clean(ref)]

good=[]
for q in rows:
    r = parse(q)
    if r: good.append(r)
print("parsed", len(rows), "good", len(good), "problems", len(problems))
for p in problems[:20]: print(p)
from collections import Counter
print(Counter(r[0] for r in good))
with open(os.path.join("data","questions.tsv"),"w",encoding="utf-8",newline="\n") as out:
    for r in good:
        out.write("\t".join(x.replace("\t"," ") for x in r)+"\n")
print("bytes", os.path.getsize("data/questions.tsv"))
