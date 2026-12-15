"""Acceptance of local history on the newly built EXE; synthetic document only."""
from client import *
import sys

try:
    cmd('file.new')
    cmd('app.backstage', {'on': False})
    path = OUT/'files/history-source.pptx'
    path.parent.mkdir(exist_ok=True)
    cmd('file.properties', {'title': 'Phiên bản đã lưu'})
    call('app.save', {'path': str(path)})
    rows = cmd('file.versions.list')['versions']
    assert len(rows) == 1, rows
    first = rows[0]['id']
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    cmd('file.properties', {'title': 'Thay đổi chưa lưu'})
    before = cmd('file.info')
    cmd('file.versions.snapshot')
    assert len(cmd('file.versions.list')['versions']) == 2
    cmd('file.versions.snapshot')
    assert len(cmd('file.versions.list')['versions']) == 2
    cmd('app.backstage', {'page': 'info'})
    time.sleep(.3)
    call('ui.click', {'label': 'Tải lại lịch sử phiên bản'})
    time.sleep(.2)
    capture('history-info')
    restored = cmd('file.versions.open', {'id': first})
    assert restored['restoredAsCopy']
    copy = cmd('file.info')
    assert copy['properties']['title'] == 'Phiên bản đã lưu', copy
    assert not copy.get('path'), copy
    cmd('file.close')
    after = cmd('file.info')
    assert after['properties']['title'] == before['properties']['title'], after
    assert after['dirty'] == before['dirty'], after
    assert hashlib.sha256(path.read_bytes()).hexdigest() == digest
    try:
        cmd('file.versions.open', {'id': '../source'})
    except RuntimeError:
        pass
    else:
        raise AssertionError('Traversal accepted')
    cmd('file.versions.delete', {'id': first})
    assert len(cmd('file.versions.list')['versions']) == 1
    write('history-runtime.json', {'status': 'PASS', 'checks': ['automatic snapshot', 'manual snapshot', 'deduplication', 'restore as copy', 'preserve unsaved edits', 'preserve source file', 'reject traversal', 'delete snapshot'], 'before': before, 'after': after})
    print('History runtime: PASS')
except Exception as e:
    write('history-runtime.json', {'status': 'FAIL', 'error': str(e)})
    raise
