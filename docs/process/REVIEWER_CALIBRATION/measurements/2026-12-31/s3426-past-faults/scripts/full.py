# turns the second-look bundles of the prepared cases into a first look at the same text, and hides the earlier rounds
import glob,re,os
D='/ext/builds/scratch/standalone-s3426-trial/'
for m in sorted(glob.glob(D+'*/inputs/*/MANIFEST.md')):
    t=open(m).read(); c=m[len(D):].split('/')[0]
    n=re.sub(r'A SECOND LOOK, whatever else this page asks\..*?no other answer\.\n','',t,flags=re.S)
    e=os.path.dirname(m)+'/earlier.md'; was=len(open(e).read())
    if n!=t: open(m,'w').write(n); open(e,'w').write('# Each changed block\'s text when last judged, with that verdict\n\nnone: these blocks were never judged\n')
    print(c,'second look taken out' if n!=t else 'first look', 'left' if 'SECOND LOOK' in n else '', was)
