"""End-to-end record adoption. Run via GR-shapes in test-graft-tools.sh."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

TOOLS = Path(__file__).resolve().parents[2] / 'tools'


class Shapes(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.plant = Path(tmp.name).resolve() / 'app'
        self.graph = self.plant / 'docs/graph'
        self.backup = self.plant.parent / 'originals'
        self.adr = self.put('decisions/adr-0002-cache.md',
                            '# ADR-0002\n## Status\n\naccepted\n\n## Date\n\n2026-03-21\n\n## Decision\nKeep zero.\n')
        self.spec = self.put('specs/SPEC-0001-retry.md',
                             '# SPEC-0001\n## 0. Metadata\n- **Status:** draft\n- **Date:** 2026-03-22\n'
                             '- **Owner:** team\n- **Contract form:** kinds\n- **Trust path:** yes\n'
                             '## 4. Contracts\n### Contract: KEEP_ZERO\n- **Check:** test\n'
                             '~~~\n### Failure: KEEP_ZERO\n~~~\n', crlf=True)
        self.put('plans/grill.md', '## 9. Implementation Plan\n### Increment 35d4 — retry\n')
        self.put('specs/index.md', '# Index')
        self.put('decisions/README.md', '# Decisions')
        self.put('data/README.unfilled.md', '# Scaffold')
        self.put('prompts/index.unfilled.md', '# Scaffold')

    def put(self, rel, text, crlf=False):
        f = self.graph / rel
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_bytes((text.replace('\n', '\r\n') if crlf else text).encode())
        return f

    def cli(self, rc, *args):
        p = subprocess.run([sys.executable, '-IB', TOOLS / 'graft-shapes.py', self.plant, '--json', *args],
                           capture_output=True, text=True)
        self.assertEqual(p.returncode, rc, p.stderr + p.stdout[:500])
        if rc != 2:
            result = json.loads(p.stdout)
            self.assertEqual(result['schema'], 'cypress.graft-shapes/1')
            return result

    def options(self, token):
        return ['--apply', token, '--backup-dir', self.backup, '--steward-ratified']

    def test_roundtrip(self):
        saved = {p: p.read_bytes() for p in (self.spec, self.adr)}
        report = self.cli(1)
        self.assertEqual([r['action'] for r in report['records']].count('migrate'), 2)
        self.assertIn('+status: accepted', json.dumps(report))
        self.assertEqual({p: p.read_bytes() for p in saved}, saved)
        opts = self.options(report['approval'])
        self.cli(2, *opts[:-1])
        self.cli(2, *opts[:3], self.graph / 'archive', opts[-1])
        target = self.plant.parent / 'unrelated'
        self.backup.symlink_to(target)
        self.cli(2, *opts)
        self.assertFalse(target.exists())
        self.backup.unlink()
        self.assertFalse(self.backup.exists())
        self.cli(0, *opts)
        for p, original in saved.items():
            self.assertEqual((self.backup / p.relative_to(self.plant)).read_bytes(), original)
        self.assertIn('status: accepted\nstatus_date: 2026-03-21', self.adr.read_text())
        self.assertTrue(self.adr.read_text().endswith('## Decision\nKeep zero.\n'))
        self.assertIn('status: draft\nstatus_date: 2026-03-22\nowner: team', self.spec.read_text())
        self.assertNotIn(b'\n', self.spec.read_bytes().replace(b'\r\n', b''))
        self.assertIn('**Trust path:** yes', self.spec.read_text())
        self.assertIsNone(self.cli(0)['approval'])
        self.cli(2, *opts)

    def test_withheld(self):
        opts = self.options(self.cli(1)['approval'])
        before = self.adr.read_bytes()
        self.spec.write_bytes(self.spec.read_bytes() + b'new obligation\r\n')
        self.cli(2, *opts)
        self.spec.write_text(self.spec.read_text() + '### Failure: KEEP_ZERO\n')
        self.assertIn('KEEP_ZERO', str(self.cli(1)['records']))
        self.assertIsNone(self.cli(1)['approval'])
        self.assertEqual(before, self.adr.read_bytes())
        self.assertFalse(self.backup.exists())

    def test_decisions_are_not_guesses(self):
        orig = self.adr.read_text()
        for bad in ['undecided', 'accepted\n\nOnly after signoff.', 'accepted\n## Status\nproposed']:
            self.adr.write_text(orig.replace('accepted', bad))
            self.assertIsNone(self.cli(1)['approval'])
        self.adr.write_text(orig.replace('2026-03-21', '2026-02-31'))
        self.assertIsNone(self.cli(1)['approval'])
        self.adr.write_text('---\nstatus: accepted\nstatus: proposed\nstatus_date: 2026-03-21\n---\n'+orig)
        self.assertIsNone(self.cli(1)['approval'])
        self.adr.write_text(orig)
        for path in ('decisions/threat-model-a.md', 'data/source.md', 'prompts/output.md'):
            self.put(path, '- **Status:** active\n- **Date:** 2026-03-21\n')
        report = self.cli(1)
        self.assertEqual(sorted(r['kind'] for r in report['records'] if r['action']=='block'),
                         ['data-contract', 'prompt-contract', 'threat-model'])
        self.assertIsNone(report['approval'])

    def test_retain_legacy_and_refuse_links(self):
        self.spec.write_text(self.spec.read_text().replace('- **Contract form:** kinds\n',''))
        self.cli(0, *self.options(self.cli(1)['approval']))
        self.assertIn('spec-convert', str(self.cli(0)))
        self.assertNotIn('Contract form:', self.spec.read_text())
        self.put('specs/SPEC-0002-next.md', self.spec.read_text().replace(
            '## 0. Metadata', '## 0. Metadata\n- **Contract form:** future'))
        self.assertIn('future', str(self.cli(1)))
        (self.graph/'decisions/adr-0003-alias.md').symlink_to(self.adr)
        self.cli(2)

    def test_failed_reader_is_not_a_clean_delta(self):
        g = runpy.run_path(str(TOOLS/'graft-run.py'))
        for lint in g['PLAN_LINTS']:
            self.put(lint, '')
        probe = mock.Mock(copy=self.plant, logs=self.plant)
        for result in ((2, 'reader crashed'), (0, ''), (1, '  - unrelated diagnostic')):
            probe.sh.return_value = result
            defects = g['plan_defects'](probe,'before')
            verdict, _ = g['check_plans'](probe,dict(plans_before=defects,plans_after=defects))
            self.assertEqual(verdict,'BLOCK')

    def test_only_seed_bytes_need_no_instruction_row(self):
        gate = runpy.run_path(str(TOOLS/'graft-run.py'))['check_adopted']
        probe = mock.Mock(copy=self.plant, seed=TOOLS.parent, env=os.environ)
        name = 'CLAUDE.md.bak-20261217-090000'
        event = dict(date='20261217-090000', new=[name], base_rev='HEAD')
        old = subprocess.check_output(['git', '-C', TOOLS.parent, 'show', 'HEAD:core/AGENTS.md'])
        for prefix, expect in [(b'', 'PASS'), (b'@AGENTS.md\n\n', 'PASS'),
                               (b'@AGENTS.md\nPreserve local work.\n', 'BLOCK')]:
            (self.plant / name).write_bytes(prefix + old)
            self.assertEqual(gate(probe, event)[0], expect)

    def test_interruption_requires_new_proposal(self):
        tool = runpy.run_path(str(TOOLS/'graft-shapes.py'))
        report, changes = tool['survey'](self.plant)
        original = {f: f.read_bytes() for f in (self.spec, self.adr)}
        replace = os.replace

        def interrupt(source, dest):
            if dest == self.spec:
                raise OSError('interrupted')
            replace(source, dest)

        with mock.patch('os.replace', side_effect=interrupt), self.assertRaises(OSError):
            tool['publish'](self.plant, report, changes, self.backup)
        for f, data in original.items():
            self.assertEqual((self.backup/f.relative_to(self.plant)).read_bytes(), data)
        self.assertNotEqual(original[self.adr], self.adr.read_bytes())
        self.assertEqual(original[self.spec], self.spec.read_bytes())
        retry = self.cli(1)
        self.assertNotEqual(retry['approval'], report['approval'])
        self.assertEqual(sum(r['action'] == 'migrate' for r in retry['records']), 1)
        self.backup = self.plant.parent/'retry'
        self.cli(0, *self.options(retry['approval']))

    def test_incomplete_or_hidden_information(self):
        original = self.spec.read_text()
        for old, new in [('- **Check:** test', ''), ('- **Check:** test', '- **Check:** guess'),
                         ('- **Status:** draft', '<!--\n- **Status:** draft\n-->'),
                         ('- **Date:** 2026-03-22', '~~~\n- **Date:** 2026-03-22\n~~~')]:
            with self.subTest(field=old, replacement=new):
                self.spec.write_text(original.replace(old, new))
                self.assertIsNone(self.cli(1)['approval'])
        self.spec.write_text(original)
        token = self.cli(1)['approval']
        self.put('plans/grill/increment-35d4-retry.md', '### Increment 35d4 — retry\n')
        self.cli(2, *self.options(token))
        self.assertFalse(self.backup.exists())


if __name__ == '__main__':
    unittest.main()
