"""Raw samples, nearest-rank percentiles, no claims about GPU or realtime wall scheduling."""
import collections,csv,json,math,pathlib,statistics
p=pathlib.Path(__file__).resolve().parents[1]
groups=collections.defaultdict(list)
for line in (p/'evidence/perf-raw.csv').read_text().splitlines():
 if line.startswith('sample,'):
  _,work,variant,block,i,us=line.split(',')
  groups[work,variant].append(int(us))
out=[]
for (work,variant),samples in sorted(groups.items()):
 n=len(samples); expected=30 if work=='create' else 360
 assert n==expected,(work,variant,n)
 s=sorted(samples)
 row={'workload':work,'implementation':variant,'samples':n,'p50_us':statistics.median(s),'p95_us':s[math.ceil(.95*n)-1],'p99_us':s[math.ceil(.99*n)-1],'min_us':s[0],'max_us':s[-1]}
 out.append(row); print(row)
assert len(out)==9
(p/'evidence/perf-summary.json').write_text(json.dumps(out,indent=2)+'\n')
