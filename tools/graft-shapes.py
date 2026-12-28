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
assignments = runpy.run_path(str(SEED / 'tools/graft-assignments.py'))
spec = runpy.run_path(str(KG / 'spec-lint.py'))
grill = runpy.run_path(str(KG / 'grill-lint.py'))
SCHEMA = 'cypress.graft-shapes/1'
FORMS = ('spec', 'adr', 'threat-model', 'data-contract', 'prompt-contract', 'grill')


def sha(data):
    return hashlib.sha256(data).hexdigest()


def form_sources():
    """Track changes to the seed's own forms, independent of plant overrides."""
    names = [f'templates/{kind}.template.md' for kind in FORMS]
    names.extend(('templates/knowledge-graph/_schema.md', 'templates/docs/specs/index.md'))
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
                # Growth may park an unfilled collection index. Only the live
                # project spec index is a view we reconcile.
                if not name.endswith('.md'):
                    continue
                p = Path(parent) / name
                kind = default
                if p == graph / 'specs/index.md':
                    kind = 'spec-index'
                elif folder == 'plans' and p.parent.name == 'grill':
                    # Every possible ledger input must be local and digest-bound.
                    kind = 'increment'
                elif name.lower() in exempt or (folder == 'plans' and name != 'grill.md'):
                    continue
                elif folder != 'specs' and (name.startswith('_') or name.endswith('.template.md')):
                    continue
                if folder == 'decisions' and name.lower().startswith('threat-model-'):
                    kind = 'threat-model'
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


def visible(text):
    """Keep offsets and line breaks for edits, even around hidden examples."""
    return re.sub(r'<!--.*?(?:-->|\Z)', lambda m: re.sub(r'[^\n]', ' ', m[0]),
                  grill['mask_fences'](text), flags=re.S)


def spec_id(cell):
    """The ID a cell names, through a link, backticks or emphasis. A malformed
    number comes back as written so that it blocks; anything else is no ID."""
    lead = re.match(r'[\W_]*(SPEC-\d+)', cell, re.I)
    if lead:
        return lead[1].upper()
    named = {n.upper() for n in re.findall(r'SPEC-\d+', cell, re.I)}
    return named.pop() if len(named) == 1 else ''


def spec_index(text, statuses):
    """The catalog is a view. Only replace a whole status word in its column.
    The first table that lists a spec is its catalog row; history is not read."""
    lines = text.splitlines(True)
    shown = visible(text).splitlines()
    seen, changes = {}, []
    header, table, history = None, 0, 0
    for i, line in enumerate(shown):
        heading = re.match(r' {0,3}(#{1,6})\s+(.*)', line)
        if heading:
            level = len(heading[1])
            if re.search(r'histor|supersed|change ?log|archive', heading[2], re.I):
                history = history if history and history < level else level
            elif level <= history:
                history = 0
        if not spec['PIPE_RE'].search(line):
            header = None
            continue
        # Split the original row so whitespace, escaped pipes and the final
        # newline survive.
        cells = spec['row_cells'](lines[i])
        if i + 1 < len(shown) and '|' in shown[i + 1] and spec['DELIM_ROW_RE'].match(shown[i + 1]):
            header = [cell.strip('*_` ').lower() for cell in cells]
            table += 1
            if len(header) != len(spec['row_cells'](shown[i + 1])):
                header = None
            continue
        if spec['DELIM_ROW_RE'].match(line) or history:
            continue
        if header is None:
            if any(re.match(r'\W*SPEC-\d', c, re.I) for c in cells):
                raise ValueError(f'line {i+1}: need one ID and one Status column in the spec table')
            continue
        name = 'id' if 'id' in header else 'spec'
        if name not in header or 'status' not in header:
            continue                                # nothing here mirrors a status
        at = header.index(name)
        key = spec_id(cells[at]) if at < len(cells) else ''
        if not key:
            continue                                # placeholder or planned row
        if header.count(name) != 1 or header.count('status') != 1:
            raise ValueError(f'line {i+1}: need one ID and one Status column in the spec table')
        if len(cells) != len(header) or len(spec['row_cells'](line)) != len(header):
            raise ValueError(f'line {i+1}: reconcile spec index columns with the header')
        if not re.fullmatch(r'SPEC-\d{4}', key):
            raise ValueError(f'line {i+1}: {key} is not a SPEC-NNNN identifier')
        if key in seen:
            if seen[key] == table:
                raise ValueError(f'line {i+1}: {key} has two rows in one table, keep one')
            continue
        seen[key] = table
        col = header.index('status')
        old = cells[col]
        word = re.match(r'[\s`*_~\[]*([A-Za-z][A-Za-z-]*)(.*)$', old)
        if not word:
            continue                                # empty or placeholder status
        said = word[1].lower()
        if key not in statuses:
            if said in spec['LIVE_STATUSES']:
                raise ValueError(f'line {i+1}: {key} is listed as {said} but specs/ holds no {key} file')
            continue
        status = statuses[key]
        if status is None or said == status:
            continue                                # None: the file carries its own block
        if said not in spec['KNOWN_STATUSES'] or word[2].strip(' `*_~]'):
            raise ValueError(f'line {i+1}: index says {old!r}, the {key} file says {status}; '
                             'reconcile them by hand')
        parts = spec['PIPE_RE'].split(lines[i])
        col += int(lines[i].lstrip().startswith('|'))
        parts[col] = parts[col].replace(word[1], status, 1)
        lines[i] = '|'.join(parts)
        changes.append(f'{key} {said} -> {status}')
    return ''.join(lines), ('mirror canonical spec status: ' + ', '.join(changes) if changes else '')


def plan_form(path, text):
    """Keep existing floors and bind a forward boundary to the reviewed IDs."""
    source = grill['strip_comments'](text)
    spans = grill['section_spans'](source)
    for section in (0, 9):
        if sum(n == section for n, _, _ in spans) > 1:
            raise ValueError(f'duplicate §{section}, reconcile the plan before setting floors')
    sections = {n: source[start:end] for n, start, end in spans}
    floors = grill['plan_floors'](sections.get(0, ''))
    nine = sections.get(9, '')
    masked = grill['mask_fences'](nine)
    errors = []
    # A row overlooked by the reader could put the proposed boundary inside
    # existing work. Refuse an unreadable number or competing ledger targets.
    headings = grill['INCREMENT_RE']
    links = grill['index_path_re'](path)
    for line in masked.splitlines():
        if re.match(r'\s*###\s+Increment\b', line, re.I) and not headings.match(line):
            errors.append(f'§9: reconcile increment heading {line[:80]}')
        if line.lstrip().startswith('|'):
            targets = set(links.findall(line))
            row = grill['INDEX_ROW_RE'].match(line)
            if targets and (len(targets) != 1 or not row):
                errors.append(f'§9: need one increment number and ledger target in {line[:80]}')
    incs = grill['increments'](nine, errors, path)
    phases = {}
    for n, _, block in incs:
        repeated = []
        fields = grill['fields'](block, repeated)
        if n in phases or 'Phase' in repeated:
            errors.append(f'§9 increment {n}: duplicate number or Phase, reconcile before setting floors')
        phases[n] = fields.get('Phase', '')
    # A later note may name a §9 row again. A heading for any other number,
    # or one that carries schedule fields, is a second or misplaced row.
    whole = grill['mask_fences'](source)
    inside = next(((start, end) for n, start, end in spans if n == 9), (0, 0))
    found = list(headings.finditer(whole))
    for k, m in enumerate(found):
        if inside[0] <= m.start() < inside[1]:
            continue
        stop = found[k+1].start() if k + 1 < len(found) else len(whole)
        tail = re.split(r'(?m)^#{1,2}\s', whole[m.end():stop])[0]
        if (grill['canonical_inc'](m[1]) not in phases
                or re.search(r'(?m)^\s*[-*]\s*(?:Phase|Depends on):', tail)):
            raise ValueError('increment heading outside §9, move it into the plan or ledger')
    # The next integer after the largest stem is beyond every existing
    # suffix, including a late 35d4 in a plan whose last row is numbered 2.
    boundary = 1 + max((grill['inc_key'](n)[0] for n in phases), default=0)
    missing = [label for label in grill['FLOOR_LABELS'] if label not in floors]
    legacy = grill['legacy_increments'](sections.get(0, ''), phases)
    # A previous graft may have set only a future numeric floor. The plan
    # cannot prove which IDs were there then. Offer the list for review,
    # never silently exempt an addition or change a historical row.
    future = any(f.isdigit() and int(f) >= boundary for f in floors.values())
    record_ids = legacy is None and bool(phases) and (bool(missing) or future)
    if record_ids:
        legacy = set(phases)
    defects, warnings = grill['phase_findings'](phases, floors, legacy)
    if errors or defects:
        raise ValueError('; '.join(errors + defects))
    if not source.strip():
        return text, ''                         # unfilled plan scaffold
    if 0 not in sections and incs and all(not block.strip() for _, _, block in incs):
        return text, 'outline only, complete §0 and confirm both floors at the next planning pass'
    if 0 not in sections or 9 not in sections:
        raise ValueError('need one §0 and one §9 to determine readiness and build sheet floors')
    advice = [f'WARN {w}' for w in warnings]
    if len(nine) > len(text) / 2 and headings.search(masked):
        advice.append('§9 dominates the plan, review ledger split with verify-ledger.py')
    if not missing and not record_ids:
        return text, '; '.join(advice)
    for row in grill['INDEX_ROW_RE'].finditer(masked):
        if grill['canonical_inc'](row[1]) not in phases:
            raise ValueError(f'§9: reconcile unrecognized row {row[1]} before setting floors')
    if not incs and not grill['NA_RE'].match(masked.strip()):
        raise ValueError('§9: no readable increments, confirm the first new or reopened row')
    starts = [s for n, s, _ in grill['section_spans'](visible(text)) if n == 0]
    if len(starts) != 1:
        raise ValueError('cannot locate an unambiguous §0 heading for the floors')
    start = starts[0]
    insert = ''.join(f'\n- {label}: from {boundary}' for label in missing)
    if record_ids:
        insert += '\n- Legacy increments: ' + ', '.join(phases)
        advice.insert(0, 'Confirm the listed historical IDs. Exclude new or reopened rows before approval')
    updated = text[:start] + insert + text[start:]
    check = grill['sections'](grill['strip_comments'](updated))
    expected = {**floors, **dict.fromkeys(missing, str(boundary))}
    if (grill['plan_floors'](check.get(0, '')) != expected or check.get(9) != nine
            or grill['legacy_increments'](check.get(0, ''), phases) != legacy):
        raise ValueError('floor insertion did not round-trip, review §0 by hand')
    if missing:
        advice.insert(0, f"add {', '.join(missing)} from {boundary}, no existing rows change. "
                         "Confirm the first new or reopened row at the next planning pass")
    return updated, '; '.join(advice)


def assess(path, kind, raw, statuses):
    text = raw.decode('utf-8')
    crlf = '\r\n' in text
    text = text.replace('\r\n', '\n')
    if kind == 'increment':
        return 'retain', 'check this plan leaf with grill-lint.py', raw
    advice = ''
    if kind == 'plan':
        new, advice = plan_form(path, text)
    elif kind == 'spec-index':
        new, advice = spec_index(text, statuses)
    else:
        if kind == 'spec':
            if not path.match('specs/SPEC-*.md'):
                raise ValueError('outside spec-lint discovery, reconcile the spec path')
            advice = spec_form(text)
        new = lifecycle(kind, text)
        if kind == 'spec':
            actual = spec['status_of'](new)
            if actual not in spec['KNOWN_STATUSES'] or actual != metadata(new)[0]['status']:
                raise ValueError('status not supported consistently by the register and spec-lint')
        if new != text:
            advice = 'move the recorded status to frontmatter'
    if new == text:
        return ('optional' if advice else 'retain'), advice, raw
    if '\r' in text or (crlf and b'\n' in raw.replace(b'\r\n', b'')):
        raise ValueError('mixed line endings')
    if crlf:
        new = new.replace('\n', '\r\n')
    return 'migrate', advice, new.encode()


def compact_change(plant, rows, changes):
    """Offer one known matcher upgrade without exposing local hooks or permissions."""
    rel = '.claude/settings.json'
    path = plant / rel
    if not os.path.lexists(path):
        return
    if path.resolve() != path or not path.is_file():
        raise ValueError(f'{rel}: review linked settings separately')
    before = path.read_bytes()
    legacy = 'Read|Skill'
    if b'compact-hook.py' not in before or legacy.encode() not in before:
        return

    def unique(pairs):
        obj = dict(pairs)
        if len(pairs) != len(obj):
            raise ValueError('duplicate key in settings')
        return obj

    row = dict(path=rel, kind='compact-hook', action='block', before=sha(before), after=sha(before),
               reason='review customized PostToolUse recovery hook manually')
    try:
        settings = json.loads(before, object_pairs_hook=unique)
        hooks = [h for h in settings['hooks']['PostToolUse'] if 'compact-hook.py' in json.dumps(h)]
        if len(hooks) == 1 and hooks[0].get('matcher') != legacy:
            return  # the installed hook checker judges all other matchers
        source = json.loads((SEED / 'integrations/claude-code/settings.json').read_bytes())
        target, = [h for h in source['hooks']['PostToolUse'] if 'compact-hook.py' in json.dumps(h)]
        if len(hooks) != 1 or path.stat().st_nlink != 1:
            raise ValueError
        # The installer can substitute python3.X in hook commands. Compare
        # exactly apart from that one token and leave the original bytes intact.
        command = hooks[0]['hooks'][0]['command']
        rendered = re.sub(r'\bpython3\.[0-9]+(?= -S )', 'python3', command)
        installed = dict(hooks[0], matcher=target['matcher'],
                         hooks=[dict(hooks[0]['hooks'][0], command=rendered), *hooks[0]['hooks'][1:]])
        if installed != target:
            raise ValueError
        new = target['matcher']
        after, count = re.subn(rb'("matcher"\s*:\s*)"Read\|Skill"',
                               lambda m: m[1] + json.dumps(new).encode(), before)
        hooks[0]['matcher'] = new
        if count != 1 or json.loads(after) != settings:
            raise ValueError
    except (AttributeError, IndexError, KeyError, TypeError, ValueError):
        rows.append(row)
        return
    row.update(action='migrate', reason='extend only the seed recovery matcher. Preserve local hooks',
               after=sha(after), diff=f'PostToolUse compact-hook.py matcher\n- {legacy}\n+ {new}\n')
    changes[rel] = before, after
    rows.append(row)


def survey(plant):
    graph = plant / 'docs/graph'
    if plant == SEED or graph.resolve() != graph or not graph.is_dir():
        raise ValueError('need a separate plant with a local docs/graph')
    rows, changes, statuses = [], {}, {}
    # Finish link checks before reading a ledger. The index follows all
    # specs, including a status moving to frontmatter in this same review.
    for path, kind in sorted(records(graph), key=lambda r: (r[1] == 'spec-index', r[0])):
        rel = path.relative_to(plant).as_posix()
        before = path.read_bytes()
        # Note the file before judging it: a blocked spec is not a missing one.
        key = kind == 'spec' and re.match(r'SPEC-[0-9]{4}(?![0-9])', path.name)
        twin = key and path.parent == graph / 'specs' and key[0] in statuses
        if key:
            statuses.setdefault(key[0], None)
        try:
            if kind == 'spec' and path.parent != graph / 'specs':
                raise ValueError('outside spec-lint discovery, reconcile the spec path')
            action, reason, after = assess(path, kind, before, statuses)
            if before != after and path.stat().st_nlink != 1:
                raise ValueError('multiple names for record, reconcile before writing')
            if kind == 'spec':
                if not re.fullmatch(r'(SPEC-[0-9]{4})(?:-.+)?\.md', path.name):
                    raise ValueError('need an exact SPEC-NNNN identifier in the filename')
                if twin:
                    statuses[key[0]] = None
                    raise ValueError(f'duplicate canonical spec {key[0]}, reconcile both files')
                statuses[key[0]] = spec['status_of'](after.decode().replace('\r\n', '\n'))
        except ValueError as e:
            action, reason, after = 'block', str(e), before
        row = dict(path=rel, kind=kind, action=action, reason=reason, before=sha(before), after=sha(after))
        if before != after:
            changes[rel] = before, after
            diff = difflib.unified_diff(before.decode().splitlines(True), after.decode().splitlines(True), rel, rel)
            row['diff'] = ''.join(line if line.endswith('\n') else line + '\n\\ No newline at end of file\n'
                                  for line in diff)
        rows.append(row)
    compact_change(plant, rows, changes)
    result = dict(schema=SCHEMA, version=json.loads((SEED / 'manifest.json').read_text())['version'],
                  forms=form_sources(), records=rows, assignments=assignments['summary'](plant))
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
        detail = '; '.join(f"{r['path']}: {r['reason'].split('; WARN ', 1)[0]}" for r in pending[:3])
        raise ValueError(f"{len(pending)} record(s) need attention, {detail}. "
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
    # A migrated host matcher leaves the proposal list. Verify its complete
    # bytes directly, alongside all persistent project records.
    expected = {r['path']: r['after'] for r in report['records'] if r['kind'] != 'compact-hook'}
    if (actual['assignments'] != report['assignments'] or
            any((plant / rel).read_bytes() != after for rel, (_, after) in changes.items()) or
            {r['path']: r['before'] for r in actual['records']} != expected):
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
            notice = assignments['notice'](result['assignments'])
            if notice:
                print(notice)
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
