"""Ctrl-Z of `run --kill-seed` for longer than a life's time limit. usage: ctrlz.py LIMIT_S(0: the default, 900) STOP_S DIR WORLD [DELAY_S]"""
import os, signal, shutil, subprocess, sys, time
limit, stop, d, world = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3], sys.argv[4]; delay = float(sys.argv[5]) if len(sys.argv) > 5 else 0
B = "/home/claude/nc/target/release/card-year"; env = dict(os.environ)
if limit: env["NC_CONFORMANCE_TIMEOUT_S"] = str(limit)
shutil.rmtree(d, ignore_errors=True)
subprocess.run(["nice", "-n", "15", B, "generate", "--world", world, "--dir", d], check=True, capture_output=True)
p = subprocess.Popen([B, "run", "--world", world, "--dir", d, "--kill-seed", "7", "--kills", "3"], env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, preexec_fn=lambda: os.nice(15))
kids = lambda: open(f"/proc/{p.pid}/task/{p.pid}/children").read().split()
while p.poll() is None and not kids(): time.sleep(0.0005)
time.sleep(delay)
os.kill(p.pid, signal.SIGSTOP); print("stopped; lives alive:", kids(), flush=True); time.sleep(stop); os.kill(p.pid, signal.SIGCONT)
o, e = p.communicate(); print("exit", p.returncode); print("\n".join(o.splitlines()[-2:])); print(e.strip()[-400:])
again = subprocess.run([B, "run", "--world", world, "--dir", d, "--kill-seed", "7", "--kills", "3"], capture_output=True, text=True)
print("same command again: exit", again.returncode, (again.stdout.splitlines() or [""])[-1], again.stderr.strip()[-200:]); shutil.rmtree(d, ignore_errors=True)
