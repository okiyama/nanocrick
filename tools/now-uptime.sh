#!/usr/bin/env bash
# Time of day in CST computed from /proc/uptime (the wall clock of this machine steps backwards under load).
# Anchor: uptime 19312.54 s was 00:43:00 CST on 24 Dec 2026. Start of the run: 21:26:52 CST on 23 Dec.
awk '{u=$1; t=43*60 + (u-19312.54); if (t<0) t+=86400; h=int(t/3600); m=int((t%3600)/60); s=int(t%60);
      e=t+ (24*3600 - (21*3600+26*60+52)); printf "%02d:%02d:%02d CST (uptime clock), %dh%02dm into the run, load %s\n", h, m, s, int(e/3600), int((e%3600)/60), L}' L="$(cut -d' ' -f1 /proc/loadavg)" /proc/uptime
