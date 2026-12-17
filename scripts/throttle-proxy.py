#!/usr/bin/env python3
"""A tiny HTTP CONNECT proxy that paces the bytes it forwards.

Built for photographing a download that is over before a screenshot can catch it: point a
launcher at it with HTTPS_PROXY and the same fetch takes minutes instead of milliseconds.
Usage: throttle.py [port] [KB/s]
"""
import socket, sys, threading, time

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8899
RATE = (int(sys.argv[2]) if len(sys.argv) > 2 else 200) * 1024


def pump(src, dst):
    chunk = max(512, RATE // 20)
    while True:
        try:
            data = src.recv(chunk)
        except OSError:
            break
        if not data:
            break
        try:
            dst.sendall(data)
        except OSError:
            break
        time.sleep(len(data) / RATE)
    for s in (src, dst):
        try:
            s.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass


def handle(conn):
    try:
        head = b""
        while b"\r\n\r\n" not in head:
            d = conn.recv(4096)
            if not d:
                return
            head += d
        method, target, _ = head.split(b"\r\n")[0].decode().split()
        if method != "CONNECT":
            conn.sendall(b"HTTP/1.1 405 Method Not Allowed\r\n\r\n")
            return
        host, _, port = target.partition(":")
        up = socket.create_connection((host, int(port or 443)))
        conn.sendall(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        a = threading.Thread(target=pump, args=(conn, up), daemon=True)
        b = threading.Thread(target=pump, args=(up, conn), daemon=True)
        a.start(); b.start(); a.join(); b.join()
    except Exception:
        pass
    finally:
        try:
            conn.close()
        except OSError:
            pass


srv = socket.socket()
srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
srv.bind(("127.0.0.1", PORT))
srv.listen(64)
print("throttle proxy on 127.0.0.1:%d at %d KB/s" % (PORT, RATE // 1024), flush=True)
while True:
    c, _ = srv.accept()
    threading.Thread(target=handle, args=(c,), daemon=True).start()
