"""What a log of `arena balance` or `arena teams` says: win rate, soldiers and special units of every civilization, pooled over logs.
  cargo run --release -p sim --bin arena -- balance 8 FIRST --log b.jsonl; python3 tools/balance.py b.jsonl [MORE...]
Give every round maps nobody has tuned for yet (FIRST counts them). Each civilization should win 49 to 51%, and no pairing outside 42 to 58%;
eight rounds leave a noise of about 2.2 points in the win rate of one civilization, so do not chase less than that."""
import json,sys,re,os,collections as C
U=dict(re.findall(r'name: "(\w+)", set: "\w+", unique: (\w+)',open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"../crates/sim/src/data.rs")).read()))
M=[json.loads(l) for f in sys.argv[1:] for l in open(f)]
w=C.defaultdict(list); m=C.defaultdict(C.Counter); army=C.defaultdict(list); tot=C.Counter()
for x in M:
    for s in x['seats']:
        c=s['civ']; w[c].append(.5 if x['winner'] is None else float(s['team']==x['winner'])); m[c].update(s['made']); tot.update(s['made'])
n=len(M)*2
print(len(M),'matches; in 42-58:',sum(.42<=sum(v)/len(v)<=.58 for v in w.values()),' in 49-51:',sum(.49<=sum(v)/len(v)<=.51 for v in w.values()),' spread',round((sum((sum(v)/len(v)-.5)**2 for v in w.values())/len(w))**.5*100,1), ' noise alone',round(50/(n/len(w))**.5,1))
print('per player:',', '.join(f'{k} {v/n:.1f}' for k,v in tot.most_common(20)))
for c,v in sorted(w.items(),key=lambda t:-sum(t[1])/len(t[1])):
    k=len(v); print(f"{c:11}{100*sum(v)/k:5.1f}  {U[c]:16}{m[c][U[c]]/k:5.1f} | "+', '.join(f'{a} {b/k:.0f}' for a,b in m[c].most_common(10) if a not in('Villager','Sheep','FishingShip',U[c])))
