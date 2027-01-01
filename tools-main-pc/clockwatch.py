# Watches the wall clock against the steady clock and writes one line a minute:
# how many backward steps of the wall clock were seen, the largest, and how fast the steady clock ran against the raw one.
# usage: python3 -I clockwatch.py LOGFILE   (runs until killed)
import sys, time
log = open(sys.argv[1], "a", buffering=1)
R, M, RAW = time.CLOCK_REALTIME, time.CLOCK_MONOTONIC, time.CLOCK_MONOTONIC_RAW
g = time.clock_gettime
while True:
    m0, raw0, prev = g(M), g(RAW), g(R)
    back, worst, fwd = 0, 0.0, 0
    while g(M) - m0 < 60:
        time.sleep(0.02)
        r = g(R)
        d = r - prev
        if d < 0:
            back += 1; worst = min(worst, d)
        elif d > 1.0:
            fwd += 1
        prev = r
    log.write("%s back %d worst %.3f s forward>1s %d mono/raw %.5f load %s\n" % (
        time.strftime("%Y-%m-%dT%H:%M:%S"), back, worst, fwd, (g(M) - m0) / (g(RAW) - raw0), open("/proc/loadavg").read().split()[0]))
