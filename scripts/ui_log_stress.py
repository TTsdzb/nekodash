#!/usr/bin/env python3
"""Stress the UI with bounded, synthetic WebSocket log bursts (no external core)."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import struct
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from ui_driver import window, wait_for

parser = argparse.ArgumentParser()
parser.add_argument('--binary', default='target/debug/nekodash')
parser.add_argument('--output', default='target/ui-log-stress')
parser.add_argument('--tun-config', action='store_true')
parser.add_argument('--page', choices=['overview','logs'], default='overview')
args = parser.parse_args()
output = Path(args.output).resolve()
output.mkdir(parents=True, exist_ok=True)
start = threading.Event()
stop = threading.Event()
finished = threading.Event()
tun_config={'enable':False,'stack':'FutureStack'}
patches=[]
accept_patch=threading.Event()

def frame(value):
    data = json.dumps(value).encode()
    return b'\x81' + (bytes([len(data)]) if len(data)<126 else b'\x7e'+struct.pack('!H',len(data))) + data

class Core(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *_):
        pass

    def do_PATCH(self):
        body=json.loads(self.rfile.read(int(self.headers.get('Content-Length','0'))))
        patches.append(body)
        if accept_patch.is_set():
            tun_config.update(body.get('tun',{}))
            self.send_response(204)
            self.send_header('Content-Length','0')
            self.end_headers()
            return
        response=json.dumps({'message':'fixture rejects TUN change'}).encode()
        self.send_response(400)
        self.send_header('Content-Type','application/json')
        self.send_header('Content-Length',str(len(response)))
        self.end_headers(); self.wfile.write(response)

    def do_GET(self):
        path=self.path.split('?')[0]
        if self.headers.get('Upgrade','').lower()=='websocket':
            self.send_response(101)
            self.send_header('Upgrade','websocket')
            self.send_header('Connection','Upgrade')
            key=self.headers['Sec-WebSocket-Key']+'258EAFA5-E914-47DA-95CA-C5AB0DC85B11'
            self.send_header('Sec-WebSocket-Accept',base64.b64encode(hashlib.sha1(key.encode()).digest()).decode())
            self.end_headers()
            try:
                if path=='/logs':
                    while not start.wait(.1):
                        if stop.is_set(): return
                    for burst in range(100):
                        self.wfile.write(b''.join(frame({'type':'info','payload':f'burst {burst}:{i}'}) for i in range(1000)))
                        if stop.wait(.05): return
                    self.wfile.write(frame({'type':'info','payload':'stress-finished'}))
                    finished.set()
                    stop.wait(30)
                else:
                    while not stop.is_set():
                        value={'/traffic':{'up':12345,'down':54321},'/memory':{'inuse':123456},'/connections':{'downloadTotal':0,'uploadTotal':0,'connections':[]}}[path]
                        self.wfile.write(frame(value))
                        stop.wait(.1)
            except (BrokenPipeError,ConnectionResetError):
                pass
            return
        values={'/version':{'version':'stress'},'/configs':{'mode':'rule','tun':tun_config},'/proxies':{'proxies':{}},'/providers/proxies':{'providers':{}},'/rules':{'rules':[]},'/providers/rules':{'providers':{}},'/connections':{'downloadTotal':0,'uploadTotal':0,'connections':[]}}
        body=json.dumps(values.get(path,{})).encode()
        self.send_response(200)
        self.send_header('Content-Type','application/json')
        self.send_header('Content-Length',str(len(body)))
        self.end_headers()
        self.wfile.write(body)


server = ThreadingHTTPServer(('127.0.0.1', 0), Core)
threading.Thread(target=server.serve_forever, daemon=True).start()
try:
    with tempfile.TemporaryDirectory() as home:
        url = f"http://127.0.0.1:{server.server_port}/"
        Path(home, 'endpoints.json').write_text(json.dumps({
            'schema_version': 1, 'selected': 'stress',
            'endpoints': [{'id': 'stress', 'label': 'Stress', 'url': url, 'secret': ''}]
        }))
        with window(args.binary, home, output) as ui:
            ui.expect(16, 82, "30466e")
            if args.tun_config:
                ui.click(31, 382)
                ui.expect(16, 382, "30466e")
                ui.capture('tun-unknown-current')
                for accepted in [False, True]:
                    if accepted:
                        accept_patch.set()
                    ui.click(1095, 638)
                    ui.capture('tun-popup')
                    ui.click(1085, 557)
                    wait_for(lambda: len(patches) == (3 if accepted else 1), "stack PATCH")
                    assert patches[-1] == {'tun': {'stack': 'Mips'}}, patches
                    ui.click(1219, 584)
                    wait_for(lambda: len(patches) == (4 if accepted else 2), "enable PATCH")
                    assert patches[-1] == {'tun': {'enable': True}}, patches
                    ui.expect(1214, 577, '30466e' if accepted else '192131')
                    ui.capture('tun-accepted' if accepted else 'tun-rejected')
                print("PASS: TUN settings follow confirmed state")
            else:
                if args.page == 'logs':
                    ui.click(31, 332)
                    ui.expect(16, 332, "30466e")
                ui.capture("before-burst")
                start.set()
                assert finished.wait(30), "Log producer stalled"
                time.sleep(1)
                ui.capture("burst-end")
                if args.page != 'logs':
                    ui.click(31, 332)
                ui.expect(16, 332, "30466e")
                ui.fill(300, 139, "stress-finished")
                ui.capture("latest-log")
                # Verify the filtered payload through the same CSV export as a user.
                ui.click(396, 189)
                ui.expect(280, 140, "192131")
                ui.click(970, 680)
                exports = Path(home, 'exports')
                wait_for(lambda: any(exports.glob("*.csv")), "log export")
                result = next(exports.glob("*.csv")).read_text()
                assert "stress-finished" in result and "burst " not in result, result[:256]
                print("PASS: 100000 logs, latest log searchable and exported")
finally:
    stop.set()
    server.shutdown()
    server.server_close()
