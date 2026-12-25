"""Test vectors for rules version 4 (interest): python3 vectors.py write FILE COUNT, or python3 vectors.py check FILE.
Provisional: built on the draft's recommended option. Julian has not ruled.

A vector is a stream of streams.py (whose first lines describe the records) with the state on which models A and B agree:
  ingress_sha256   of the stream as 128-byte records: sequence_id is the position from 1, or the id of a CHECKPOINT; every
                   record has CRC_PRESENT and its CRC; legs carry merchant 77 and mcc 5411
  slots            every slot that is not all zero after the last record, {slot id: 64 bytes in hex}
  table_sha256     of all slots in slot order
  dead, emitted    positions in the stream, from 0, of the records dead-lettered (each with reason 11, operator 0) and emitted"""
import hashlib, itertools, json, sys
import compare, streams

def state(st):
    a, dead, emitted, recs = compare.run(st); t = a.table()
    assert all(d[45] == 0 and int.from_bytes(d[46:48], "little") == 11 for d in a.dlq)
    return dict(ingress_sha256=hashlib.sha256(b"".join(recs)).hexdigest(), table_sha256=hashlib.sha256(t).hexdigest(),
                dead=dead, emitted=emitted, slots={str(k // 64): t[k:k + 64].hex() for k in range(0, len(t), 64) if any(t[k:k + 64])})

if __name__ == "__main__":
    if sys.argv[1] == "write":
        out = []
        for seed in itertools.count(1):
            if len(out) == int(sys.argv[3]): break
            st = streams.make(seed, small=True)
            if st["params"]["R"] == 4: st["final"] = state(st); out.append(st)
        with open(sys.argv[2], "w") as f:
            f.write("[\n" + ",\n".join(json.dumps(v, separators=(",", ":")) for v in out) + "\n]\n")
        print(len(out), "vectors written")
    else:
        vs = json.load(open(sys.argv[2])); wrong = [v["seed"] for v in vs if state(v) != v["final"]]
        print(len(vs), "vectors,", len(wrong), "wrong", wrong); sys.exit(bool(wrong))
