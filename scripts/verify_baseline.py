"""Verify the actual locked Git source graph, not product production integration."""
import argparse, json, pathlib, subprocess, tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
def expected_source(url, rev):
    return f"git+{url}?rev={rev}#{rev}"
def validate_graph(data, policy):
    names = ['rune', 'rune-kit-core', 'rune-components', 'rune-component-contracts']
    result = {}
    src = expected_source(policy['rune_git_url'], policy['rune_commit'])
    for name in names:
        matches = [p for p in data['packages'] if p['name'] == name]
        if len(matches) != 1:
            raise ValueError(f'{name}: expected one package, got {len(matches)}')
        p = matches[0]
        expected = (policy['rune_version'], src) if name in names[:2] else (policy['rune_components_version'], None)
        if (p['version'], p['source']) != expected:
            raise ValueError(f'{name}: source/version mismatch')
        if name in names[2:]:
            manifest = ROOT / 'crates' / ('components' if name == 'rune-components' else 'contracts') / 'Cargo.toml'
            if pathlib.Path(p['manifest_path']).resolve() != manifest.resolve():
                raise ValueError(f'{name}: unexpected local component source')
        result[name] = (p['version'], p['source'], p['manifest_path'])
    # Every Git package in this workspace must originate at the one Rune revision.
    for p in data['packages']:
        if (p['source'] or '').startswith('git+') and p['source'] != src:
            raise ValueError(f"unexpected git source: {p['name']}: {p['source']}")
    return result

def metadata(root, target, offline):
    cmd = ['cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', target]
    if offline: cmd.append('--offline')
    return json.loads(subprocess.check_output(cmd, cwd=root, text=True))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--target')
    parser.add_argument('--offline', action='store_true')
    parser.add_argument('--consumers', action='store_true')
    args = parser.parse_args()
    if not args.target:
        version = subprocess.check_output(['rustc','-vV'],text=True)
        args.target = next(x.split(': ',1)[1] for x in version.splitlines() if x.startswith('host: '))
    policy = json.loads((ROOT/'compatibility-policy.json').read_text())
    m = tomllib.loads((ROOT/'Cargo.toml').read_text())
    for crate in ('rune','rune-kit-core'):
        d = m['workspace']['dependencies'][crate]
        if (d.get('git'), d.get('rev')) != (policy['rune_git_url'], policy['rune_commit']) or 'path' in d:
            raise ValueError(f'{crate}: not the exact Git manifest pin')
    result = validate_graph(metadata(ROOT,args.target,args.offline),policy)
    for name, (v, source, _) in result.items():
        print(name,v,source or 'workspace')
    if args.consumers:
        for name, directory, source_dir in [('Siftivra','siftivra','siftivra'),('RoamSend','roamsend','roamsend-pr9')]:
            product = ROOT.parent/'source'/source_dir
            head = subprocess.check_output(['git','-C',str(product),'rev-parse','HEAD'],text=True).strip()
            if head != policy['consumers'][name]['probe_source_commit']:
                raise ValueError(f'{name}: product checkout mismatch')
            subprocess.run(['git','-C',str(product),'diff','--exit-code','HEAD','--'],check=True,stdout=subprocess.DEVNULL)
            if validate_graph(metadata(ROOT/'integration'/directory,args.target,args.offline),policy) != result:
                raise ValueError(f'{name}: consumer graph mismatch')
            print(name,'PASS: same exact source graph (probe only)')
    print('PASS: immutable Rune Git revision and single local component source; no production migration')
if __name__ == '__main__': main()
