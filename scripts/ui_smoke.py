#!/usr/bin/env python3
"""Exercise native nsh controls against an isolated loopback Mihomo."""
import argparse
from contextlib import ExitStack
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import shutil
import socket
import tempfile
import threading
import time
import urllib.request

from ui_driver import running, wait_for, window

parser = argparse.ArgumentParser()
parser.add_argument("--binary", default="target/debug/nekodash")
parser.add_argument("--mihomo", default=shutil.which("mihomo"))
parser.add_argument("--size", choices=["1280x820", "390x844"], default="1280x820")
parser.add_argument("--output", type=Path, default=Path("target/ui-smoke"))
args = parser.parse_args()
if not args.mihomo:
    parser.error("Provide --mihomo with a test executable")
output = args.output.resolve()
output.mkdir(parents=True, exist_ok=True)
temporary = tempfile.TemporaryDirectory(prefix="nekodash-ui-smoke-")
home = Path(temporary.name)


def port():
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]


class Delay(BaseHTTPRequestHandler):
    def do_GET(self):
        time.sleep(.03)
        self.send_response(204)
        self.end_headers()

    do_HEAD = do_GET


server = ThreadingHTTPServer(("127.0.0.1", 0), Delay)
core_port, proxy_port = port(), port()
delay_port, chart_port = server.server_port, port()
config=f'''external-controller: 127.0.0.1:{core_port}
secret: ui-fixture
mixed-port: {proxy_port}
bind-address: 127.0.0.1
port: 0
socks-port: 0
redir-port: 0
tproxy-port: 0
allow-lan: false
mode: rule
log-level: debug
ipv6: false
tun:
  enable: false
profile:
  store-selected: false
proxies:
'''
for name in ['Hong Kong 01', 'Hong Kong 02', 'Tokyo 01', 'Tokyo 02', 'Singapore 01',
             'Singapore 02', 'Los Angeles 01', 'London 01']:
    config += f'  - name: {name}\n    type: direct\n'
config+=f'''proxy-groups:
  - name: Proxy
    type: select
    url: http://127.0.0.1:{delay_port}/delay
    proxies: [Hong Kong 01, Hong Kong 02, Tokyo 01, Tokyo 02, Singapore 01, Singapore 02, Los Angeles 01, London 01, DIRECT, REJECT]
  - name: Streaming
    type: select
    url: http://127.0.0.1:{delay_port}/delay
    use: [fixture-provider]
    proxies: [Tokyo 01, Singapore 01, Los Angeles 01, DIRECT]
  - name: Development
    type: select
    proxies: [Proxy, Hong Kong 01, Tokyo 01, DIRECT]
  - name: Fallback
    type: select
    proxies: [Proxy, DIRECT, REJECT]
proxy-providers:
  fixture-provider:
    type: file
    path: provider.yaml
    health-check:
      enable: false
      url: http://127.0.0.1:{delay_port}/delay
rule-providers:
  fixture-rules:
    type: file
    behavior: domain
    format: yaml
    path: rules.yaml
rules:
  - DOMAIN-SUFFIX,example.com,Proxy
  - DST-PORT,{chart_port},Development
  - DOMAIN-SUFFIX,github.com,Development
  - DOMAIN-SUFFIX,youtube.com,Streaming
  - RULE-SET,fixture-rules,Proxy
'''
for index in range(8):
    config += f'  - DOMAIN,sort-{index}.example.test,DIRECT\n'
config += '  - MATCH,Fallback\n'
(home/'config.yaml').write_text(config)
(home/'provider.yaml').write_text('proxies:\n  - name: Provider Direct\n    type: direct\n')
(home/'rules.yaml').write_text('payload:\n  - example.test\n')


def core_request(path):
    request = urllib.request.Request(url + path, headers={"Authorization": "Bearer ui-fixture"})
    with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(request, timeout=3) as r:
        return json.load(r)


def settings():
    return json.loads((data / "settings.json").read_text())


def traffic(stack, destination, size):
    listener = stack.enter_context(socket.socket())
    listener.settimeout(5)
    listener.bind(("127.0.0.1", destination))
    listener.listen()
    address = f"127.0.0.1:{listener.getsockname()[1]}"
    tunnel = stack.enter_context(socket.create_connection(("127.0.0.1", proxy_port), timeout=5))
    tunnel.sendall(f"CONNECT {address} HTTP/1.1\r\nHost: {address}\r\n\r\n".encode())
    peer = stack.enter_context(listener.accept()[0])
    assert b"200" in tunnel.recv(4096)
    peer.sendall(b"x" * size)
    while size:
        chunk = tunnel.recv(size)
        assert chunk, "Fixture connection closed during transfer"
        size -= len(chunk)


def desktop(ui):
    ui.click(31, 130)
    ui.expect(16, 132, "30466e")
    ui.capture("proxies")
    ui.click(364, 351)
    wait_for(lambda: core_request("proxies/Proxy")["now"] == "Hong Kong 02", "node selection")
    ui.expect(303, 370, "30466e")
    ui.capture("chosen")
    ui.click(258, 340)
    wait_for(lambda: any(h["delay"] > 0 for h in core_request("proxies/Hong%20Kong%2001")["history"]),
             "node latency")
    assert core_request("proxies/Proxy")["now"] == "Hong Kong 02"
    ui.click(1036, 430)
    wait_for(lambda: any(h["delay"] > 0 for h in
                         core_request("providers/proxies/fixture-provider")["proxies"][0]["history"]),
             "provider node latency")
    assert core_request("proxies/Streaming")["now"] == "Tokyo 01"
    ui.capture("latency")
    ui.click(568, 260)
    ui.xd("type", "--delay", 60, "Tokyo")
    wait_for(lambda: settings()["proxy_group_search_queries"].get("Proxy") == "Tokyo",
             "group filter")
    ui.capture("query")
    ui.click(1234, 94)
    ui.expect(280, 140, "192131")
    ui.capture("settings")
    ui.xd("key", "Escape")
    time.sleep(.4)
    ui.click(31, 82)
    traffic(sockets, chart_port, 40960)
    traffic(sockets, 0, 8192)
    wait_for(lambda: len(core_request("connections").get("connections") or []) == 2,
             "two live connections")
    time.sleep(2)
    ui.capture("overview-charts")
    for i, page in enumerate(["rules", "connections", "traffic", "logs", "config"], 2):
        ui.click(31, 82+i*50)
        ui.expect(16, 82+i*50, "30466e")
        ui.capture(page)
        if page == "rules":
            def disabled():
                return core_request("rules")["rules"][0].get("extra", {}).get("disabled", False)

            ui.click(120, 293)
            wait_for(disabled, "disable first rule")
            time.sleep(.5)
            ui.capture("disabled")
            ui.click(120, 293)
            wait_for(lambda: not disabled(), "enable first rule")
            ui.click(184, 247)
            ui.capture("sorted")
            first = (162, 274, 218, 310)
            before = ui.screen().crop(first).tobytes()
            ui.xd("key", "space")
            wait_for(lambda: ui.screen().crop(first).tobytes() != before, "keyboard sort")
            ui.capture("keyboard-sort")
            ui.click(475, 293, 2)
            ui.expect(280, 140, "192131")
            ui.capture("details")
            ui.xd("key", "Escape")
            time.sleep(.4)
        if page == "connections":
            ui.click(590, 247)
            ui.xd("key", "space")
            time.sleep(.4)
            ui.capture("connections-sorted")
            active = core_request("connections")["connections"]
            top = max(active, key=lambda c: int(c["metadata"]["destinationPort"]))
            ui.click(123, 293)
            wait_for(lambda: len(core_request("connections")["connections"]) == 1,
                     "close sorted connection")
            assert core_request("connections")["connections"][0]["id"] != top["id"]
            time.sleep(1)
            ui.click(123, 293)
            wait_for(lambda: not core_request("connections").get("connections"), "close last")
        if page == "logs":
            ui.click(396, 189)
            ui.expect(280, 140, "192131")
            ui.capture("export")
            ui.click(970, 680)
            wait_for(lambda: any((data / "exports").glob("*.csv")), "CSV export")
            time.sleep(.4)
    ui.click(182, 93)
    ui.capture("panel")
    ui.click(265, 93)
    ui.capture("dns")
    ui.click(31, 792)
    ui.expect(2, 2, "fcfdff")
    ui.capture("light")
    ui.click(32, 31)
    ui.expect(160, 450, "fcfdff")
    ui.capture("expanded")


def mobile(ui):
    for x, page in [(117, "proxies"), (272, "rules")]:
        ui.click(x, 815)
        ui.expect(x-25, 814, "30466e")
        ui.capture(page)
    ui.click(193, 807)
    ui.expect(19, 743, "192131")
    ui.capture("more")
    ui.click(315, 740)
    ui.expect(22, 179, "192131")
    ui.capture("config")


url = f"http://127.0.0.1:{core_port}/"
data = home / "data"
narrow = args.size == "390x844"
cx = 195 if narrow else 640
dy = 12 if narrow else 0
with ExitStack() as sockets, server, temporary, (output / "core.log").open("w") as log, running(
        [args.mihomo, "-d", str(home)], stdout=log), window(
        args.binary, data, output, args.size) as ui:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    ui.expect(cx, 505+dy, "a8bffa")
    # Native images are decoded asynchronously after the first frame.
    wait_for(lambda: ui.screen().crop((cx-94, 105+dy, cx-56, 139+dy))
             .convert("L").getextrema()[1] > 180, "application logo")
    ui.capture("connect")
    ui.fill(cx, 380+dy, url)
    ui.fill(cx, 460+dy, "wrong")
    ui.xd("key", "Return")
    ui.expect(cx-80, 24, "192131")
    ui.capture("authentication-error")
    assert not (data / "endpoints.json").exists()
    ui.fill(cx, 460+dy, "ui-fixture")
    ui.click(cx, 514+dy)
    wait_for((data / "endpoints.json").exists, "saved endpoint")
    ui.expect(16, 810 if narrow else 82, "30466e")
    time.sleep(.4)
    ui.capture("overview")
    (mobile if narrow else desktop)(ui)
    server.shutdown()
print(f"PASS {args.size} — {output}")
