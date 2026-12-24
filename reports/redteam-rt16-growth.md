# rt16-growth: the year at 10,000 accounts

## Result
Not completed. Step 1 was stopped by hand (SIGTERM to its own card-year process) because /mnt/c had 73 GB free, below the 75 GB floor.
The drop from 86 GB to 73 GB was not this run's files (its directory held 196 MB); other agents share the disk.
The program itself did not fail. It was still writing the input stream (ingress.bin.tmp); no epoch had been run.
Steps 2 to 5 were not run: no digest, no counts, no check, compare, summary or killed run.

## Numbers
| Step | Exit | Duration | Peak RSS |
|---|---|---|---|
| 1 run | 143 (SIGTERM, ours) | 965 s by host clock, 1060.4 s by /proc/uptime | 1,294,980 kB |
| 2-5 | not run | - | - |

- CPU: 569.4 s user, 14.5 s system (60 % of one CPU; load average 38 to 75).
- Files at the stop: command.lock 0 bytes, ingress.bin.tmp 195,821,568 bytes (1,529,856 records of 128 bytes).
- Estimate, not measured: 10 x 766,032 records = about 981 MB of input, so about 20 % was written. At the average rate so far, input
  generation alone would take about 80 minutes on this loaded machine. RESULTS.md records 58.7 s for a whole year run at 1,000
  accounts on a quiet machine, so the two are not comparable and no scaling law follows from this.
- --accounts 10000 was accepted; nothing else was changed.
- Disk: / 110 GB used, 847 GB free before; 118 GB used, 839 GB free after removal. /mnt/c 86 GB free before; 73 GB free after.
- Cleanup: y10k and step.sh removed; only rt16-growth/log remains.

## Log (steps.log)
```
== 1-run
cmd: nice -n 5 /usr/bin/time -v timeout 5400 card-year run --world year --accounts 10000 --dir /home/julian/projects/card-year-run/redteam/rt16-growth/y10k
start: 07:46:04 CST (host clock), 10h19m into the run, load 38.35
Filesystem      Size  Used Avail Use% Mounted on
/dev/sdd       1007G  110G  847G  12% /
C:\             931G  846G   86G  91% /mnt/c
               total        used        free      shared  buff/cache   available
Mem:           27057        2915       16765           4        7710       24142
Swap:           7168          65        7102
STOP 08:02:08 CST (host clock), 10h35m into the run, load 55.08 up=47924.05: /mnt/c avail    73G < 75G; sending SIGTERM to own card-year pid 330887
exit: 143
duration_s: 1060.4
	Elapsed (wall clock) time (h:mm:ss or m:ss): 16:04.32
	Maximum resident set size (kbytes): 1294980
end: 08:02:09 CST (host clock), 10h35m into the run, load 55.08
Filesystem      Size  Used Avail Use% Mounted on
/dev/sdd       1007G  118G  838G  13% /
C:\             931G  859G   73G  93% /mnt/c
```

## /usr/bin/time -v, step 1
```
Command terminated by signal 15
	Command being timed: "timeout 5400 /home/julian/projects/card-year-run/redteam/bin/card-year run --world year --accounts 10000 --dir /home/julian/projects/card-year-run/redteam/rt16-growth/y10k"
	User time (seconds): 569.43
	System time (seconds): 14.46
	Percent of CPU this job got: 60%
	Elapsed (wall clock) time (h:mm:ss or m:ss): 16:04.32
	Average shared text size (kbytes): 0
	Average unshared data size (kbytes): 0
	Average stack size (kbytes): 0
	Average total size (kbytes): 0
	Maximum resident set size (kbytes): 1294980
	Average resident set size (kbytes): 0
	Major (requiring I/O) page faults: 99
	Minor (reclaiming a frame) page faults: 323137
	Voluntary context switches: 4981
	Involuntary context switches: 400864
	Swaps: 0
	File system inputs: 109328
	File system outputs: 382464
	Socket messages sent: 0
	Socket messages received: 0
	Signals delivered: 0
	Page size (bytes): 4096
	Exit status: 0
```

## Progress samples (host time, uptime s, RSS kB, CPU time, ingress bytes)
```
sample 07:56:45 CST (host clock), 10h29m into the run, load 54.60 up=47569.47 1295532 00:06:30 130940928
sample 07:59:14 CST (host clock), 10h32m into the run, load 65.36 up=47733.82 1295532 00:08:05 160235520
sample 08:01:54 CST (host clock), 10h35m into the run, load 57.50 up=47908.95 1292100 00:09:33 192544768
sample 08:02:08 CST (host clock), 10h35m into the run, load 55.08 up=47924.32 1292100 00:09:43 195821568
```
