import re, glob, json
out = {}
for f in glob.glob('src/*.rs'):
    t = open(f).read()
    for m in re.finditer(r'^\s*pub fn (\w+)\s*(<[^>]*>)?\s*\((.*?)\)\s*(->\s*[^{;]*?)?\s*(?:where[^{]*)?\{', t, re.M | re.S):
        sig = re.sub(r'\s+', ' ', m.group(0)[:-1]).strip()
        out.setdefault(m.group(1), []).append((f, sig))
json.dump(out, open('.scratch/sigs.json', 'w'), indent=0)
for k, v in out.items():
    for f, s in v:
        print(f, s)
