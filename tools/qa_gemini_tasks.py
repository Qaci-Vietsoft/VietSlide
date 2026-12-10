"""Optional real-provider smoke for remaining AI tasks, using synthetic input only."""
import argparse
import json
import os
from pathlib import Path
import subprocess


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--cli', required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--out', required=True)
    args = parser.parse_args()
    key = os.environ.get('GEMINI_API_KEY')
    if not key:
        print('BLOCKED: GEMINI_API_KEY is not configured')
        return 2
    root = Path(args.out)
    root.mkdir(parents=True, exist_ok=True)
    config = {'provider': 'gemini', 'endpoint': 'https://generativelanguage.googleapis.com/v1beta/openai',
              'model': 'gemini-3.1-flash-lite', 'key_env': 'GEMINI_API_KEY'}

    def run(label, commands, save=None):
        command_file = root / (label + '.commands.txt')
        command_file.write_text('\n'.join(c + '=' + json.dumps(p, ensure_ascii=False) for c, p in commands), encoding='utf-8')
        argv = [args.cli, 'run', '--in', args.source, '--cmd-file', str(command_file), '--print']
        if save:
            argv += ['--save', str(save)]
        result = subprocess.run(argv, capture_output=True, encoding='utf-8', timeout=140)
        stdout = result.stdout.replace(key, '[REDACTED]')
        (root / (label + '.stdout.txt')).write_text(stdout, encoding='utf-8')
        (root / (label + '.stderr.txt')).write_text(result.stderr.replace(key, '[REDACTED]'), encoding='utf-8')
        if result.returncode:
            raise RuntimeError(label + ' exited ' + str(result.returncode))
        return dict((command, json.loads(value)) for command, value in
                    (line.split(' → ', 1) for line in stdout.splitlines() if ' → ' in line))

    initial = run('inspect', [('slide.go', {'index': 1}), ('slide.inspect', {}), ('design.ideas', {})])
    shape = initial['slide.inspect']['shapes'][-1]['id']
    results = []
    for task in ['deck', 'layout', 'translate', 'proofread', 'altText']:
        try:
            params = {'task': task, 'confirm': True, 'allowExternal': True, 'config': config}
            commands = [('slide.go', {'index': 1}), ('edit.select', {'ids': [shape]})]
            if task == 'deck':
                params['input'] = 'Tạo đúng 3 slide giới thiệu: VietSlide là ứng dụng trình chiếu; hỗ trợ soạn nội dung và ghi chú; cần kiểm thử trước khi phát hành.'
            if task == 'translate':
                params['language'] = 'en'
            if task == 'proofread':
                commands.append(('text.set', {'id': shape, 'text': 'Chúng tôi đang ngiên cứu ứng dụng trình chiếu.'}))
            if task == 'altText':
                params['includeImage'] = True
            generated = run(task + '-generate', commands + [('ai.generate', params)])
            draft = generated['ai.generate']['draft']
            if not draft.strip():
                raise RuntimeError('Empty draft')
            if task == 'layout':
                ids = {item['id'] if isinstance(item, dict) else item[0] for item in initial['design.ideas']}
                if draft not in ids:
                    raise RuntimeError('Model did not return a valid layout id; reviewable draft was not auto-applied')
            if task == 'proofread' and 'nghiên cứu' not in draft:
                raise RuntimeError('Expected Vietnamese spelling correction is missing')
            applied = run(task + '-apply', commands + [('ai.apply', {'task': task, 'draft': draft, 'shape': shape}),
                                                     ('slide.inspect', {}), ('file.info', {})], save=root / (task + '.pptx'))
            if task == 'deck' and not (2 < applied['file.info']['slides'] <= 22):
                raise RuntimeError('Generated slide count is outside the allowed bound')
            if task == 'altText':
                selected = next(s for s in applied['slide.inspect']['shapes'] if s['id'] == shape)
                if selected.get('altText') != draft:
                    raise RuntimeError('Alt text was not stored on the selected object')
            results.append({'task': task, 'status': 'PASS'})
        except Exception as error:
            results.append({'task': task, 'status': 'FAIL', 'error': str(error).replace(key, '[REDACTED]')})
    report = {'scope': 'Real Gemini + Rust engine, synthetic inputs, not full GUI acceptance', 'cases': results}
    (root / 'result.json').write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding='utf-8')
    print(json.dumps(report, ensure_ascii=True))
    return 0 if all(case['status'] == 'PASS' for case in results) else 1


if __name__ == '__main__':
    raise SystemExit(main())
