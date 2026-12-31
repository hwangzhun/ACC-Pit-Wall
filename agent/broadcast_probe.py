"""Read-only ACC Broadcasting smoke test. Only sends to the local game."""
import argparse
import collections
import json
import re
import socket
import struct
import time
from pathlib import Path


def sdk_version(source):
    match = re.search(r'\bBROADCASTING_PROTOCOL_VERSION\s*=\s*(\d+)\s*;', source)
    if not match or int(match[1]) not in (2, 3, 4):
        raise ValueError('Review the installed SDK protocol before probing')
    return int(match[1])


def string(text):
    data = text.encode('utf-8')
    return struct.pack('<H', len(data)) + data


def probe(version, settings, seconds):
    port = int(settings['updListenerPort'] if 'updListenerPort' in settings else settings['udpListenerPort'])
    registration = (bytes([1, version]) + string('Pit Wall Observer') +
                    string(settings['connectionPassword']) + struct.pack('<iH', 500, 0))
    counts = collections.Counter()
    names = {2: 'session', 3: 'car', 4: 'entryList', 5: 'track', 6: 'entry', 7: 'event'}
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
        udp.connect(('127.0.0.1', port))
        udp.settimeout(5)
        udp.send(registration)
        reply = udp.recv(65535)
        kind, conn, ok, command = struct.unpack_from('<BiBB', reply)
        if kind != 1 or not ok:
            raise RuntimeError('ACC registration failed')
        try:
            if command:
                raise RuntimeError('Expected a read-only registration')
            for request in (10, 11):
                udp.send(struct.pack('<Bi', request, conn))
            end = time.monotonic() + seconds
            while time.monotonic() < end:
                udp.settimeout(max(0.01, end - time.monotonic()))
                try:
                    packet = udp.recv(65535)
                except socket.timeout:
                    break
                if packet:
                    counts[names.get(packet[0], 'unknown')] += 1
        finally:
            udp.send(struct.pack('<Bi', 9, conn))
    return dict(version=version, registered=True, packets=dict(counts))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('protocol', type=Path, help='Installed BroadcastingNetworkProtocol.cs')
    parser.add_argument('settings', type=Path, help='ACC Config/broadcasting.json')
    parser.add_argument('--seconds', type=int, default=15)
    args = parser.parse_args()
    version = sdk_version(args.protocol.read_text(encoding='utf-8-sig'))
    config = json.loads(args.settings.read_bytes())
    print(json.dumps(probe(version, config, args.seconds), indent=2))
