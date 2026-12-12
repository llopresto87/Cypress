"""Inspect prose breaks and compare punctuation-only revisions. Offline."""
import argparse
import json
import re
import unicodedata
from collections import Counter
from difflib import SequenceMatcher
from pathlib import Path
from prose_tools import sentence_lengths, words

BREAK = re.compile(r'\n[ \t]*\n+')
LEX = re.compile(r"\w+(?:[’'ʼ‑‐-]\w+)*",re.UNICODE)
PROTECTED = re.compile(
    r'https?://[^\s<>"«»]+|[\w.+-]+@[\w.-]+\.\w+|'
    r'(?:[<>≤≥]=?\s*)?(?:[€£$+−-]\s*)?(?:\d+(?:[./:,–—−-]\d+)*|(?<!\w)[.,]\d+)(?:\s?[%€£$°])?|'
    r'\x60[^\x60\n]+\x60|\b[\w-]+\.(?:docx?|xlsx?|csv|txt|wav|py|pdf|zip|json|html|png|jpe?g)\b',
    re.I)
MARKS = {',':'comma','.':'period',':':'colon',';':'semicolon','?':'question',
         '!':'exclamation','…':'ellipsis','—':'em_dash','–':'en_dash',
         '(':'open_parenthesis',')':'close_parenthesis'}
def norm(t):
    return unicodedata.normalize('NFC',t.replace('\r\n','\n').replace('\r','\n'))
def details(t):
    t=norm(t)
    parts=[x.strip() for x in BREAK.split(t) if x.strip()]
    result=[]
    for i,p in enumerate(parts,1):
        w=words(p)
        result.append(dict(paragraph=i,words=len(w),sentences_approx=sentence_lengths(p),
                           first=' '.join(w[:4]),last=' '.join(w[-4:]),hard_breaks=p.count('\n')))
    return dict(words=len(words(t)),paragraphs=result,
                raw_marks=dict(Counter(MARKS[c] for c in t if c in MARKS)),
                note='Plain text. Blank lines separate paragraphs. Sentence lengths are estimates. Raw marks include digits, dialogue and abbreviations. No length or count is an ideal.')
def split(t):
    units=[];gaps=[];start=0
    for m in LEX.finditer(t):
        gaps.append(t[start:m.start()]);units.append(m.group());start=m.end()
    gaps.append(t[start:])
    return units,gaps
def auto(t):
    items=[]
    for m in PROTECTED.finditer(t):
        s=m.group()
        if s.lower().startswith(('http://','https://')):s=s.rstrip('.,!?);:’”')
        items.append(s)
    # Treat currency, arithmetic and other nonpunctuation symbols as protected.
    return [items,[c for c in t if unicodedata.category(c).startswith('S')],
            re.findall(r'(?<=\d)\s*[–—−-]\s*(?=\d)',t)]
def compare(before,after,protect=(),exact_case=False):
    a,b=map(norm,(before,after))
    w,g=split(a);v,h=split(b)
    aa=[x.lower() for x in w];bb=[x.lower() for x in v]
    ordered=aa==bb
    literals=[dict(text=s,before=before.count(s),after=after.count(s)) for s in protect]
    literal_ok=all(x['text'] and x['before']>0 and x['before']==x['after'] for x in literals)
    pa,pb=auto(a),auto(b)
    result=dict(same_words_ignoring_case=ordered,automatic_literals_match=pa==pb,
                exact_literals=literals,exact_literals_present_and_counts_match=literal_ok)
    if pa!=pb:result['inspect_literals']={'before':pa,'after':pb}
    if ordered:
        result['boundaries']=[dict(after_word=i,left=' '.join(w[max(0,i-3):i]),
                      right=' '.join(w[i:i+3]),before=old,after=new)
                 for i,(old,new) in enumerate(zip(g,h)) if old!=new]
        result['case_changes']=[dict(word=i+1,before=x,after=y) for i,(x,y) in enumerate(zip(w,v)) if x!=y]
    else:
        result['changed_words']=[dict(start_word=i+1,before=w[i:j],after=v[k:l])
            for op,i,j,k,l in SequenceMatcher(None,aa,bb,autojunk=False).get_opcodes() if op!='equal']
    result['mechanical_checks_pass']=ordered and literal_ok and pa==pb and (not exact_case or w==v)
    result['review']='Read case changes and each altered boundary for meaning, voice, quotation scope and speaker. A pass cannot establish any of these. Name fragile strings explicitly with --protect.'
    return result
def main():
    cli=argparse.ArgumentParser(description=__doc__)
    sub=cli.add_subparsers(dest='mode',required=True)
    p=sub.add_parser('map')
    p.add_argument('text',type=Path)
    p=sub.add_parser('check')
    p.add_argument('before',type=Path)
    p.add_argument('after',type=Path)
    p.add_argument('--protect',action='append',default=[])
    p.add_argument('--exact-case',action='store_true')
    args=cli.parse_args()
    def load(f):return f.read_text(encoding='utf-8')
    try:
        if args.mode=='map':result=details(load(args.text))
        else:result=compare(load(args.before),load(args.after),args.protect,args.exact_case)
    except (OSError,UnicodeError) as e:cli.error(str(e))
    print(json.dumps(result,ensure_ascii=False,indent=2))
    if args.mode=='check' and not result['mechanical_checks_pass']:raise SystemExit(1)
if __name__=='__main__':main()
