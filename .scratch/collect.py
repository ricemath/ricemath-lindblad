import re, json, sys, os
sys.path.insert(0, ".scratch")
from examples import EXAMPLES
log = open(".scratch/t.log").read()
back = {n.replace("::", "_").lower(): n for n in EXAMPLES}
out = {}
if os.path.exists(".scratch/outputs.json"):
    out = json.load(open(".scratch/outputs.json"))
for m in re.finditer(r"@@(\w+)@@\n(.*?)@@END@@", log, re.S):
    out[back.get(m.group(1), m.group(1))] = m.group(2)
json.dump(out, open(".scratch/outputs.json", "w"), indent=1)
print(len(out))
for k, v in out.items():
    print(k, repr(v))
