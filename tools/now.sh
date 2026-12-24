#!/usr/bin/env bash
# Time of day in CST from the Windows host's clock (cmd.exe %TIME%), which is the reference for this run.
# Why not this machine's clocks: under load WSL's time correction runs the wall clock, the adjusted monotonic clock
# and the uptime clock up to 10 % fast and steps the wall clock back (BREAKS B-017; tools/clocks.py shows the rates).
# Start of the run: 21:26:52 CST on 23 Dec 2026. Without interop: the last host reading plus the uptime since then,
# taken as 8 % fast, marked "estimated".
last=/home/julian/projects/card-year-run/tools/.last-host-time; up=$(cut -d. -f1 /proc/uptime)
t=$( (cd /mnt/c/Windows 2>/dev/null && timeout 15 /mnt/c/Windows/System32/cmd.exe /c "echo %TIME%" 2>/dev/null) | tr -d '\r ' )
if [[ "$t" =~ ^([0-9]{1,2}):([0-9]{2}):([0-9]{2}) ]]; then
  now=$((10#${BASH_REMATCH[1]}*3600 + 10#${BASH_REMATCH[2]}*60 + 10#${BASH_REMATCH[3]})); echo "$now $up" > "$last"; how="host clock"
elif [ -s "$last" ]; then read -r n0 u0 < "$last"; now=$(( n0 + (up - u0) * 100 / 108 )); how="estimated"
else echo "no host clock"; exit 1; fi
start=$((21*3600 + 26*60 + 52)); e=$(( now >= start ? now - start : now + 86400 - start ))
printf "%02d:%02d:%02d CST (%s), %dh%02dm into the run, load %s\n" $((now/3600)) $(((now%3600)/60)) $((now%60)) "$how" $((e/3600)) $(((e%3600)/60)) "$(cut -d' ' -f1 /proc/loadavg)"
