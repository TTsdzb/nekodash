"""Linux smoke tests. Each run owns a virtual X display and a data directory."""
from contextlib import contextmanager
import os
from pathlib import Path
import subprocess
import time

from PIL import ImageGrab


def wait_for(check, description, timeout=12):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(.1)
    raise AssertionError(f"Timed out waiting for {description}")


@contextmanager
def running(argv, **kwargs):
    with subprocess.Popen(argv, **kwargs) as proc:
        try:
            yield proc
        finally:
            proc.terminate()
            try:
                proc.wait(10)
            except subprocess.TimeoutExpired:
                proc.kill()


class Window:
    def __init__(self, app, display, output):
        self.app, self.display, self.output = app, display, output

    def xd(self, *args):
        subprocess.run(["xdotool", *map(str, args)], check=True,
                       env=dict(os.environ, DISPLAY=self.display))

    def click(self, x, y, count=1):
        self.xd("mousemove", x, y, "click", "--repeat", count, 1)
        self.xd("mousemove", 0, 0)
        time.sleep(.35)

    def fill(self, x, y, value):
        self.click(x, y)
        self.xd("key", "ctrl+a")
        self.xd("type", "--delay", 30, value)
        time.sleep(.35)

    def screen(self):
        assert self.app.poll() is None, "NekoDash stopped, see app.log"
        return ImageGrab.grab(xdisplay=self.display)

    def color(self, x, y, target):
        pixel = self.screen().getpixel((x, y))
        return all(abs(a-b) <= 2 for a, b in zip(pixel, bytes.fromhex(target)))

    def expect(self, x, y, color):
        wait_for(lambda: self.color(x, y, color), f"{color} at {x}, {y}")

    def capture(self, name):
        self.screen().save(self.output / f"{name}.png")


@contextmanager
def window(binary, home, output, size="1280x820"):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    with running(["Xvfb", "-displayfd", "1", "-screen", "0", size+"x24",
                  "-nolisten", "tcp"], stdout=subprocess.PIPE, text=True) as x:
        display = ":" + str(int(x.stdout.readline()))
        env = dict(os.environ, DISPLAY=display, GDK_BACKEND="x11", GSK_RENDERER="cairo",
                   GDK_SCALE="1", GTK_IM_MODULE="gtk-im-context-simple",
                   NEKODASH_DATA_DIR=str(home), NEKODASH_WINDOW_SIZE=size)
        with (output / "app.log").open("w") as log, running(
                [str(Path(binary).resolve())], env=env, stdout=log, stderr=log) as app:
            ui = Window(app, display, output)
            try:
                yield ui
            except Exception:
                if app.poll() is None:
                    ui.capture("failure")
                raise
    assert "panicked at" not in (output / "app.log").read_text()
