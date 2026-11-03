defmodule Nanocrick.Pipeline do
  @moduledoc """
  Runs an operator chain over an ingress file (runtime-design §2–5, §6.3).

  `run/1` takes a keyword list: `in:`, `out:`, `dlq:`, `savepoint:` (paths), `slot_count:`,
  `layout_id:`, `profile_id:`, `operators:` (operator modules in chain order), `partition:` (stage
  sizes), and optionally `batch_size:` (4096), `ring_capacity:` (1024), `stop_at_epoch:` and
  `verify_ownership:` (false). It checks, in the error precedence of runtime-design §7, usage, the
  input file, the sink parent directories and the build-time configuration, then restores (state LLD
  §6), then runs one process per stage (`Nanocrick.Pipeline.Stage`) from the calling process, which
  coordinates them.
  """
  import Bitwise
  alias Nanocrick.{Error, RunReport, State, Validate}
  alias Nanocrick.Pipeline.{Sink, Source, Stage}
  alias Nanocrick.Savepoint.Store

  @mask64 0xFFFF_FFFF_FFFF_FFFF
  @counters [:records_in, :records_out, :records_dlq, :records_dropped, :records_control, :epochs_committed, :last_epoch]

  @doc "Index (1-based) of each counter in the shared counters `:atomics` array."
  def counter_index(name), do: Enum.find_index(@counters, &(&1 == name)) + 1

  @doc "Runs the pipeline: `{:ok, %RunReport{}}` or `{:error, %Error{}}`."
  # @spec NC-LIB-RT-010, NC-LIB-RT-020, NC-LIB-RT-022, NC-LIB-RT-023, NC-LIB-RT-025, NC-LIB-RT-026, NC-LIB-RT-043
  def run(config) do
    with {:ok, cfg} <- usage(Map.new(config)),
         {:ok, src} <- Source.open(cfg.in) do
      try do
        with :ok <- Sink.check_parent(cfg.out),
             :ok <- Sink.check_parent(cfg.dlq),
             {:ok, chain} <- build(cfg),
             table = State.new(cfg.slot_count),
             {:ok, store, restored} <- Store.open(cfg.savepoint, cfg.slot_count, cfg.profile_id, table) do
          with {:ok, start} <- check_ingress(src, restored),
               :ok <- prepare_sinks(cfg, restored),
               :ok <- stop_check(cfg, restored) do
            execute(cfg, chain, table, store, restored, start)
          end
          |> with_restored_epoch(restored)
        end
      after
        Source.close(src)
      end
    end
  end

  defp usage_error(detail), do: {:error, Error.new("NC-E-USAGE", detail)}

  # After a restore every exit reports the restored epoch as last_epoch while nothing has committed
  # (runtime-design §7), including the errors raised before the stages start.
  defp with_restored_epoch({:error, %Error{report: nil} = e}, %{epoch_id: epoch}),
    do: {:error, %{e | report: %RunReport{last_epoch: epoch, stop: :error}}}

  defp with_restored_epoch(result, _restored), do: result

  # @spec NC-LIB-RT-004
  defp usage(c) do
    required = [:in, :out, :dlq, :savepoint, :slot_count, :layout_id, :profile_id, :operators]

    c =
      Map.merge(
        %{partition: nil, batch_size: 4096, ring_capacity: 1024, stop_at_epoch: nil, verify_ownership: false},
        c
      )

    cond do
      (missing = Enum.find(required, &(Map.get(c, &1) == nil))) != nil ->
        usage_error("#{missing} is required")

      c.slot_count < 1 or c.slot_count > 1 <<< 32 ->
        usage_error("slot_count #{c.slot_count} is outside 1..2^32")

      c.batch_size < 1 or c.batch_size > 1 <<< 20 ->
        usage_error("batch_size #{c.batch_size} is outside 1..2^20")

      c.ring_capacity < 1 or c.ring_capacity > 1 <<< 20 or band(c.ring_capacity, c.ring_capacity - 1) != 0 ->
        usage_error("ring_capacity #{c.ring_capacity} is not a power of two in 1..2^20")

      c.stop_at_epoch == 0 ->
        usage_error("stop_at_epoch must be > 0")

      c.operators == [] ->
        usage_error("the operator chain is empty")

      true ->
        {:ok, %{c | partition: c.partition || [length(c.operators)]}}
    end
  end

  @doc """
  Build-time configuration checks (exit 78) in the order partition, ABI, profile/layout, ownership,
  then the Elixir shared-word rule.
  """
  # @spec NC-LIB-RT-001, NC-LIB-RT-002, NC-LIB-RT-003, NC-LIB-ABI-051, NC-LIB-ABI-052
  def build(cfg) do
    ops = cfg.operators
    n = length(ops)
    infos = Enum.map(ops, & &1.info())
    indexed = Enum.with_index(infos)
    pairs = for {a, k} <- indexed, {b, j} <- indexed, j > k, do: {a, k, b, j}
    err = fn code, detail -> {:error, Error.new(code, detail)} end

    cond do
      Enum.any?(cfg.partition, &(&1 < 1 or &1 > n)) or Enum.sum(cfg.partition) != n ->
        err.("NC-E-PARTITION", "partition #{Enum.join(cfg.partition, ",")} does not split a chain of #{n} operators")

      (bad = Enum.find(indexed, fn {i, _} -> i.abi_version != 1 end)) != nil ->
        {i, k} = bad
        err.("NC-E-ABI-MISMATCH", "operator #{k} (#{i.name}) reports ABI version #{i.abi_version}")

      (bad = Enum.find(indexed, fn {i, _} -> i.layout_id != cfg.layout_id or i.profile_id != cfg.profile_id end)) != nil ->
        {i, k} = bad

        err.(
          "NC-E-PROFILE-MISMATCH",
          "operator #{k} (#{i.name}) declares layout #{i.layout_id} profile #{i.profile_id}; " <>
            "pipeline is layout #{cfg.layout_id} profile #{cfg.profile_id}"
        )

      n > 16 ->
        err.("NC-E-OWNERSHIP-OVERLAP", "chain of #{n} operators exceeds the 16 op_scratch bytes")

      (bad = Enum.find(indexed, fn {i, k} -> band(i.owned_scratch_bytes, bnot(1 <<< k)) != 0 end)) != nil ->
        {i, k} = bad
        err.("NC-E-OWNERSHIP-OVERLAP", "operator #{k} (#{i.name}) claims scratch bytes other than byte #{k}")

      (bad = Enum.find(pairs, fn {a, _, b, _} -> band(a.owned_slot_bytes, b.owned_slot_bytes) != 0 end)) != nil ->
        {_, k, _, j} = bad
        err.("NC-E-OWNERSHIP-OVERLAP", "operators #{k} and #{j} both own slot bytes")

      (bad = Enum.find(pairs, &shared_word_not_sticky?/1)) != nil ->
        {_, k, _, j} = bad

        err.(
          "NC-E-OWNERSHIP-OVERLAP",
          "operators #{k} and #{j} own bytes of one 8-byte slot word and do not both declare STICKY_ONLY"
        )

      true ->
        {:ok, Enum.map(indexed, fn {info, k} -> %{mod: Enum.at(ops, k), info: info, index: k} end)}
    end
  end

  # RT-002: :atomics writes whole words, so two operators may own bytes of one word only as sticky flags.
  defp shared_word_not_sticky?({a, _, b, _}) do
    shared = Enum.any?(0..7, fn w -> band(a.owned_slot_bytes >>> (8 * w), 0xFF) != 0 and band(b.owned_slot_bytes >>> (8 * w), 0xFF) != 0 end)
    shared and (band(a.algebra_flags, 0x04) == 0 or band(b.algebra_flags, 0x04) == 0)
  end

  @doc """
  Restores the ingress cursor (state-design §6 step 8): `{:ok, 0}` on a fresh start, otherwise checks
  the record before `ingress_record_offset` is the committed barrier and returns the offset.
  """
  # @spec NC-LIB-STATE-036, NC-LIB-STATE-039, NC-LIB-STATE-043
  def check_ingress(_src, nil), do: {:ok, 0}

  def check_ingress(src, h) do
    off = h.ingress_record_offset
    mismatch = fn d -> {:error, Error.new("NC-E-INPUT-MISMATCH", d)} end

    cond do
      Source.len_records(src) < off ->
        mismatch.("ingress holds fewer than #{off} records")

      h.epoch_id > 0 and off == 0 ->
        mismatch.("savepoint with epoch > 0 has ingress_record_offset 0")

      h.epoch_id > 0 ->
        case Source.pull(Source.seek(src, off - 1), 1) do
          {:ok, rec, _} ->
            if committed_barrier?(rec, h.epoch_id),
              do: {:ok, off},
              else: mismatch.("record #{off - 1} is not the CHECKPOINT of epoch #{h.epoch_id}")

          _ ->
            mismatch.("record #{off - 1} is not the CHECKPOINT of epoch #{h.epoch_id}")
        end

      true ->
        {:ok, off}
    end
  end

  defp committed_barrier?(rec, epoch) do
    Validate.crc_ok?(rec) and Validate.status(rec) == 0xFF and Validate.control_fields_zero?(rec) and
      Validate.sequence_id(rec) == epoch
  end

  @doc """
  Restores the sinks (state-design §6 steps 2 and 9): both must hold at least their committed record
  count (`NC-E-SINK-SHORT`), then each is created if missing and truncated to it (0 on a fresh start).
  """
  # @spec NC-LIB-STATE-030, NC-LIB-STATE-037
  def prepare_sinks(cfg, h) do
    offs = if h, do: [{cfg.out, h.egress_record_offset, "egress"}, {cfg.dlq, h.dlq_record_offset, "DLQ"}],
                 else: [{cfg.out, 0, "egress"}, {cfg.dlq, 0, "DLQ"}]

    short =
      Enum.find_value(offs, fn {path, off, name} ->
        case Sink.len_records(path) do
          {:ok, len} when len < off ->
            {:error, Error.new("NC-E-SINK-SHORT", "#{name} holds #{len} records, committed offset is #{off}")}

          {:ok, _} ->
            nil

          err ->
            err
        end
      end)

    short || Enum.find_value(offs, :ok, fn {path, off, _} -> if (r = Sink.truncate(path, off)) != :ok, do: r end)
  end

  defp stop_check(%{stop_at_epoch: e}, h) when is_integer(e) do
    restored = if h, do: h.epoch_id, else: 0

    if e <= restored,
      do: usage_error("--stop-at-epoch #{e} is not after the restored epoch #{restored}"),
      else: :ok
  end

  defp stop_check(_cfg, _h), do: :ok

  # ------------------------------------------------------------------ stages

  defp execute(cfg, chain, table, store, restored, start) do
    restored_epoch = if restored, do: restored.epoch_id, else: 0
    s_count = length(cfg.partition)
    all_owned = Enum.reduce(chain, 0, &bor(&1.info.owned_slot_bytes, &2))
    halted = :atomics.new(1, signed: false)
    counters = :atomics.new(length(@counters), signed: false)
    :atomics.put(counters, counter_index(:last_epoch), restored_epoch)

    {stages, _} =
      Enum.map_reduce(Enum.with_index(cfg.partition), chain, fn {size, si}, rest ->
        {ops, rest} = Enum.split(rest, size)
        stage_owned = Enum.reduce(ops, 0, &bor(&1.info.owned_slot_bytes, &2))

        ops =
          Enum.map(ops, fn op ->
            own = op.info.owned_slot_bytes

            check =
              if s_count > 1,
                do: band(bor(bnot(all_owned), band(stage_owned, bnot(own))), @mask64),
                else: band(bnot(own), @mask64)

            Map.put(op, :check, check)
          end)

        args = %{
          si: si,
          s_count: s_count,
          ops: ops,
          op_count: length(chain),
          table: table,
          epoch: restored_epoch,
          verify: cfg.verify_ownership,
          batch_size: cfg.batch_size,
          ring_capacity: cfg.ring_capacity,
          coord: self(),
          halted: halted,
          counters: counters,
          ingress: %{path: cfg.in, start: start, layout_id: cfg.layout_id, slot_count: cfg.slot_count},
          terminal: %{
            out: cfg.out,
            dlq: cfg.dlq,
            egress_off: if(restored, do: restored.egress_record_offset, else: 0),
            dlq_off: if(restored, do: restored.dlq_record_offset, else: 0),
            store: store,
            stop_at: cfg.stop_at_epoch,
            restored_epoch: restored_epoch
          }
        }

        {pid, ref} = spawn_monitor(fn -> Stage.start(args) end)
        {{pid, ref}, rest}
      end)

    pids = Enum.map(stages, &elem(&1, 0))
    stage0 = hd(pids)

    for {pid, i} <- Enum.with_index(pids) do
      send(pid, {:nc_go, %{stage0: stage0, prev: if(i > 0, do: Enum.at(pids, i - 1)), next: Enum.at(pids, i + 1)}})
    end

    terminal = List.last(pids)
    result = await(terminal, pids, halted, nil, length(pids))

    for {pid, ref} <- stages do
      Process.demonitor(ref, [:flush])
      Process.exit(pid, :kill)
    end

    flush_stage_messages()

    case result do
      {:ok, stop} ->
        {:ok, report(counters, stop)}

      {:fault, err, idx} ->
        rep = report(counters, :error)
        rep = if idx, do: %{rep | records_in: idx - start + 1}, else: rep
        {:error, %{err | report: rep}}
    end
  end

  # Waits for the terminal stage's result. On a fault it raises the halt flag (nothing further reaches
  # the sinks), sends `:nc_halt` to the stages upstream of the faulting one, which hold only later
  # records, and waits until every stage has exited, so each stage first drains the records it holds
  # ahead of the halt marker and reports any earlier fault (runtime-design §3, §6.3). The fault with
  # the smallest ingress index wins; a fault without an index ranks last.
  # @spec NC-LIB-RT-013
  defp await(_terminal, _pids, _halted, {err, idx}, 0), do: {:fault, err, idx}

  defp await(terminal, pids, halted, fault, running) do
    receive do
      {:nc_done, ^terminal, stop} when fault == nil ->
        {:ok, stop}

      {:nc_fault, err, idx, si} ->
        :atomics.put(halted, 1, 1)
        for pid <- Enum.take(pids, si), do: send(pid, :nc_halt)
        await(terminal, pids, halted, earlier(fault, {err, idx}), running)

      {:DOWN, _ref, :process, _pid, :normal} ->
        await(terminal, pids, halted, fault, running - 1)

      {:DOWN, _ref, :process, _pid, reason} ->
        # A stage that died without reporting hands its successor no halt marker: stop every stage.
        :atomics.put(halted, 1, 1)
        for pid <- pids, do: Process.exit(pid, :kill)
        died = {Error.new("NC-E-INVARIANT", "stage process exited: #{inspect(reason)}"), nil}
        {err, idx} = collect(earlier(fault, died))
        {:fault, err, idx}
    end
  end

  defp earlier(nil, f), do: f
  defp earlier({_, i} = f, {_, j}) when is_integer(i) and (j == nil or j >= i), do: f
  defp earlier({_, i}, {_, j} = f) when is_integer(i) and is_integer(j), do: f
  defp earlier({_, nil}, {_, j} = f) when is_integer(j), do: f
  defp earlier(f, _), do: f

  # The faults already reported by stages that were killed.
  defp collect(fault) do
    receive do
      {:nc_fault, err, idx, _si} -> collect(earlier(fault, {err, idx}))
    after
      0 -> fault
    end
  end

  # Results that arrived after the outcome was decided stay out of the caller's mailbox.
  defp flush_stage_messages do
    receive do
      {:nc_fault, _, _, _} -> flush_stage_messages()
      {:nc_done, _, _} -> flush_stage_messages()
    after
      0 -> :ok
    end
  end

  defp report(counters, stop) do
    c = Map.new(@counters, &{&1, :atomics.get(counters, counter_index(&1))})
    struct!(RunReport, Map.put(c, :stop, stop))
  end
end
