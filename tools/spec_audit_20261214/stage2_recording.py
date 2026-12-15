"""QA of recording controls and consent guards. Never opens a real microphone."""
from client import *

try:
    cmd('file.new')
    cmd('app.backstage', {'on': False})
    before = cmd('file.info')
    state = cmd('app.narration.status')
    assert state['available'] and not state['recording'], state
    for command in ('app.narration.start', 'app.narration.stop'):
        try:
            cmd(command)
        except RuntimeError:
            pass
        else:
            raise AssertionError(command + ' unexpectedly succeeded')
    cmd('app.narration.cancel')
    assert cmd('file.info') == before, 'Guard/cancel changed the document'
    call('ui.set', {'tab': 'Record'})
    time.sleep(.3)
    tree = call('ui.accessTree')
    assert 'Thu âm' in str(tree), 'Missing localized microphone button'
    capture('recording-controls')
    write('recording-runtime.json', {'status': 'PASS', 'checks': ['native adapter installed (not device readiness)', 'start without consent rejected', 'stop without recording rejected', 'idle cancel preserves document', 'Record tab localized control visible'], 'realMicrophoneOpened': False, 'before': before, 'after': cmd('file.info')})
    print('Recording UI/guards: PASS; real microphone not opened')
except Exception as error:
    write('recording-runtime.json', {'status': 'FAIL', 'error': str(error), 'realMicrophoneOpened': False})
    raise
