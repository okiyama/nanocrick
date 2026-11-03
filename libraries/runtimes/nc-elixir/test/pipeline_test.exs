defmodule Nanocrick.PipelineTest do
  use ExUnit.Case, async: false
  import Nanocrick.Test.Helpers
  alias Nanocrick.{Pipeline, State, Wire}
  alias Nanocrick.Fraud
  alias Nanocrick.Test.Datagen

  @moduletag timeout: 600_000

  # A small stream: records 1..10 on domains 0..9, a CHECKPOINT (epoch 1), END_OF_STREAM.
  defp small_stream do
    recs =
      for i <- 1..10 do
        Datagen.encode(%{
          seq: i, ts: 1_000_000 + i, dom: i - 1, cat: 5411, st: 1, lay: 1, pv: 100, sv: 7, crc: 0, rf: 0, di: 0, dr: 0,
          scratch: <<0::128>>, payload: <<0::512>>
        })
      end

    control = fn st, seq ->
      Datagen.encode(%{seq: seq, ts: 0, dom: 0, cat: 0, st: st, lay: 0, pv: 0, sv: 0, crc: 0, rf: 0, di: 0, dr: 0,
                       scratch: <<0::128>>, payload: <<0::512>>})
    end

    recs ++ [control.(0xFF, 1), control.(0xFE, 0)]
  end

  defp config(d, ops, partition, extra \\ []) do
    [in: p(d, "in.bin"), out: p(d, "out.bin"), dlq: p(d, "dlq.bin"), savepoint: p(d, "sp"), slot_count: 3000,
     layout_id: 1, profile_id: 1, operators: ops, partition: partition] ++ extra
  end

  # --- misbehaving operators (conformance-design §6.1) at record sequence_id 5 ---

  defmodule Mid do
    @moduledoc false
    defmacro __using__(behavior) do
      quote do
        @behaviour Nanocrick.Operator
        def info, do: %Nanocrick.OpInfo{name: "test.mid", layout_id: 1, profile_id: 1,
                                        owned_slot_bytes: 0x0000_0002_0000_FF00, owned_scratch_bytes: 0x2,
                                        algebra_flags: 0x07}
        def apply(ctx, %Nanocrick.Wire{sequence_id: 5} = w, slot), do: unquote(behavior).(ctx, w, slot)
        def apply(ctx, w, slot), do: Nanocrick.Fraud.Velocity.apply(ctx, w, slot)
      end
    end
  end

  defmodule BadVerdict, do: use(Mid, fn _c, w, _s -> {:maybe, w} end)
  defmodule MisplacedReject, do: use(Mid, fn _c, w, _s -> {:reject, w} end)
  defmodule MisplacedEmit, do: use(Mid, fn _c, w, _s -> {:emit, w} end)
  defmodule Raises, do: use(Mid, fn _c, _w, _s -> raise "operator bug" end)
  defmodule WritesOutside, do: use(Mid, fn _c, w, s -> (State.put_u64(s, 0, 42); {:pass, w}) end)

  defmodule WritesThenRejects do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: Fraud.Spend.info()
    def apply(_ctx, %Wire{sequence_id: 5} = w, slot), do: (State.put_u64(slot, 0, 1); {:reject, w})
    def apply(ctx, w, slot), do: Fraud.Spend.apply(ctx, w, slot)
  end

  # @spec NC-LIB-ABI-054, NC-LIB-ABI-059, NC-LIB-ABI-060, NC-LIB-ABI-062, NC-LIB-RT-013, NC-LIB-RT-018
  test "misbehaving operators halt with exit 70, no DLQ record and no savepoint commit" do
    cases =
      for(part <- [[3], [2, 1], [1, 1, 1]], {mod, code, v} <- [
            {BadVerdict, "NC-E-OPERATOR-PROTOCOL", "bad_verdict"},
            {MisplacedReject, "NC-E-OPERATOR-PROTOCOL", "misplaced_reject"},
            {MisplacedEmit, "NC-E-OPERATOR-PROTOCOL", "misplaced_emit"},
            {Raises, "NC-E-OPERATOR-TRAP", "panic"}
          ], do: {[Fraud.Spend, mod, Fraud.Geo], part, [], code, v, 1}) ++
        [
          {[Fraud.Spend, WritesOutside, Fraud.Geo], [3], [verify_ownership: true], "NC-E-OPERATOR-PROTOCOL", "ownership", 1},
          {[WritesThenRejects, Fraud.Velocity, Fraud.Geo], [3], [verify_ownership: true], "NC-E-OPERATOR-PROTOCOL",
           "write_before_reject", 0}
        ]

    for {ops, part, extra, code, violation, k} <- cases, batch <- [1, 4096] do
      d = run_dir("bad", small_stream())
      assert {:error, e} = Pipeline.run(config(d, ops, part, [batch_size: batch, ring_capacity: 2] ++ extra))
      what = "#{inspect(ops)} #{inspect(part)} batch #{batch}"
      assert {e.code, e.exit_code, e.violation, e.op_index, e.sequence_id} == {code, 70, violation, k, 5}, what
      assert e.report.stop == :error and e.report.records_in == 5, what
      assert File.read!(p(d, "dlq.bin")) == "", what
      refute File.exists?(p(d, "sp.a")), what
    end
  end

  defmodule PidProbe do
    @moduledoc false
    defmacro __using__(name: name, owned: owned, scratch: scratch) do
      quote do
        @behaviour Nanocrick.Operator
        def info, do: %Nanocrick.OpInfo{name: unquote(name), layout_id: 1, profile_id: 1, owned_slot_bytes: unquote(owned),
                                        owned_scratch_bytes: unquote(scratch), algebra_flags: 0x04}
        def apply(_ctx, w, _slot) do
          :ets.insert(:nc_probe, {{unquote(name), self()}, true})
          {_, msgs} = Process.info(self(), :messages)
          # In flight: elements still in the mailbox plus elements the stage has dequeued into its
          # queue but not yet taken into a sub-batch, so not yet credited back to the producer.
          queued = for {:nc_elems, l} <- msgs, reduce: Process.get(:nc_uncredited, 0), do: (n -> n + length(l))
          # Each process writes only its own key: the most elements it ever saw queued in its mailbox.
          seen = Process.get(:nc_max_queued, 0)
          if queued >= seen, do: (Process.put(:nc_max_queued, queued); :ets.insert(:nc_probe, {{:max, self()}, queued}))
          if unquote(name) == "probe.c", do: {:emit, w}, else: {:pass, w}
        end
      end
    end
  end

  defmodule ProbeA, do: use(PidProbe, name: "probe.a", owned: 0xFF, scratch: 0x1)
  defmodule ProbeB, do: use(PidProbe, name: "probe.b", owned: 0xFF00, scratch: 0x2)
  defmodule ProbeC, do: use(PidProbe, name: "probe.c", owned: 0xFF0000, scratch: 0x4)

  # @spec NC-LIB-RT-010
  test "each stage runs in its own process, joined by at most ring_capacity in-flight elements" do
    for {part, ring} <- [{[3], 2}, {[2, 1], 4}, {[1, 1, 1], 2}, {[1, 1, 1], 1024}] do
      if :ets.whereis(:nc_probe) != :undefined, do: :ets.delete(:nc_probe)
      :ets.new(:nc_probe, [:named_table, :public, :set])
      d = run_dir("stages", Datagen.g1())
      assert {:ok, %{stop: :end_of_stream}} =
               Pipeline.run(config(d, [ProbeA, ProbeB, ProbeC], part, batch_size: 4096, ring_capacity: ring))

      pids = for name <- ~w(probe.a probe.b probe.c), do: :ets.match(:nc_probe, {{name, :"$1"}, true}) |> List.flatten()
      assert Enum.all?(pids, &(length(&1) == 1)), "one process per operator"
      [[a], [b], [c]] = pids
      refute self() in [a, b, c]

      case part do
        [3] -> assert a == b and b == c
        [2, 1] -> assert a == b and b != c
        [1, 1, 1] -> assert a != b and b != c and a != c
      end

      q = :ets.match(:nc_probe, {{:max, :_}, :"$1"}) |> List.flatten() |> Enum.max()
      assert q <= ring, "#{inspect(part)} ring #{ring}: #{q} elements in flight"
    end
  end

  defmodule NotSticky do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: %{Fraud.Velocity.info() | algebra_flags: 0x03}
    def apply(ctx, w, slot), do: Fraud.Velocity.apply(ctx, w, slot)
  end

  defmodule Overlapping do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: %{Fraud.Velocity.info() | owned_slot_bytes: 0x1FF00}
    def apply(ctx, w, slot), do: Fraud.Velocity.apply(ctx, w, slot)
  end

  defmodule WrongScratch do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: %{Fraud.Velocity.info() | owned_scratch_bytes: 0x4}
    def apply(ctx, w, slot), do: Fraud.Velocity.apply(ctx, w, slot)
  end

  defmodule AbiTwo do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: %{Fraud.Velocity.info() | abi_version: 2}
    def apply(ctx, w, slot), do: Fraud.Velocity.apply(ctx, w, slot)
  end

  defmodule Profile2 do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: %{Fraud.Velocity.info() | profile_id: 2}
    def apply(ctx, w, slot), do: Fraud.Velocity.apply(ctx, w, slot)
  end

  # @spec NC-LIB-RT-001, NC-LIB-RT-002, NC-LIB-RT-003, NC-LIB-ABI-051, NC-LIB-ABI-052
  test "build-time checks fail with exit 78 before any sink file is created" do
    for {ops, part, code} <- [
          {[Fraud.Spend, NotSticky, Fraud.Geo], [3], "NC-E-OWNERSHIP-OVERLAP"},
          {[Fraud.Spend, Overlapping, Fraud.Geo], [3], "NC-E-OWNERSHIP-OVERLAP"},
          {[Fraud.Spend, WrongScratch, Fraud.Geo], [3], "NC-E-OWNERSHIP-OVERLAP"},
          {List.duplicate(Fraud.Geo, 17), [17], "NC-E-OWNERSHIP-OVERLAP"},
          {[Fraud.Spend, AbiTwo, Fraud.Geo], [3], "NC-E-ABI-MISMATCH"},
          {[Fraud.Spend, Profile2, Fraud.Geo], [3], "NC-E-PROFILE-MISMATCH"},
          {[Fraud.Spend, Fraud.Velocity, Fraud.Geo], [2, 2], "NC-E-PARTITION"},
          {[Fraud.Spend, Fraud.Velocity, Fraud.Geo], [3, 0], "NC-E-PARTITION"}
        ] do
      d = run_dir("build", small_stream())
      assert {:error, %{code: ^code, exit_code: 78}} = Pipeline.run(config(d, ops, part)), "#{inspect(ops)} #{inspect(part)}"
      refute File.exists?(p(d, "out.bin")) or File.exists?(p(d, "dlq.bin"))
    end
  end

  # @spec NC-LIB-CONF-021, NC-LIB-RT-011, NC-LIB-RT-012, NC-LIB-RT-014, NC-LIB-RT-017
  test "golden fixtures produce the committed digests in every partition, batch, ring and ownership setting" do
    fixtures = [{"g1", Datagen.g1()}, {"g2", Datagen.g2()}, {"g3", Datagen.g3()}]

    for {name, recs} <- fixtures,
        part <- ["3", "2,1", "1,1,1"],
        {batch, ring, verify} <- [{"4096", "1024", false}, {"7", "2", false}, {"1", "2", true}] do
      d = run_dir(name, recs)
      extra = ["--batch", batch, "--ring", ring] ++ if(verify, do: ["--verify-ownership"], else: [])
      {code, json, err, _} = run(d, part, extra)
      assert code == 0, "#{name} #{part} #{batch}/#{ring}: #{err}"
      assert field(json, "stop") == "end_of_stream"
      assert digests(d) == golden(name), "#{name} partition #{part} batch #{batch} ring #{ring} verify #{verify}"
    end
  end

  # @spec NC-LIB-RT-023, NC-LIB-STATE-030, NC-LIB-STATE-035, NC-LIB-STATE-036, NC-LIB-STATE-037, NC-LIB-STATE-039, NC-LIB-STATE-043
  test "a run stopped at an epoch and resumed after garbage in the sinks ends with the golden bytes" do
    for part <- ["3", "1,1,1"], stop <- ["1", "3"] do
      d = run_dir("resume", Datagen.g3())
      {0, json, _, _} = run(d, part, ["--stop-at-epoch", stop, "--batch", "7"])
      assert {field(json, "stop"), field(json, "epochs_committed"), field(json, "last_epoch")} == {"stop_at_epoch", stop, stop}
      File.write!(p(d, "out.bin"), :binary.copy(<<0xAB>>, 300), [:append])
      File.write!(p(d, "dlq.bin"), :binary.copy(<<0xAB>>, 300), [:append])
      {0, json, _, _} = run(d, part)
      assert field(json, "stop") == "end_of_stream"
      assert field(json, "epochs_committed") == Integer.to_string(4 - String.to_integer(stop))
      assert digests(d) == golden("g3"), "partition #{part} stop #{stop}"
      # --stop-at-epoch at or below the restored epoch is a usage error after restore.
      assert {64, json, _, _} = run(d, part, ["--stop-at-epoch", "4"])
      assert field(json, "code") == "NC-E-USAGE"
    end
  end

  # @spec NC-LIB-STATE-024, NC-LIB-RT-025
  test "END_OF_STREAM or end of input without a barrier commits nothing" do
    [eos | rest_rev] = Enum.reverse(small_stream())
    no_barrier = Enum.reverse(tl(rest_rev))

    for {recs, stop} <- [{no_barrier ++ [eos], "end_of_stream"}, {no_barrier, "end_of_input"}] do
      d = run_dir("nobarrier", recs)
      {0, json, _, _} = run(d, "3")
      assert field(json, "stop") == stop
      assert field(json, "epochs_committed") == "0"
      refute File.exists?(p(d, "sp.a")) or File.exists?(p(d, "sp.b"))
      assert File.exists?(p(d, "out.bin")) and File.exists?(p(d, "dlq.bin"))
    end

    # Bytes after END_OF_STREAM are never read.
    d = run_dir("after-eos", small_stream() ++ [:binary.copy(<<0xEE>>, 200)])
    assert {0, json, _, _} = run(d, "3")
    assert field(json, "records_in") == "12"
  end

  # @spec NC-LIB-RT-026
  test "a trailing partial record fails NC-E-INPUT-TRUNCATED after committing every complete barrier" do
    recs = Datagen.g1() |> Enum.drop(-1)

    for batch <- ["1", "7", "4096"], part <- ["3", "2,1"] do
      d = run_dir("trunc", recs ++ [<<1, 2, 3, 4, 5>>])
      {65, json, _, _} = run(d, part, ["--batch", batch])
      assert {field(json, "code"), field(json, "stop"), field(json, "epochs_committed")} ==
               {"NC-E-INPUT-TRUNCATED", "error", "4"}, "batch #{batch}"
      assert field(json, "records_in") == "10000"
    end
  end

  # @spec NC-LIB-RT-041
  test "every consumed record is counted once" do
    d = run_dir("c8", Datagen.g3())
    {0, json, _, _} = run(d, "2,1")
    n = fn k -> String.to_integer(field(json, k)) end
    assert n.("records_in") == 10_001
    assert n.("records_in") == n.("records_out") + n.("records_dlq") + n.("records_dropped") + n.("records_control")
    assert n.("records_dlq") == div(File.stat!(p(d, "dlq.bin")).size, 128)
    assert n.("records_out") == div(File.stat!(p(d, "out.bin")).size, 128)
  end

  # --- fault selection across stages (runtime-design §3, §6.3) ---

  defmodule FaultAt do
    @moduledoc false
    defmacro __using__(base: base, seq: seq) do
      quote do
        @behaviour Nanocrick.Operator
        def info, do: unquote(base).info()
        def apply(_ctx, %Nanocrick.Wire{sequence_id: unquote(seq)} = w, _slot), do: {:maybe, w}
        def apply(ctx, w, slot), do: unquote(base).apply(ctx, w, slot)
      end
    end
  end

  defmodule Velocity10, do: use(FaultAt, base: Nanocrick.Fraud.Velocity, seq: 10)
  defmodule Velocity5, do: use(FaultAt, base: Nanocrick.Fraud.Velocity, seq: 5)
  defmodule Geo10, do: use(FaultAt, base: Nanocrick.Fraud.Geo, seq: 10)
  defmodule Geo5, do: use(FaultAt, base: Nanocrick.Fraud.Geo, seq: 5)

  defp run_bounded(cfg) do
    task = Task.async(fn -> Pipeline.run(cfg) end)

    case Task.yield(task, 30_000) || Task.shutdown(task, :brutal_kill) do
      {:ok, r} -> r
      nil -> flunk("the run did not finish within 30 s: #{inspect(cfg[:partition])}")
    end
  end

  # @spec NC-LIB-RT-013, NC-LIB-RT-043
  test "the fault with the smallest ingress index is reported for every partition, batch and ring" do
    for {ops, k} <- [{[Fraud.Spend, Velocity10, Geo5], 2}, {[Fraud.Spend, Velocity5, Geo10], 1}],
        part <- [[3], [2, 1], [1, 1, 1]],
        batch <- [1, 7, 4096],
        ring <- [2, 1024],
        verify <- [false, true] do
      d = run_dir("fault-select", small_stream())
      what = "#{inspect(ops)} #{inspect(part)} batch #{batch} ring #{ring} verify #{verify}"
      cfg = config(d, ops, part, batch_size: batch, ring_capacity: ring, verify_ownership: verify)
      assert {:error, e} = run_bounded(cfg), what
      assert {e.code, e.exit_code, e.violation, e.op_index, e.sequence_id} == {"NC-E-OPERATOR-PROTOCOL", 70, "bad_verdict", k, 5}, what
      assert e.report.records_in == 5 and e.report.stop == :error, what
      refute File.exists?(p(d, "sp.a")), what
    end

    # The race the rule removes: the upstream fault at seq 10 is met first, the downstream one at seq 5
    # is earlier in ingress order.
    for _ <- 1..50 do
      d = run_dir("fault-race", small_stream())
      cfg = config(d, [Fraud.Spend, Velocity10, Geo5], [1, 1, 1], batch_size: 1, ring_capacity: 2)
      assert {:error, e} = run_bounded(cfg)
      assert {e.op_index, e.sequence_id, e.report.records_in} == {2, 5, 5}
    end
  end

  defmodule DiesAt5 do
    @moduledoc false
    defmacro __using__(base) do
      quote do
        @behaviour Nanocrick.Operator
        def info, do: unquote(base).info()
        def apply(_ctx, %Nanocrick.Wire{sequence_id: 5}, _slot), do: Process.exit(self(), :kill)
        def apply(ctx, w, slot), do: unquote(base).apply(ctx, w, slot)
      end
    end
  end

  defmodule SpendDies, do: use(DiesAt5, Nanocrick.Fraud.Spend)
  defmodule VelocityDies, do: use(DiesAt5, Nanocrick.Fraud.Velocity)
  defmodule GeoDies, do: use(DiesAt5, Nanocrick.Fraud.Geo)

  # @spec NC-LIB-RT-041
  test "a stage process that dies abnormally ends the run with exit 70 and a JSON line, without hanging" do
    for ops <- [[Fraud.Spend, VelocityDies, Fraud.Geo], [Fraud.Spend, Velocity10, GeoDies], [SpendDies, Fraud.Velocity, Fraud.Geo]],
        part <- [[3], [2, 1], [1, 1, 1]],
        batch <- [1, 4096] do
      d = run_dir("dies", small_stream())
      what = "#{inspect(ops)} #{inspect(part)} batch #{batch}"
      assert {:error, e} = run_bounded(config(d, ops, part, batch_size: batch, ring_capacity: 2)), what
      assert e.exit_code == 70, what
      line = Nanocrick.CLI.json_line(e.code, e.report, "error", 0, e)
      assert {field(line, "stop"), field(line, "code")} == {"error", e.code}, what
      refute File.exists?(p(d, "sp.a")), what
    end
  end

  # --- returned wire (runtime-design §6.3) ---

  defmodule MalformedWire do
    @moduledoc false
    @behaviour Nanocrick.Operator
    def info, do: Fraud.Velocity.info()

    # A valid 16-byte op_scratch carrying the operator's result, with other fields malformed.
    def apply(ctx, w, slot) do
      {v, w2} = Fraud.Velocity.apply(ctx, w, slot)
      {v, %{w2 | payload: :not_a_binary, sequence_id: -1, record_flags: 999}}
    end
  end

  # @spec NC-LIB-RT-018
  test "a returned wire with a valid op_scratch and a malformed other field is adopted, and an ownership violation under --verify-ownership" do
    for part <- [[3], [2, 1], [1, 1, 1]] do
      ref = run_dir("wire-ref", small_stream())
      {:ok, want} = Pipeline.run(config(ref, [Fraud.Spend, Fraud.Velocity, Fraud.Geo], part))
      d = run_dir("wire-malformed", small_stream())
      assert {:ok, got} = Pipeline.run(config(d, [Fraud.Spend, MalformedWire, Fraud.Geo], part))
      assert got == want, inspect(part)
      for f <- ["out.bin", "dlq.bin", "sp.a"], do: assert(File.read!(p(d, f)) == File.read!(p(ref, f)), "#{inspect(part)} #{f}")

      d = run_dir("wire-verify", small_stream())
      assert {:error, e} = Pipeline.run(config(d, [Fraud.Spend, MalformedWire, Fraud.Geo], part, verify_ownership: true))
      assert {e.code, e.violation, e.op_index, e.sequence_id} == {"NC-E-OPERATOR-PROTOCOL", "ownership", 1, 1}, inspect(part)
    end
  end

  # --- --stop-at-epoch (runtime-design §4) ---

  # @spec NC-LIB-RT-023
  test "--stop-at-epoch E stops at the first committed epoch >= E when the barriers skip E" do
    data = fn seqs -> for i <- seqs, do: Enum.at(small_stream(), i - 1) end
    ctl = fn st, seq -> Datagen.encode(%{Datagen.decode(List.last(small_stream())) | st: st, seq: seq}) end
    recs = data.(1..4) ++ [ctl.(0xFF, 1)] ++ data.(5..8) ++ [ctl.(0xFF, 3)] ++ data.(9..10) ++ [ctl.(0xFF, 4), ctl.(0xFE, 0)]

    for part <- [[3], [2, 1], [1, 1, 1]], batch <- [1, 4096] do
      d = run_dir("stop-skip", recs)
      assert {:ok, r} = Pipeline.run(config(d, [Fraud.Spend, Fraud.Velocity, Fraud.Geo], part, batch_size: batch, stop_at_epoch: 2))
      assert {r.stop, r.last_epoch, r.epochs_committed, r.records_in} == {:stop_at_epoch, 3, 2, 10}, "#{inspect(part)} #{batch}"
    end
  end

  # @spec NC-LIB-RT-023
  test "records after the stop barrier are neither processed nor counted" do
    for part <- ["3", "2,1", "1,1,1"], batch <- ["1", "7", "4096"] do
      d = run_dir("stop-count", Datagen.g1())
      {0, json, _, _} = run(d, part, ["--stop-at-epoch", "1", "--batch", batch])
      n = fn k -> String.to_integer(field(json, k)) end
      # The barrier of epoch 1 is record 2499.
      assert {field(json, "stop"), n.("records_in"), n.("records_control")} == {"stop_at_epoch", 2500, 1}, "#{part} #{batch}"
      assert n.("records_in") == n.("records_out") + n.("records_dlq") + n.("records_dropped") + n.("records_control")
    end
  end

  # --- TICK without a tick handler (runtime-design §4) ---

  defp nc_rust do
    exe = System.get_env("NC_RUST_BIN") || repo("libraries/runtimes/nc-rust/target/release/nc-rust")

    unless File.exists?(exe),
      do: flunk("nc-rust reference binary not found at #{exe}: build it or set NC_RUST_BIN (see README)")

    exe
  end

  defp with_ticks(recs, crc?) do
    tick = fn id, ts ->
      r = %{Datagen.decode(List.last(recs)) | st: 0xFC, seq: id, ts: ts, rf: 0, crc: 0}
      r = if crc?, do: (r = %{r | rf: 1}; %{r | crc: Datagen.crc(r)}), else: r
      Datagen.encode(r)
    end

    {a, rest} = Enum.split(recs, 100)
    {b, rest} = Enum.split(rest, 399)
    # One TICK early, one immediately before the barrier at record 499, one after it, one at the end.
    a ++ [tick.(1, 7)] ++ b ++ [tick.(2, 0), hd(rest), tick.(3, 123_456_789)] ++ Enum.drop(Enum.drop(rest, 1), -1) ++
      [tick.(4, 1), List.last(recs)]
  end

  # @spec NC-LIB-RT-024
  test "a valid TICK advances records_in and records_control only, with nc-rust's bytes and counters" do
    rust = nc_rust()

    for crc? <- [true, false] do
      plain = Datagen.generate(%{Datagen.config(:uniform, 500, 2000) | crc: crc?})
      ticked = with_ticks(plain, crc?)
      ref = run_dir("tick-plain", plain)
      {0, plain_json, _, _} = run(ref, "3")

      for part <- ["3", "2,1", "1,1,1"], batch <- ["1", "4096"] do
        d = run_dir("tick", ticked)
        what = "crc #{crc?} partition #{part} batch #{batch}"
        {0, json, err, _} = run(d, part, ["--batch", batch])
        assert field(json, "code") == "NC-OK", "#{what}: #{err}"
        n = fn j, k -> String.to_integer(field(j, k)) end
        # Four more records in and in control; nothing else changes.
        assert n.(json, "records_in") == n.(plain_json, "records_in") + 4, what
        assert n.(json, "records_control") == n.(plain_json, "records_control") + 4, what

        for k <- ~w(records_out records_dlq records_dropped epochs_committed last_epoch),
            do: assert(field(json, k) == field(plain_json, k), "#{what} #{k}")

        assert File.read!(p(d, "out.bin")) == File.read!(p(ref, "out.bin")), what
        assert File.read!(p(d, "dlq.bin")) == File.read!(p(ref, "dlq.bin")), what

        r = run_dir("tick-rust", ticked)
        {rust_out, 0} = System.cmd(rust, run_args(r, part, ["--batch", batch]), stderr_to_stdout: true)
        rust_json = rust_out |> String.split("\n", trim: true) |> List.last()

        for k <- ~w(code records_in records_out records_dlq records_dropped records_control epochs_committed last_epoch stop),
            do: assert(field(json, k) == field(rust_json, k), "#{what} #{k}: #{rust_json}")

        {_, 0} = System.cmd(rust, ["savepoint", "export", p(r, "sp"), "--out", p(r, "export.bin")], stderr_to_stdout: true)
        assert digests(d) == {sha256(p(r, "out.bin")), sha256(p(r, "dlq.bin")), sha256(p(r, "export.bin"))}, what
      end
    end
  end
end
