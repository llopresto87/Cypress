#!/usr/bin/env python3
"""Check project records with the target seed. Never load a plant module.

Default: review only. Exit 0 compatible, 1 needs migration or a decision,
2 refused or incomplete. Apply a reviewed, unblocked proposal to a quiet,
checkpointed plant only. After interruption inspect the external backups
and survey again. The digest binds the diff, it does not confer authority.
"""
import argparse
import difflib
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import stat
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
SEED = HERE.parent
KG = SEED / 'templates/knowledge-graph'
register = runpy.run_path(str(HERE / 'status-register.py'))
migration = runpy.run_path(str(HERE / 'status-migrate.py'))
spec = runpy.run_path(str(KG / 'spec-lint.py'))
grill = runpy.run_path(str(KG / 'grill-lint.py'))
SCHEMA = 'cypress.graft-shapes/1'
FORMS = ('spec', 'adr', 'threat-model', 'data-contract', 'prompt-contract', 'grill')


def sha(data):
    return hashlib.sha256(data).hexdigest()


def form_sources():
    """Track changes to the seed's own forms, independent of plant overrides."""
    names = [f'templates/{kind}.template.md' for kind in FORMS]
    names.append('templates/knowledge-graph/_schema.md')
    return {name: sha((SEED / name).read_bytes()) for name in names}


def changed_forms(base):
    """The steward judges applicability. A template diff cannot authorize an edit."""
    if base:
        ref = subprocess.run(['git', '-C', SEED, 'rev-parse', '--verify', '--end-of-options',
                              base + '^{commit}'], capture_output=True, text=True)
        if not ref.returncode:
            diff = subprocess.run(['git', '-C', SEED, 'diff', '--name-only', '--no-ext-diff',
                                   '--no-textconv', ref.stdout.strip(), '--', *form_sources()],
                                  capture_output=True, text=True)
            if not diff.returncode:
                return diff.stdout.splitlines()
    return None


def fail(exc):
    raise exc


def records(graph):
    """The five lifecycle families and plans of record. Never traverse a link."""
    indexes = spec['SPEC_DIR_EXEMPT']
    exempt = indexes | {name.removesuffix('.md') + '.unfilled.md' for name in indexes}
    for folder, default in {**migration['KIND_DIRS'], **migration['REPORT_ONLY_DIRS'],
                            'plans': 'plan'}.items():
        root = graph / folder
        if not os.path.lexists(root):
            continue
        if root.is_symlink() or not root.is_dir():
            raise ValueError(f'not a local record directory: {root}')
        for parent, dirs, names in os.walk(root, onerror=fail):
            for d in dirs:
                if (Path(parent) / d).is_symlink():
                    raise ValueError(f'linked record directory: {Path(parent) / d}')
            for name in names:
                # Growth may park a collection index under --unfilled --rename.
                # Exempt only the two index names, never a renamed project record.
                if not name.endswith('.md') or name.lower() in exempt:
                    continue
                kind = default
                if folder == 'plans' and name != 'grill.md':
                    if Path(parent).name != 'grill':
                        continue
                    kind = 'increment'
                if folder != 'specs' and (name.startswith('_') or name.endswith('.template.md')):
                    continue
                if folder == 'decisions' and name.lower().startswith('threat-model-'):
                    kind = 'threat-model'
                p = Path(parent) / name
                if not stat.S_ISREG(p.lstat().st_mode):
                    raise ValueError(f'not a regular project record: {p}')
                yield p, kind


def metadata(text):
    try:
        parsed = register['parse_frontmatter'](text)
    except AttributeError as exc:
        raise ValueError('malformed scalar or list in frontmatter') from exc
    if not parsed:
        if text.startswith(('---', '\ufeff')):
            raise ValueError('unreadable frontmatter or byte order mark')
        return {}, {}, text, 1
    head = text[4:text.index('\n---\n', 4)]
    keys = re.findall(r'^([^ \t#:\n][^:\n]*):', head, re.M)
    if len({k.strip() for k in keys}) != len(keys):
        raise ValueError('duplicate frontmatter key')
    return parsed


def validate(kind, text):
    meta, lines, body, first = metadata(text)
    if 'kind' in meta and meta['kind'] != kind:
        raise ValueError('record kind disagrees with its home')
    item = register['Item']('', meta, lines, kind, 'directory',
                            register['_body_statuses'](grill['mask_fences'](body), first))
    if not item.status or isinstance(meta.get('status'), list):
        raise ValueError('missing scalar status')
    findings = register['lint']([item])
    if findings:
        raise ValueError('; '.join(f.message for f in findings))
    if item.body_statuses:
        raise ValueError('status repeated in the body, keep one authoritative value')


def lifecycle(kind, text):
    """Only transport a single, dated value. Do not edit any other paragraph."""
    meta, _, body, _ = metadata(text)
    if 'status' in meta:
        validate(kind, text)
        return text
    if kind not in ('spec', 'adr'):
        raise ValueError('owner must settle the lifecycle and companions for this record')
    # A match inside an example or a later section is not authorization to
    # move it. Match on the original text so offsets survive the edit.
    if kind == 'spec':
        zero = [(s, e) for n, s, e in grill['section_spans'](body) if n == 0]
        if len(zero) != 1:
            raise ValueError('cannot locate one metadata section')
        start, stop = zero[0]
    else:
        start, stop = 0, len(body)
    part = body[start:stop]
    # Refuse even a partially commented or fenced field. A hidden date
    # must not supply a missing date on a visible record.
    masked = grill['mask_fences'](body)
    masked = re.sub(r'<!--.*?(?:-->|\Z)', lambda m: ' ' * len(m[0]), masked, flags=re.S)[start:stop]
    tags = [migration['BULLET_STATUS'], migration['ADR_STATUS_LINE']]
    hits = [m for rx in tags for m in rx.finditer(part)]
    if len(hits) != 1 or masked[hits[0].start():hits[0].end()] != hits[0][0]:
        raise ValueError('need one explicit status outside comments and examples')
    hit = hits[0]
    heading = hit.re is tags[1]
    if heading and kind != 'adr':
        raise ValueError('spec needs a status bullet in §0')
    source = hit.group(1).strip()
    if not re.fullmatch(r'(?i)[a-z-]+|superseded by (?:ADR|SPEC)-\d+', source):
        raise ValueError('preserve status annotations and settle their meaning with the owner')
    date_rx = migration['ADR_DATE_SECTION' if heading else 'BULLET_DATE']
    dates = list(date_rx.finditer(part))
    if len(dates) != 1 or masked[dates[0].start():dates[0].end()] != dates[0][0]:
        raise ValueError('missing or ambiguous date')
    for rx in (migration['BULLET_OWNER'], migration['BULLET_SUPERSEDED_BY']):
        values = list(rx.finditer(part))
        if len(values) > 1 or any(masked[m.start():m.end()] != m[0] for m in values):
            raise ValueError('ambiguous owner or successor')
    found = migration['detect'](kind, part)
    if not found or found[0] != source or not found[3]:
        raise ValueError('status or original date is not unambiguous')
    raw, successor, owner, date, _ = found
    status, fields = migration['map_status'](kind, raw, successor, {})
    if (not status or any(v.startswith('not recorded') for v in fields.values())
            or (status == 'superseded' and not re.fullmatch(
                kind.upper() + r'-\d{4}', fields.get('superseded_by', '')))
            or (successor and successor != fields.get('superseded_by'))):
        raise ValueError('require an owner decision or named successor')
    extra = {'status': status, 'status_date': date, **fields}
    if owner:
        extra['owner'] = owner
    if any(key in meta and meta[key] != value for key, value in extra.items()):
        raise ValueError('migration conflicts with existing metadata')
    insert = ''.join(f'{k}: {v}\n' for k, v in extra.items() if k not in meta)
    pointer = migration['POINTER'] if heading else 'see frontmatter (single home)'
    pos = start + hit.start(1) + hit.group(1).index(source)
    updated = body[:pos] + pointer + body[pos+len(source):]
    if text != body:
        end = text.index('\n---\n', 4) + 1
        updated = text[:end] + insert + '---\n' + updated
    else:
        updated = '---\n' + insert + '---\n\n' + updated
    validate(kind, updated)
    updated_meta = metadata(updated)[0]
    if any(updated_meta.get(k) != v for k, v in extra.items()):
        raise ValueError('metadata does not round-trip')
    return updated


def spec_form(text):
    """Match the v12 slice reader, including contract/failure collisions."""
    lines = text.splitlines()
    seen = {}
    for n, _, _ in spec['headings'](lines):
        for rx in (spec['CONTRACT_RE'], spec['FAILURE_RE']):
            m = rx.match(lines[n-1])
            if not m:
                continue
            key = m[1]
            if key in seen:
                raise ValueError(f'ambiguous {key} at lines {seen[key]} and {n}, resolve at source')
            seen[key] = n
    masked = grill['mask_fences'](text)
    sections = [text[start:end] for n, start, end in grill['section_spans'](text) if n == 0]
    if len(sections) != 1:
        raise ValueError('expected one §0 metadata section')
    section = grill['mask_fences'](sections[0])
    forms = [line for line in section.splitlines() if line.startswith('- **Contract form:')]
    # Structural checks only. The installed reader owns evidence lookup
    # because the plant supplies the test layout.
    for key, check in spec['contract_checks'](masked).items():
        if check is None and not forms:
            continue
        token = re.match(r'\w+', check or '')
        if not token or token[0].lower() not in spec['KINDS']:
            raise ValueError(f'{key} needs a supported Check kind, consult the contract owner')
    if not forms:
        return 'legacy test mapping, consider spec-convert.py --dry-run when reopened'
    if len(forms) != 1 or not spec['FORM_RE'].fullmatch(forms[0]):
        raise ValueError('unsupported or conflicting contract form: ' + ', '.join(forms)[:100])
    return ''


def assess(path, kind, raw):
    text = raw.decode('utf-8')
    crlf = '\r\n' in text
    text = text.replace('\r\n', '\n')
    if kind == 'increment':
        return 'retain', 'check this plan leaf with grill-lint.py', raw
    if kind == 'plan':
        nine = grill['sections'](grill['strip_comments'](text)).get(9, '')
        if len(nine) > len(text) / 2 and grill['INCREMENT_RE'].search(grill['mask_fences'](nine)):
            return 'optional', '§9 dominates the plan, review ledger split with verify-ledger.py', raw
        return 'retain', 'check dependencies and leaves with grill-lint.py', raw
    advice = ''
    if kind == 'spec':
        if not path.match('specs/SPEC-*.md'):
            raise ValueError('outside spec-lint discovery, reconcile the spec path')
        advice = spec_form(text)
    new = lifecycle(kind, text)
    if kind == 'spec':
        actual = spec['status_of'](new)
        if actual not in spec['KNOWN_STATUSES'] or actual != metadata(new)[0]['status']:
            raise ValueError('status not supported consistently by the register and spec-lint')
    if new == text:
        return ('optional' if advice else 'retain'), advice, raw
    if '\r' in text or (crlf and b'\n' in raw.replace(b'\r\n', b'')):
        raise ValueError('mixed line endings')
    if crlf:
        new = new.replace('\n', '\r\n')
    return 'migrate', 'move the recorded status to frontmatter', new.encode()


def survey(plant):
    graph = plant / 'docs/graph'
    if plant == SEED or graph.resolve() != graph or not graph.is_dir():
        raise ValueError('need a separate plant with a local docs/graph')
    rows, changes = [], {}
    for path, kind in sorted(records(graph)):
        rel = path.relative_to(plant).as_posix()
        before = path.read_bytes()
        try:
            action, reason, after = assess(path, kind, before)
            if before != after and path.stat().st_nlink != 1:
                raise ValueError('multiple names for record, reconcile before writing')
        except ValueError as e:
            action, reason, after = 'block', str(e), before
        row = dict(path=rel, kind=kind, action=action, reason=reason, before=sha(before), after=sha(after))
        if before != after:
            changes[rel] = before, after
            row['diff'] = ''.join(difflib.unified_diff(before.decode().splitlines(True),
                                 after.decode().splitlines(True), rel, rel))
        rows.append(row)
    result = dict(schema=SCHEMA, version=json.loads((SEED / 'manifest.json').read_text())['version'],
                  forms=form_sources(), records=rows)
    blocked = any(r['action'] == 'block' for r in rows)
    result['approval'] = sha(json.dumps(result, sort_keys=True).encode()) if changes and not blocked else None
    return result, changes


def check(plant, log=None):
    """Shared rehearsal and applied gate. Optional proposals never require a write."""
    report, _ = survey(plant)
    if log is not None:
        log.write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    pending = [r for r in report['records'] if r['action'] in ('migrate','block')]
    if pending:
        r = pending[0]
        raise ValueError(f"{len(pending)} record(s) need attention, {r['path']}: {r['reason']}. "
                         "Review tools/graft-shapes.py before handoff")
    return report


def publish(plant, report, changes, backup):
    """Back up the complete set externally, then replace one file at a time."""
    if os.path.lexists(backup):
        raise ValueError('backup directory must be new')
    backup = backup.resolve()
    if any(backup.is_relative_to(base) for base in (plant, SEED)):
        raise ValueError('use a new backup directory outside both trees')
    backup.mkdir(mode=0o700)
    (backup/'plan.json').write_text(json.dumps(report, indent=2) + '\n')
    for rel, (before, _) in changes.items():
        dest = backup / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open('xb') as f:
            f.write(before)
        dest.chmod((plant/rel).stat().st_mode & 0o777)
    if survey(plant)[0] != report:
        raise ValueError('inputs changed after backup, survey again')
    for rel, (before, after) in changes.items():
        path = plant / rel
        with tempfile.TemporaryDirectory(dir=path.parent) as tmp:
            out = Path(tmp) / path.name
            out.write_bytes(after)
            out.chmod(path.stat().st_mode & 0o777)
            if path.resolve() != path or path.stat().st_nlink != 1 or path.read_bytes() != before:
                raise ValueError(f'{rel} changed, stop and inspect the backups')
            os.replace(out, path)
    actual, _ = survey(plant)
    if {r['path']:r['before'] for r in actual['records']} != {r['path']:r['after'] for r in report['records']}:
        raise ValueError('records changed during apply, inspect backups')
    return actual


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument('plant', type=Path)
    parser.add_argument('--json', action='store_true')
    parser.add_argument('--apply', metavar='SHA256')
    parser.add_argument('--steward-ratified', action='store_true')
    parser.add_argument('--backup-dir', type=Path)
    args = parser.parse_args()
    if len({args.apply is not None, args.steward_ratified, bool(args.backup_dir)}) != 1:
        parser.error('apply requires the digest, --steward-ratified and --backup-dir together')
    try:
        plant = args.plant.resolve(strict=True)
        result, changes = survey(plant)
        if args.apply is not None:
            if args.apply != result['approval']:
                raise ValueError('stale or withheld approval, review a fresh proposal')
            result = publish(plant, result, changes, args.backup_dir)
        if args.json:
            print(json.dumps(result, ensure_ascii=False, indent=2))
        else:
            for r in result['records']:
                print(f"{r['action']} {r['path']} {r['reason']}")
                if 'diff' in r:
                    print(r['diff'])
            if result['approval']:
                print('review digest', result['approval'])
        return int(any(r['action'] in ('migrate','block') for r in result['records']))
    except (OSError, ValueError) as e:
        print(f'graft-shapes: {e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
