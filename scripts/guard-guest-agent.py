"""Serial VM only. Replace the graphical end of the user socket with fixture input."""
from pathlib import Path
import socket
import struct
s = socket.socket(fileno=0)
assert struct.unpack("3i",s.getsockopt(socket.SOL_SOCKET,socket.SO_PEERCRED,12))[1] == 0
size, = struct.unpack("<I",s.recv(4,socket.MSG_WAITALL))
assert size < 160 and s.recv(size,socket.MSG_WAITALL) in (b"reader",b"calculator")
pin = b"guest-kiss-only" if Path("/tmp/answer").read_text().strip()=="yes" else b"wrong"
s.sendall(struct.pack("<I",len(pin))+pin)
assert s.recv(1) in (b"0",b"1")
