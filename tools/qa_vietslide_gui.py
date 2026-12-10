"""Native GUI Gemini smoke, using a separately launched QA process and token file.

No API credential is read or stored here. The GUI process must receive it when launched.
"""
import argparse
import json
from pathlib import Path
import socket
import time


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--port', type=int, required=True)
    parser.add_argument('--token-file', required=True)
    parser.add_argument('--out', required=True)
    parser.add_argument('--reset-qa-documents', action='store_true', help='Only for an isolated QA process containing disposable synthetic documents')
    args = parser.parse_args()
    token = Path(args.token_file).read_text(encoding='ascii').strip()
    output = Path(args.out)
    output.mkdir(parents=True, exist_ok=True)
    counter = 0
    evidence = []

    def call(method, params=None):
        nonlocal counter
        counter += 1
        request = {'id': counter, 'method': method, 'params': params or {}}
        with socket.create_connection(('127.0.0.1', args.port), timeout=10) as stream:
            stream.settimeout(65)
            with stream.makefile('rb') as reply:
                auth = {'id': 0, 'method': 'auth', 'params': {'token': token}}
                stream.sendall((json.dumps(auth) + '\n').encode())
                authenticated = json.loads(reply.readline(8192))
                if not authenticated.get('ok'):
                    raise RuntimeError('Control authentication refused')
                stream.sendall((json.dumps(request, ensure_ascii=False) + '\n').encode())
                result = json.loads(reply.readline(10_000_000))
        if not result.get('ok'):
            raise RuntimeError(method + ': ' + str(result.get('error')))
        evidence.append({'method': method, 'status': 'PASS'})
        return result.get('result')

    def command(name, params=None):
        return call('engine.execute', {'command': name, 'params': params or {}})

    def wait_dialog(key, seconds=130):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            state = call('ui.inspect')
            for dialog in state.get('dialogs', []):
                if dialog.get('key') == key:
                    return dialog
            time.sleep(0.25)
        raise RuntimeError('Expected dialog did not appear: ' + key)

    def capture(name):
        call('ui.screenshot', {'path': str(output / (name + '.png'))})
        tree = call('ui.accessTree')
        (output / (name + '.accessibility.json')).write_text(json.dumps(tree, ensure_ascii=False, indent=2), encoding='utf-8')

    try:
        deadline = time.monotonic() + 25
        while True:
            try:
                call('ui.inspect')
                break
            except OSError:
                if time.monotonic() >= deadline:
                    raise
                time.sleep(0.25)
        state=call('ui.inspect')
        if state.get('documents') and not args.reset_qa_documents:
            raise RuntimeError('Start a fresh isolated QA process. Existing documents are preserved by default.')
        for _ in range(5):
            if not state.get('dialogs'):
                break
            call('ui.dialog.cancel', {'dialog':'top'})
            state=call('ui.inspect')
        # This helper is only for our isolated, synthetic-data QA process.
        for _ in range(len(state.get('documents',[]))):
            command('file.close')
        command('file.new')
        command('slide.new', {'title': 'VietSlide — kiểm tra Gemini', 'body': 'Tạo ghi chú diễn giả từ nội dung trang chiếu mẫu.'})
        command('slide.notes', {'text': 'Ghi chú gốc trước khi dùng AI.'})
        call('ui.set', {'tab': 'Home'})
        # Use the real labelled Ribbon button, rather than directly opening the dialog.
        try:
            call('ui.click', {'label': 'AI Gemini'})
        except RuntimeError:
            call('ui.click', {'label': 'Gemini AI'})
        wait_dialog('assistant', 15)
        call('ui.dialog.set', {'dialog': 'top', 'field': 'task', 'value': 'notes'})
        call('ui.dialog.set', {'dialog': 'top', 'field': 'allowExternal', 'value': True})
        capture('assistant')
        call('ui.dialog.confirm', {'dialog': 'top'})
        draft_dialog = wait_dialog('aiReview')
        draft = draft_dialog.get('fields', {}).get('draft')
        if not isinstance(draft, str) or not draft.strip():
            raise RuntimeError('GUI returned an empty draft')
        before = command('slide.inspect')
        if before.get('notes') != 'Ghi chú gốc trước khi dùng AI.':
            raise RuntimeError('Generation modified notes before Apply')
        capture('draft')
        call('ui.dialog.confirm', {'dialog': 'top'})
        after = command('slide.inspect')
        if after.get('notes') != draft:
            raise RuntimeError('GUI Apply did not update the notes')
        call('ui.set', {'view': 'notesPage'})
        capture('notes-page')
        command('file.saveAs', {'path': str(output / 'gui-gemini.pptx')})
        report = {'status': 'PASS', 'cases': ['real Ribbon button opens Gemini preset', 'hosted dialog calls real Gemini',
                  'generation does not modify notes', 'GUI Apply updates notes', 'Notes Page captured with accessibility tree'],
                  'evidence': evidence}
        # Save our synthetic document before quitting our dedicated QA process.
        call('app.quit', {'save': True})
    except Exception as error:
        report = {'status': 'FAIL', 'error': str(error).replace(token, '[REDACTED]'), 'evidence': evidence}
    (output / 'result.json').write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding='utf-8')
    print(json.dumps({key: value for key, value in report.items() if key != 'evidence'}, ensure_ascii=True))
    return 0 if report['status'] == 'PASS' else 1


if __name__ == '__main__':
    raise SystemExit(main())
