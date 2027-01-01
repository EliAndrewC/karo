# writes the plan reviewer's page with the tried step into each clone of the arm named, and says how many lines differ from today's page
import glob,sys
today=open('/karo/.worktrees/light2/.claude/agents/plan-review.md').read()
step='''8. **Look for what else meets the thing changed.** For each thing the change touches (a figure, a file, a command, a function, a state), find by a
   search of the tree every other caller, reader or case that meets it, and name them. Rule on each one that the section leaves out: where the
   change leaves it wrong, or it makes the change go wrong, that is NOT LEGITIMATE, with its harm. This look too may go past what an answer names.
'''
old='8. **An accepted requirement that the section departs from**'
assert today.count(old)==1
for p in sorted(glob.glob(sys.argv[1]+'/*/*/.claude/agents/plan-review.md')):
    t=open(p).read(); head,body=t.split('\n---\n',1); h,b=today.split('\n---\n',1)
    assert body==b,p
    open(p,'w').write(head+'\n---\n'+body.replace(old,step+old.replace('8.','9.',1))); print(p.split('/')[-5],'step in')
