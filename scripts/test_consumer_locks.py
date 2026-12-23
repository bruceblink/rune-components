import unittest,copy
from check_consumer_locks import validate
R='a'*40; C='b'*40
POLICY={'rune_commit':R,'rune_version':'0.0.1','rune_git_url':'https://example.invalid/rune','rune_components_git_url':'https://example.invalid/components','rune_components_git_commit':C,'rune_components_version':'0.1.0','rune_components_release_status':'released'}
LOCK={'package':[{'name':n,'version':v,'source':f'git+https://example.invalid/{repo}?rev={sha}#{sha}'} for n,v,repo,sha in [
    ('rune','0.0.1','rune',R),('rune-kit-core','0.0.1','rune',R),
    ('rune-components','0.1.0','components',C),('rune-component-contracts','0.1.0','components',C)]]}
class Gate(unittest.TestCase):
    def test_one_source(self): self.assertEqual(validate(LOCK,POLICY),validate(LOCK,POLICY))
    def test_wrong_pin(self):
        bad=copy.deepcopy(LOCK);bad['package'][0]['source']=bad['package'][0]['source'].replace(R,'c'*40)
        with self.assertRaises(ValueError): validate(bad,POLICY)
    def test_duplicate(self):
        bad=copy.deepcopy(LOCK);bad['package'].append(bad['package'][0])
        with self.assertRaises(ValueError): validate(bad,POLICY)
    def test_component_version(self):
        bad=copy.deepcopy(LOCK);bad['package'][2]['version']='0.2.0'
        with self.assertRaises(ValueError): validate(bad,POLICY)
    def test_wrong_repository(self):
        bad=copy.deepcopy(LOCK);bad['package'][0]['source']=bad['package'][0]['source'].replace('example.invalid','other.invalid')
        with self.assertRaises(ValueError): validate(bad,POLICY)
    def test_unreleased_gate(self):
        with self.assertRaises(ValueError): validate(LOCK,{**POLICY,'rune_components_release_status':'unreleased'})
        with self.assertRaises(ValueError): validate(LOCK,{**POLICY,'rune_components_git_commit':None})
if __name__=='__main__': unittest.main()
