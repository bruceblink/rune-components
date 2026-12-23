"""Rune CPU renderer reference visual evidence, not OS-native screenshots."""
import os,sys,subprocess,pathlib
root=pathlib.Path(__file__).resolve().parents[1]
bin=pathlib.Path(sys.argv[1]).resolve()
out=root/'evidence/visual'
out.mkdir(parents=True,exist_ok=True)
with (out/'results.txt').open('w', encoding='utf-8') as result:
    for locale in ['en','zh-Hans','zh-Hant','ja']:
        for product in ['sift','roam']:
            for theme in ['dark','light']:
                for story,width,scale in [('full',320,1),('verified',390,2)]:
                    name=f'{locale}_{product}_{theme}_{story}'
                    env={**os.environ,'RUNE_CPU_FIRST':'only','GALLERY_STORY':'components','GALLERY_PRODUCT':product,'GALLERY_THEME':theme,'GALLERY_LOCALE':locale,'GALLERY_PROGRESS':story,'GALLERY_INPUT':'editable','GALLERY_INTENT':'primary'}
                    for key in ('GALLERY_PERF_HZ','GALLERY_BUTTON_SIZE','GALLERY_INPUT_WIDTH','GALLERY_INPUT_SAMPLE','GALLERY_BUSY','GALLERY_DISABLED','GALLERY_TOGGLED','GALLERY_DENSITY','GALLERY_LARGER_TEXT','GALLERY_HIGH_CONTRAST','GALLERY_REDUCED_MOTION'):
                        env.pop(key,None)
                    with (out/f'{name}.log').open('w') as log:
                        proc=subprocess.run([str(bin),'--native','--snap',str(out/f'{name}.png'),'--tree',str(out/f'{name}.json'),'--size',f'{width}x300','--scale',str(scale),'--settle'],env=env,stdout=log,stderr=subprocess.STDOUT,timeout=30)
                    print(name,proc.returncode,file=result,flush=True)
                    if proc.returncode: raise SystemExit(proc.returncode)
