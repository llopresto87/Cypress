"""Locate shared wording outside a brief. Offline, read-only, no quality score."""
import argparse
import json
import re
import unicodedata
from itertools import combinations
from pathlib import Path

def words(text):
    return re.findall(r'[^\W_]+', unicodedata.normalize('NFC', text).casefold())

def windows(tokens, width):
    for i in range(len(tokens) - width + 1):
        yield i, tuple(tokens[i:i + width])

def locate(brief, pieces, width=5):
    """Return overlapping runs of shared windows and numbers as reading aids."""
    if width < 2 or len(pieces) < 2 or any(not words(x) for x in [brief, *pieces]):
        raise ValueError('Provide a nonempty brief, at least two nonempty texts and width >= 2.')
    source = words(brief)
    supplied = {w for _, w in windows(source, width)}
    tokenized = [words(x) for x in pieces]
    result = []
    for a, b in combinations(range(len(pieces)), 2):
        left, right = tokenized[a], tokenized[b]
        common = {w for _, w in windows(left, width)} & {w for _, w in windows(right, width)}
        common -= supplied
        def spans(seq):
            rows = []
            for i, w in windows(seq, width):
                if w not in common:
                    continue
                if rows and i < rows[-1][1]:
                    rows[-1][1] = i + width
                else:
                    rows.append([i, i + width])
            return [dict(start_word=i+1, end_word=j, text=' '.join(seq[i:j])) for i, j in rows]
        extra = sorted(s for s in set(left).intersection(right).difference(source) if s.isdecimal())
        result.append(dict(pair=[a+1, b+1], left=spans(left), right=spans(right), numbers=extra))
    return result

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('brief', type=Path)
    parser.add_argument('texts', nargs='+', type=Path)
    parser.add_argument('--words', type=int, default=5)
    args = parser.parse_args()
    try:
        result = locate(args.brief.read_text(encoding='utf-8'),
                        [p.read_text(encoding='utf-8') for p in args.texts], args.words)
    except (ValueError, OSError) as exc:
        parser.error(str(exc))
    print(json.dumps(result, ensure_ascii=False, indent=2))
if __name__ == '__main__':
    main()
