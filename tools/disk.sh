#!/usr/bin/env bash
# Appends one sample of the WSL disk file's size to scratch/vhdx.log and prints the growth rate since the previous sample.
V='/mnt/c/Users/Julian/AppData/Local/wsl/{b6b2e5ea-7c78-4c6c-8371-62eb9f044d26}/ext4.vhdx'
L=~/projects/card-year-run/scratch/vhdx.log
s=$(stat -c %s "$V"); u=$(cut -d' ' -f1 /proc/uptime)
cfree=$(df -B1 /mnt/c | awk 'NR==2{print $4}'); eused=$(df -B1 / | awk 'NR==2{print $3}')
prev=$(tail -1 "$L" 2>/dev/null)
echo "$u $s $cfree $eused" >> "$L"
awk -v u="$u" -v s="$s" -v c="$cfree" -v e="$eused" -v p="$prev" 'BEGIN{split(p,a," "); printf "vhdx %.1f GB, C: free %.1f GB, ext4 used %.1f GB", s/1e9, c/1e9, e/1e9; if (a[1]>0) printf "; since last sample (%.0f s): vhdx %+.2f GB = %.1f GB/h", u-a[1], (s-a[2])/1e9, (s-a[2])/1e9/((u-a[1])/3600); printf "\n"}'
