#!/usr/bin/env python3
"""Compare this machine's clocks with the Windows host's clock (an outside reference).

Usage: clocks.py SAMPLES INTERVAL_SECONDS
Each sample: the host's local time of day (cmd.exe %TIME%, 10 ms steps), then at once the raw monotonic clock,
the adjusted monotonic clock, the boot-time clock and the wall clock of this WSL instance.
The last lines give, from the first to the last sample, how far each clock advanced per host second.
"""
import subprocess, sys, time

def host_seconds():
    t0 = time.clock_gettime(time.CLOCK_MONOTONIC_RAW)
    out = subprocess.run(["/mnt/c/Windows/System32/cmd.exe", "/c", "echo %TIME%"], capture_output=True, text=True,
                         cwd="/mnt/c/Windows").stdout.strip()
    t1 = time.clock_gettime(time.CLOCK_MONOTONIC_RAW)
    h, m, rest = out.replace(",", ".").split(":")
    return int(h) * 3600 + int(m) * 60 + float(rest), out, t1 - t0

def sample():
    host, text, took = host_seconds()
    return {
        "host": host, "text": text, "took": took,
        "raw": time.clock_gettime(time.CLOCK_MONOTONIC_RAW),
        "mono": time.clock_gettime(time.CLOCK_MONOTONIC),
        "boot": time.clock_gettime(time.CLOCK_BOOTTIME),
        "wall": time.clock_gettime(time.CLOCK_REALTIME),
    }

def main():
    n, every = int(sys.argv[1]), float(sys.argv[2])
    first = prev = None
    for i in range(n):
        s = sample()
        load = open("/proc/loadavg").read().split()[0]
        wall_tod = time.strftime("%H:%M:%S", time.localtime(s["wall"]))
        line = f"{i:3d} host {s['text']} wsl-wall {wall_tod} call {s['took']*1000:6.1f} ms load {load}"
        if prev:
            dh = s["host"] - prev["host"]
            line += "  per host second: raw %.4f mono %.4f boot %.4f wall %.4f" % tuple(
                (s[k] - prev[k]) / dh for k in ("raw", "mono", "boot", "wall"))
        print(line, flush=True)
        first = first or s
        prev = s
        if i + 1 < n:
            time.sleep(every)
    dh = prev["host"] - first["host"]
    if dh > 0:
        print("whole span: host %.2f s; per host second: raw %.5f mono %.5f boot %.5f wall %.5f" % (
            (dh,) + tuple((prev[k] - first[k]) / dh for k in ("raw", "mono", "boot", "wall"))), flush=True)

main()
