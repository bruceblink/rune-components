"""Future G3/G4 gate. Requires actual product lockfiles and an immutable component release commit."""
import argparse,json,pathlib,tomllib,re
def validate(lock, policy):
    if policy.get('rune_components_release_status') != 'released':
        raise ValueError('component is not formally released')
    return validate_sources(lock, policy, policy.get('rune_components_git_commit'))
def validate_sources(lock, policy, component_commit):
    packages=lock.get('package',[])
    rune_commit=policy['rune_commit']
    if not component_commit or not re.fullmatch(r'[0-9a-f]{40}',component_commit):
        raise ValueError('component commit is not frozen')
    def one(name, version=None, commit=None, url=None):
        found=[p for p in packages if p['name']==name]
        if len(found)!=1: raise ValueError(f'{name}: expected exactly one package, got {len(found)}')
        p=found[0]
        if version and p['version']!=version: raise ValueError(f'{name}: version mismatch')
        if p.get('source') != f'git+{url}?rev={commit}#{commit}':
            raise ValueError(f'{name}: immutable source mismatch')
        return p
    rune=one('rune',policy['rune_version'],rune_commit,policy['rune_git_url'])
    core=one('rune-kit-core',policy['rune_version'],rune_commit,policy['rune_git_url'])
    if rune['source']!=core['source']: raise ValueError('Rune and Kit Core sources differ')
    library=one('rune-components',policy['rune_components_version'],component_commit,policy['rune_components_git_url'])
    contracts=one('rune-component-contracts',policy['rune_components_version'],component_commit,policy['rune_components_git_url'])
    if library['source']!=contracts['source']: raise ValueError('component and contracts sources differ')
    return rune['source'],library['source']
def main():
    p=argparse.ArgumentParser()
    p.add_argument('siftivra',type=pathlib.Path)
    p.add_argument('roamsend',type=pathlib.Path)
    p.add_argument('--policy',type=pathlib.Path,default=pathlib.Path(__file__).resolve().parents[1]/'compatibility-policy.json')
    a=p.parse_args()
    policy=json.loads(a.policy.read_text())
    s,r=(validate(tomllib.loads(x.read_text()),policy) for x in (a.siftivra,a.roamsend))
    if s!=r: raise SystemExit('FAIL: the products resolve different sources')
    print('PASS: both consumer locks resolve identical immutable Rune and component sources')
if __name__=='__main__': main()
