"""Opt-in real Gemini smoke test through VietSlide's Rust command engine.

Reads GEMINI_API_KEY from the environment; never stores the key or request headers.
Uses synthetic data only. No user document or profile is changed.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--cli', required=True)
    parser.add_argument('--out', required=True)
    parser.add_argument('--model', default='gemini-3.1-flash-lite')
    args = parser.parse_args()
    if not os.environ.get('GEMINI_API_KEY'):
        print('BLOCKED: GEMINI_API_KEY is not configured')
        return 2
    if not Path(args.cli).is_file():
        print('BLOCKED: build the current VietSlide CLI first')
        return 2
    output = Path(args.out).resolve()
    output.mkdir(parents=True, exist_ok=True)
    results = []

    def run(name, commands, source=None, save=None, export=None):
        command_file = output / (name + '.commands.txt')
        command_file.write_text('\n'.join(command + '=' + json.dumps(params, ensure_ascii=False) for command, params in commands), encoding='utf-8')
        argv = [args.cli, 'run', '--cmd-file', str(command_file), '--print']
        if source:
            argv += ['--in', str(source)]
        if save:
            argv += ['--save', str(save)]
        if export:
            argv += ['--export', str(export)]
        completed = subprocess.run(argv, capture_output=True, encoding='utf-8', timeout=140)
        # Defence in depth: a provider or OS error must not echo the credential into evidence.
        secret = os.environ['GEMINI_API_KEY']
        stdout = completed.stdout.replace(secret, '[REDACTED]')
        stderr = completed.stderr.replace(secret, '[REDACTED]')
        (output / (name + '.stdout.txt')).write_text(stdout, encoding='utf-8')
        (output / (name + '.stderr.txt')).write_text(stderr, encoding='utf-8')
        if completed.returncode:
            raise RuntimeError(name + ' returned exit code ' + str(completed.returncode))
        decoded = {}
        for line in stdout.splitlines():
            if ' → ' in line:
                command, body = line.split(' → ', 1)
                decoded[command] = json.loads(body)
        return decoded

    try:
        original = 'Ghi chú gốc do người dùng viết.'
        before = output / 'before.deckcraft'
        after = output / 'after.deckcraft'
        pptx = output / 'after.pptx'
        generated = run('generate', [
            ('slide.new', {'title': 'VietSlide', 'body': 'Ứng dụng soạn bài trình chiếu. Có trang chiếu và ghi chú diễn giả.'}),
            ('slide.notes', {'text': original}),
            ('ai.generate', {'task': 'notes', 'confirm': True, 'allowExternal': True, 'config': {
                'provider': 'gemini', 'endpoint': 'https://generativelanguage.googleapis.com/v1beta/openai',
                'model': args.model, 'key_env': 'GEMINI_API_KEY'}}),
            ('slide.inspect', {})], save=before)
        draft = generated['ai.generate']['draft']
        if not draft.strip() or generated['slide.inspect']['notes'] != original:
            raise RuntimeError('Generating the draft changed the document or returned empty text')
        results.append({'case': 'real_provider_generation_without_mutation', 'status': 'PASS'})
        # The saved document opens on its first slide; explicitly return to the generated slide.
        applied = run('apply', [('slide.go', {'index': 1}), ('ai.apply', {'task': 'notes', 'draft': draft}),
                                ('slide.inspect', {})], source=before, save=after, export=pptx)
        if applied['slide.inspect']['notes'] != draft:
            raise RuntimeError('Draft was not applied to the requested notes')
        results.append({'case': 'apply_real_draft', 'status': 'PASS'})
        reopened = run('reopen', [('slide.go', {'index': 1}), ('slide.inspect', {})], source=pptx)
        if reopened['slide.inspect']['notes'] != draft:
            raise RuntimeError('Notes did not survive the PPTX round trip')
        results.append({'case': 'pptx_notes_roundtrip', 'status': 'PASS'})
        undone = run('undo', [('slide.go', {'index': 1}), ('ai.apply', {'task': 'notes', 'draft': draft}),
                              ('edit.undo', {}), ('slide.inspect', {})], source=before)
        if undone['slide.inspect']['notes'] != original:
            raise RuntimeError('Undo did not restore the original notes')
        results.append({'case': 'undo_real_draft', 'status': 'PASS'})
        status = 'PASS'
        error = None
    except Exception as exc:
        status = 'FAIL'
        error = str(exc).replace(os.environ['GEMINI_API_KEY'], '[REDACTED]')
    report = {'status': status, 'model': args.model, 'scope': 'Real provider + Rust engine, not a GUI acceptance test',
              'cases': results, 'error': error}
    (output / 'result.json').write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding='utf-8')
    print(json.dumps(report, ensure_ascii=True))
    return 0 if status == 'PASS' else 1


if __name__ == '__main__':
    sys.exit(main())
