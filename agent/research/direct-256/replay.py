"""Offline parser regression using only empty-server captures and artificial rows."""
import csv
from pathlib import Path
import struct
import subprocess
import tempfile

root = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory() as tmp:
    exe = Path(tmp) / 'decode'
    subprocess.run(['cc', '-std=c11', '-Wall', '-Wextra', '-Werror', 'weather.c', '-o', exe],
                   cwd=root, check=True)

    def check(data, expected=True):
        proc = subprocess.run([exe], input=data, stdout=subprocess.PIPE)
        assert proc.returncode == (0 if expected else 1), (data.hex(), proc.returncode)
        return proc.stdout.decode()

    with (root / 'empty-256.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    assert len(rows) == 47
    for row in rows:
        result = check(bytes.fromhex(row['payload_hex']))
        assert 'timers=0  rows=0/0  bytes=107' in result
        if row['case'] == 'rain':
            assert 'cloud=0.900  rain=0.600' in result
        if row['case'] == 'noon':
            assert 'sim=13:00:00  air=24.29 C  road=32.43 C' in result
    base = bytes.fromhex(rows[0]['payload_hex'])
    # Seven timer flags can move the weather data. A length-prefixed
    # synthetic label follows the weather. It must never appear in output.
    label = b'private'
    suffix = (bytes([1]) + bytes(5) + struct.pack('<H', len(label)) + label
              + bytes(2) + bytes([1]) + bytes(4))
    for flags in range(128):
        timers = b''.join((bytes([1]) + struct.pack('<f', i*1100)) if flags & (1 << i)
                          else bytes([0]) for i in range(7))
        frame = base[:7] + timers + base[14:-2] + suffix
        result = check(frame)
        assert 'rows=1/1' in result and 'private' not in result and 'air=15.93' in result
    for i in range(len(frame)):
        check(frame[:i], False)
    for invalid in (base + b'x', bytes(107), base[:7] + bytes([2]) + base[8:],
                    base[:65] + struct.pack('<f', float('nan')) + base[69:],
                    base[:85] + struct.pack('<f', 2) + base[89:], bytes(2049)):
        check(invalid, False)
    print('PASS: 47 captured packets, 128 synthetic timer layouts, truncated and invalid inputs')
