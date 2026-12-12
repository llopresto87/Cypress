#!/usr/bin/env python3
"""Descriptive prose features, training-example retrieval, and overlap checks.

No output of this script is a probability of human authorship or a quality score.
Standard library only. Sentence boundaries are approximate.
"""
import argparse
import collections
import difflib
import json
import math
import pathlib
import random
import re
import statistics
import unicodedata

TOKEN = re.compile(r"[^\W\d_]+(?:[’'\-][^\W\d_]+)*|\d+(?:[.,]\d+)*", re.UNICODE)
ABBREVIATIONS = re.compile(r"\b(Sig|Sigg|Dott|Dott\.ssa|Prof|Prof\.ssa|Ing|Avv|ecc|cfr|vol|pag|cap|art|fig|tel)\.", re.I)


def words(text):
    return TOKEN.findall(unicodedata.normalize('NFC', text))


def sentence_lengths(text):
    protected = ABBREVIATIONS.sub(lambda m: m.group(0)[:-1] + '\u2024', text)
    protected = re.sub(r'\b([A-ZÀ-Ü])\.(?=\s*[A-ZÀ-Ü])', lambda m: m.group(1) + '\u2024', protected)
    chunks = re.split(r'[.!?]+[\"”’»\)\]]*(?:\s+|$)', protected)
    return [len(words(s)) for s in chunks if words(s)]


def profile(text):
    tokens = words(text)
    n = len(tokens)
    lengths = sentence_lengths(text)
    paragraphs = [p for p in re.split(r'\n\s*\n', text.strip()) if p.strip()]
    folded = [w.casefold() for w in tokens]
    window = min(50, n)
    mattr = (statistics.mean(len(set(folded[i:i + window])) / window
                            for i in range(n - window + 1)) if window else 0)
    mean = statistics.mean(lengths) if lengths else 0
    std = statistics.pstdev(lengths) if lengths else 0
    per_k = 1000 / n if n else 0
    return {
        'words': n,
        'paragraphs': len(paragraphs),
        'sentences_approx': len(lengths),
        'sentence_mean': round(mean, 4),
        'sentence_median': round(statistics.median(lengths), 4) if lengths else 0,
        'sentence_cv': round(std / mean, 4) if mean else 0,
        'sentence_max': max(lengths, default=0),
        'paragraph_mean_words': round(n / len(paragraphs), 4) if paragraphs else 0,
        'mattr_50': round(mattr, 4),
        'semicolon_per_1000_words': round(text.count(';') * per_k, 4),
        'colon_per_1000_words': round(text.count(':') * per_k, 4),
        'dash_per_1000_words': round(len(re.findall(r'—|–|--', text)) * per_k, 4),
        'question_per_1000_words': round(text.count('?') * per_k, 4),
        'exclamation_per_1000_words': round(text.count('!') * per_k, 4),
    }


def quantile(values, q):
    if not values:
        return None
    values = sorted(values)
    i = (len(values) - 1) * q
    lo, hi = math.floor(i), math.ceil(i)
    return round(values[lo] + (values[hi] - values[lo]) * (i - lo), 4)


def summarize(rows):
    metrics = [r.get('features') or profile(r['text']) for r in rows]
    return {
        'n': len(rows),
        'authors': len({r.get('author') for r in rows}),
        'works': len({r.get('source_id') for r in rows}),
        'total_words': sum(m['words'] for m in metrics),
        'features': {key: {'p10': quantile([m[key] for m in metrics], .1),
                           'median': quantile([m[key] for m in metrics], .5),
                           'p90': quantile([m[key] for m in metrics], .9)}
                     for key in metrics[0]} if metrics else {},
    }


def ngrams(tokens, n):
    return {tuple(tokens[i:i + n]) for i in range(len(tokens) - n + 1)}


def compare(reference, candidate):
    a = [w.casefold() for w in words(reference)]
    b = [w.casefold() for w in words(candidate)]
    match = difflib.SequenceMatcher(None, a, b, autojunk=False).find_longest_match()
    overlaps = {}
    for n in (4, 8):
        x, y = ngrams(a, n), ngrams(b, n)
        overlaps[f'candidate_{n}gram_overlap_fraction'] = round(len(x & y) / len(y), 5) if y else 0
    return {
        'reference': profile(reference), 'candidate': profile(candidate),
        'longest_exact_token_span': match.size,
        'longest_exact_token_span_text': ' '.join(b[match.b:match.b + match.size]),
        **overlaps,
        'interpretation': 'Descriptive only. Overlap can signal copying or memorization; semantic fidelity requires separate review.',
    }


def read_jsonl(path):
    return [json.loads(line) for line in pathlib.Path(path).read_text(encoding='utf-8').splitlines() if line.strip()]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    p = sub.add_parser('profile')
    p.add_argument('text_file')
    p = sub.add_parser('compare')
    p.add_argument('reference_file')
    p.add_argument('candidate_file')
    p = sub.add_parser('select')
    p.add_argument('--language', default='it', choices=['it'])
    p.add_argument('--genre')
    p.add_argument('--words', type=int, default=180)
    p.add_argument('--count', type=int, default=3)
    p.add_argument('--seed', type=int, default=20261209)
    p.add_argument('--corpus', default=str(pathlib.Path(__file__).resolve().parents[1] / 'assets' / 'training-excerpts.jsonl'))
    args = parser.parse_args()
    if args.command == 'profile':
        result = profile(pathlib.Path(args.text_file).read_text(encoding='utf-8'))
    elif args.command == 'compare':
        result = compare(pathlib.Path(args.reference_file).read_text(encoding='utf-8'), pathlib.Path(args.candidate_file).read_text(encoding='utf-8'))
    else:
        if not 1 <= args.count <= 5:
            parser.error('--count must be between 1 and 5')
        rows = [r for r in read_jsonl(args.corpus) if r['language'] == args.language and r['split'] == 'train']
        if args.genre:
            rows = [r for r in rows if r['genre'] == args.genre]
        if not rows:
            parser.error('No training examples match this language and genre; do not silently substitute a different domain.')
        random.Random(args.seed).shuffle(rows)
        rows.sort(key=lambda r: abs(r['features']['words'] - args.words))
        selected, seen = [], set()
        for row in rows:
            if row['author'] not in seen:
                selected.append(row)
                seen.add(row['author'])
            if len(selected) == args.count:
                break
        result = {'warning': 'Historical prose; extract functional choices, not period vocabulary or facts. Training split only.', 'examples': selected}
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
