"""Collect device-local evidence; never turn process success into native acceptance."""
import argparse, hashlib, json, os, pathlib, platform, subprocess, time
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parents[1]
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def git(p,*args): return subprocess.check_output(['git','-C',str(p),*args],text=True).strip()
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary',required=True,type=pathlib.Path)
    p.add_argument('--out',required=True,type=pathlib.Path)
    p.add_argument('--mode',choices=['window','perf'],default='window')
    p.add_argument('--rate',type=int,choices=[10,60],default=10)
    p.add_argument('--runs',type=int,default=1)
    p.add_argument('--product',choices=['sift','roam'],default='sift')
    p.add_argument('--theme',choices=['light','dark'],default='light')
    p.add_argument('--locale',choices=['en','zh-Hans','zh-Hant','ja'],default='en')
    a=p.parse_args()
    if not 1<=a.runs<=10: p.error('--runs must be 1..10')
    binary=a.binary.resolve(strict=True)
    policy=json.loads((ROOT/'compatibility-policy.json').read_text())
    component_head=git(ROOT,'rev-parse','HEAD')
    if policy['rune_components_release_status']=='released':
        assert component_head==policy['rune_components_git_commit']
    assert not git(ROOT,'status','--porcelain','--untracked-files=no')
    from verify_baseline import validate_graph
    graph=json.loads(subprocess.check_output(['cargo','metadata','--format-version','1','--locked'],cwd=ROOT,text=True))
    validate_graph(graph,policy)
    a.out.mkdir(parents=True,exist_ok=False)
    env={k:v for k,v in os.environ.items() if not k.startswith(('GALLERY_','RUNE_'))}
    env.update(GALLERY_STORY='components',GALLERY_PRODUCT=a.product,GALLERY_THEME=a.theme,GALLERY_LOCALE=a.locale)
    if a.mode=='perf':
        env.update(GALLERY_PERF_HZ=str(a.rate),RUNE_GPU_LOG='1')
    receipt={'utc':datetime.now(timezone.utc).isoformat(),'os':platform.system(),'os_release':platform.release(),'arch':platform.machine(),'cpu':platform.processor(),'logical_cpu':os.cpu_count(),'display_env':bool(os.getenv('DISPLAY')),'wayland_env':bool(os.getenv('WAYLAND_DISPLAY')),'rune_commit':policy['rune_commit'],'components_commit':component_head,'version':policy['rune_components_version'],'lock_sha256':sha(ROOT/'Cargo.lock'),'binary_sha256':sha(binary),'mode':a.mode,'rate':a.rate if a.mode=='perf' else None,'product':a.product,'theme':a.theme,'locale':a.locale,'runs':[],'manual_review':{'physical_device':None,'gpu':None,'display_scale':None,'ime':None,'visual':None,'accessibility':None,'input_to_display_latency':None,'cpu_gpu_memory_measurement':None,'reviewer':None},'status':'BLOCKED'}
    for n in range(a.runs):
        fname=f'run-{n+1}.log'
        framepath=(a.out/f'frames-{n+1}.jsonl').resolve()
        if a.mode=='perf': env['RUNE_FRAME_LOG']=str(framepath)
        start=time.monotonic()
        with (a.out/fname).open('wb') as f:
            try:
                r=subprocess.run([str(binary),'--native'],env=env,stdout=f,stderr=subprocess.STDOUT,timeout=35 if a.mode=='perf' else 900)
                code=r.returncode
            except subprocess.TimeoutExpired: code='TIMEOUT'
            except OSError as e:
                f.write(str(e).encode()); code='OS_ERROR'
        log=(a.out/fname).read_text(errors='replace')
        samples=sum(x.startswith('native_workload_sample,') for x in log.splitlines())
        ends=sum(x.startswith('native_workload_end,') for x in log.splitlines())
        frames=0
        if framepath.is_file():
            try:
                records=[json.loads(x) for x in framepath.read_text().splitlines() if x.strip()]
                frames=len(records) if all(isinstance(x,dict) for x in records) else 0
            except (ValueError,OSError): pass
        receipt['runs'].append({'frame_records':frames,'frame_log':framepath.name if framepath.is_file() else None,'frame_sha256':sha(framepath) if framepath.is_file() else None,'exit':code,'duration_s':round(time.monotonic()-start,3),'log':fname,'sha256':sha(a.out/fname),'workload_samples':samples,'workload_end_markers':ends})
    if all(x['exit']==0 and (a.mode=='window' or x['workload_samples']>0 and x['workload_end_markers']==1 and x['frame_records']>0) for x in receipt['runs']):
        receipt['status']='MANUAL_REVIEW_REQUIRED'
    (a.out/'receipt.json').write_text(json.dumps(receipt,ensure_ascii=False,indent=2)+'\n')
    return 0 if receipt['status']=='MANUAL_REVIEW_REQUIRED' else 1
if __name__=='__main__': raise SystemExit(main())
