defmodule Nanocrick.PipelineTest do
  use ExUnit.Case, async: false
  import Nanocrick.Test.Helpers
  alias Nanocrick.{OpInfo, Pipeline, State, Wire}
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
          queued = for {:nc_elems, l} <- msgs, reduce: 0, do: (n -> n + length(l))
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
      assert q <= ring, "#{inspect(part)} ring #{ring}: #{q} elements queued"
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
end
