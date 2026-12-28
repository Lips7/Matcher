from pathlib import Path
p=Path(__file__).parent/'joint.py'
s=p.read_text().replace('joint/','diverse/').replace('joint.sha','diverse.sha').replace('anchor-general','anchor-diverse')
s=s[:s.index('    for label,')]+'''    for label in ['exclude','singleton','counted','inverted']:
        rules=[]
        for i in range(256):
            common=words[i//32]
            other=words[16+i]
            if label=='exclude':rule=other+'~'+common
            elif label=='singleton':rule=other if i%7==0 else other+'~'+common
            elif label=='counted':rule=common+'&'+other+'{2,}'+('~'+words[3072+i] if i%4==0 else '')
            else:rule=other+'&'+common+('~'+words[3072+i] if i%4==0 else '')
            rules.append(rule)
'''+s[s.index('        for size'):]
s=s.replace("'is_match','find_any','match_ids_into'","'is_match','batch_is_match','match_ids_into'")
exec(compile(s,p,'exec'))
