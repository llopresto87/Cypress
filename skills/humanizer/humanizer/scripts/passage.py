"""Show one verified training example for a named writing problem. Offline."""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INDEX = {'en': {'comparison': 1, 'uncertainty': 2, 'exception': 3, 'challenge': 4, 'subtext': 5, 'accumulation': 6, 'dialogue': 7, 'request': 8, 'explanation': 9}}

def example(language, problem, index):
    source = ROOT/'references/corpus-observations.json'
    oid = 'O%02d' % INDEX[language][problem]
    obs = next(o for o in json.loads(source.read_text(encoding='utf-8'))['observations'] if o['id']==oid)
    if index not in range(1,len(obs['sample_ids'])+1):
        raise ValueError('Example number outside the available range for this problem')
    sid = obs['sample_ids'][index-1]
    with (ROOT/'assets/training-excerpts.jsonl').open(encoding='utf-8') as f:
        item = next(r for r in map(json.loads, f) if r['id']==sid)
    evidence = [e for e in obs['evidence'] if e['sample_id']==sid]
    valid = (item['split']=='train' and item['language']==language==obs['language']
             and hashlib.sha256(item['text'].encode('utf-8')).hexdigest()==item['text_sha256']
             and evidence and all(e['text_sha256']==item['text_sha256'] and e['excerpt'] in item['text'] for e in evidence))
    if not valid:
        raise ValueError('Source or evidence verification failed')
    return {'observation':oid,'problem':problem,'number':index,'available':len(obs['sample_ids']),
            'example':{k:item[k] for k in ['id','language','author','title','text','source_url','text_sha256']},
            'evidence':[e['excerpt'] for e in evidence],
            'observation_across_examples':obs['claim'],'function_across_examples':obs['function']}

def main():
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument('language',choices=sorted(INDEX))
    cli.add_argument('problem',nargs='?')
    cli.add_argument('--number',type=int,default=1)
    a=cli.parse_args()
    if a.problem is None:
        print(' '.join(INDEX[a.language]))
        return
    if a.problem not in INDEX[a.language]:
        cli.error('Choose one of '+', '.join(INDEX[a.language]))
    try:
        print(json.dumps(example(a.language,a.problem,a.number),indent=2,ensure_ascii=False))
    except (ValueError,StopIteration) as exc:
        cli.error(str(exc) or 'Missing observation or source')

if __name__=='__main__':
    main()
