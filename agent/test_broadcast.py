import socket
import struct
import unittest
from concurrent.futures import ThreadPoolExecutor
from broadcast_probe import probe, sdk_version


class Broadcast(unittest.TestCase):
    def test_protocol(self):
        with self.assertRaises(ValueError):
            sdk_version('BROADCASTING_PROTOCOL_VERSION = 99;')
        version = sdk_version('public const int BROADCASTING_PROTOCOL_VERSION = 4;')
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as peer, ThreadPoolExecutor() as pool:
            peer.bind(('127.0.0.1', 0))
            peer.settimeout(2)
            future = pool.submit(probe, version, {'updListenerPort': peer.getsockname()[1],
                                                  'connectionPassword': 'test'}, 0.2)
            packet, addr = peer.recvfrom(4096)
            self.assertEqual(packet[:2], b'\x01\x04')
            self.assertEqual(packet[-6:], struct.pack('<iH', 500, 0))
            peer.sendto(struct.pack('<BiBBH', 1, 42, 1, 0, 0), addr)
            for request in (10, 11):
                self.assertEqual(peer.recv(4096), struct.pack('<Bi', request, 42))
            peer.sendto(b'\x03', addr)
            self.assertEqual(peer.recv(4096), struct.pack('<Bi', 9, 42))
            self.assertEqual(future.result()['packets'], {'car': 1})
