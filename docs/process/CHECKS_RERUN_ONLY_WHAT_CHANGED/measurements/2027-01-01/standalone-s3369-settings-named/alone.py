# Finds which settings files two crates' tests need: runs copies of the test programs against a scratch copy of the tree that lacks the others.
import glob,os,shutil,subprocess,re
R='/karo/.worktrees/b5'; T='/tmp/s3369-tree-cop'; assert len(R)==len(T)
def run(c,keep,label):
    shutil.rmtree(T,ignore_errors=True); os.makedirs(T+'/rust/gate/crates')
    shutil.copytree(f'{R}/rust/gate/crates/{c}',f'{T}/rust/gate/crates/{c}')
    e='rust/guard/shared/queue/src/builder_queue/policy'; shutil.copytree(f'{R}/{e}',f'{T}/{e}')
    os.mkdir(T+'/.settings'); open(T+'/.git','w').write('gitdir: /karo/.git/worktrees/s3369-none\n')
    for f in ('rust/Cargo.toml','rust/names-in-tests.toml'): shutil.copy(f'{R}/{f}',f'{T}/{f}')
    for k in keep:
        os.makedirs(os.path.dirname(f'{T}/.settings/{k}'),exist_ok=True); s,d=f'{R}/.settings/{k}',f'{T}/.settings/{k}'
        (shutil.copytree if os.path.isdir(s) else shutil.copy)(s,d)
    b=max((f for f in glob.glob(f'/ext/builds/b5/debug/deps/karo_gate_{c}-*') if '.' not in os.path.basename(f)),key=os.path.getmtime)
    data=open(b,'rb').read(); n=data.count(R.encode()); p=f'/tmp/standalone-s3369-bin-{c}'
    open(p,'wb').write(data.replace(R.encode(),T.encode())); os.chmod(p,0o755)
    o=subprocess.run([p],cwd=f'{T}/rust/gate/crates/{c}',env={**os.environ,'CARGO_MANIFEST_DIR':f'{T}/rust/gate/crates/{c}'},capture_output=True,text=True,timeout=55)
    t=o.stdout+o.stderr
    print(f'{label} [{n} paths]:',*re.findall(r'test result: [^;]*; \d+ failed',t),*re.findall(r'^test (\S+) \.\.\. FAILED',t,re.M),sep='\n   ',flush=True)
# the crate trials needs the real checkout's place: alone.sh
N='project/names.toml'
run('pace',['pace.json',N],'pace, pace.json and names.toml')
run('pace',['pace.json'],'pace, pace.json')
run('process_review',[N],'process_review, names.toml')
run('process_review',[],'process_review, none')
shutil.rmtree(T)
