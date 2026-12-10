"""Test the actual native phone server; isolated process, no API credentials required."""
import argparse
import hashlib
import http.client
import importlib.util
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import time
import urllib.parse


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--exe', required=True)
    parser.add_argument('--out', required=True)
    args = parser.parse_args()
    output = Path(args.out).resolve()
    output.mkdir(parents=True, exist_ok=True)
    private = Path('D:/VietSlide/tools/.qa-phone-http') / secrets.token_hex(8)
    private.mkdir(parents=True)
    token_file = private / 'control.token'
    token_file.write_text(secrets.token_hex(32), encoding='ascii')
    user = os.environ.get('USERNAME', '')
    subprocess.run(['icacls', str(token_file), '/inheritance:r', '/grant:r', user + ':(F)'], capture_output=True, check=True)
    subprocess.run(['icacls', str(token_file), '/setowner', user], capture_output=True, check=True)
    module_path = Path('D:/VietSlide/reports/antigravity-day2-day3/run_qa_day2_day3.py')
    spec = importlib.util.spec_from_file_location('phone_qa_control', module_path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    port = module.find_free_port()
    client = module.ControlClient(port, token_file.read_text())
    env = os.environ.copy()
    env['APPDATA'] = str(private / 'Roaming')
    env['LOCALAPPDATA'] = str(private / 'Local')
    Path(env['APPDATA']).mkdir()
    Path(env['LOCALAPPDATA']).mkdir()
    for name in ['GEMINI_API_KEY', 'GOOGLE_API_KEY', 'OPENAI_API_KEY', 'VIETSLIDE_AI_KEY']:
        env.pop(name, None)
    results = []
    with (output / 'app.stderr.log').open('wb') as stderr:
        process = subprocess.Popen([args.exe, '--control', str(port), '--control-token-file', str(token_file)],
                                   env=env, stdout=subprocess.DEVNULL, stderr=stderr)
        try:
            deadline = time.monotonic() + 30
            while True:
                try:
                    client.call('ui.inspect')
                    break
                except Exception:
                    if time.monotonic() > deadline:
                        raise
                    time.sleep(.1)
            client.cmd('file.new')
            info = client.cmd('app.phoneControl', {'on': True, 'address': '127.0.0.1', 'port': 0})
            url = urllib.parse.urlsplit(info['url'])
            time.sleep(.1)
            for size in [0, 1, 4096, 65536]:
                good = 0
                errors = []
                for _ in range(25):
                    connection = http.client.HTTPConnection(url.hostname, url.port, timeout=4)
                    try:
                        connection.request('POST', url.path + '/next', body=b'x' * size,
                                           headers={'Content-Type': 'application/x-www-form-urlencoded', 'Connection': 'close'})
                        reply = connection.getresponse()
                        body = reply.read()
                        if reply.status != 409 or len(body) != int(reply.getheader('Content-Length')):
                            raise AssertionError('Unexpected or incomplete HTTP response')
                        good += 1
                    except Exception as error:
                        errors.append({'type': type(error).__name__, 'errno': getattr(error, 'errno', None)})
                    finally:
                        connection.close()
                results.append({'body_bytes': size, 'complete_409': good, 'attempts': 25, 'errors': errors})
            client.cmd('app.phoneControl', {'on': False})
            client.call('app.quit', {'save': False})
        finally:
            try:
                client.call('app.quit', {'save': False})
            except Exception:
                pass
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.terminate()
                process.wait(timeout=5)
            token_file.unlink(missing_ok=True)
    report = {'status': 'PASS' if len(results) == 4 and all(row['complete_409'] == 25 for row in results) else 'FAIL',
              'executable': str(Path(args.exe).resolve()), 'sha256': hashlib.sha256(Path(args.exe).read_bytes()).hexdigest().upper(),
              'cases': results}
    (output / 'result.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps(report))
    return 0 if report['status'] == 'PASS' else 1


if __name__ == '__main__':
    raise SystemExit(main())
