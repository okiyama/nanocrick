"""Test vectors for disputes: python3 vectors.py write FILE COUNT, or python3 vectors.py check FILE.
Provisional: built on the draft's recommended option. Julian has not ruled.

A vector is a stream of streams.py (whose first lines describe the records) with the state on which models A and B agree:
  ingress_sha256   of the stream as 128-byte records: sequence_id counts from 1 the records other than CHECKPOINTs,
                   and a CHECKPOINT has its own number from 1, as model_a.Stream writes them
  table_sha256     of all slots in slot order after the last record
  slots            every slot that is not all zero, {slot id: 64 bytes in hex}
  dead, emitted    SHA-256 of the dead-letter records and of the egress records, one after the other"""
import hashlib, json, sys
import compare, streams
H = lambda b: hashlib.sha256(b).hexdigest()

def state(st):
    a, recs = compare.run(st); t = a.image()
    return dict(ingress_sha256=H(b"".join(recs)), table_sha256=H(t), dead=H(b"".join(a.dlq)), emitted=H(b"".join(a.egress)),
                slots={str(k // 64): t[k:k + 64].hex() for k in range(0, len(t), 64) if any(t[k:k + 64])})

if __name__ == "__main__":
    if sys.argv[1] == "write":
        out = []
        for seed in range(int(sys.argv[3])): st = streams.make(seed); st["final"] = state(st); out.append(st)
        with open(sys.argv[2], "w") as f: f.write("[\n" + ",\n".join(json.dumps(v, separators=(",", ":")) for v in out) + "\n]\n")
        print(len(out), "vectors written")
    else:
        vs = json.load(open(sys.argv[2])); wrong = [v["seed"] for v in vs if state(v) != v["final"]]
        print(len(vs), "vectors,", len(wrong), "wrong", wrong); sys.exit(bool(wrong))
