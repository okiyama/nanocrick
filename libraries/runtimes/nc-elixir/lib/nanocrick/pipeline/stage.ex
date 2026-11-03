defmodule Nanocrick.Pipeline.Stage do
  @moduledoc """
  One stage process (runtime-design §2–4, §6.3). Stage 0 reads the source and validates; every stage
  runs its operators operator-major over each sub-batch; a non-terminal stage forwards its elements to
  the next stage within a credit of `ring_capacity` elements; the terminal stage writes egress and the
  DLQ in ingress order and commits at barriers.

  Ring elements: `{:rec, ingress_index, fate, original, wire}` with `fate` one of `:live`,
  `{:dead, dlq_binary}`, `:emit`, `:drop`, `:tick`, `:eos`; `{:barrier, ingress_index, original,
  bitmaps}`; `:end_of_input`; `{:truncated, error}`; `{:halt, ingress_index | nil}`. A record that
  leaves the chain keeps flowing as an element whose fate is not `:live` (a tombstone), so egress and
  DLQ order equal ingress order.

  Fault selection (runtime-design §3): a stage whose operator faults at ingress index `i` runs its
  later operators over the sub-batch's records before `i`, reports its earliest fault to the
  coordinator, forwards those records and `{:halt, i}`, and exits. A later stage processes every
  element ahead of `{:halt, _}` (reporting its own fault if it meets an earlier one), then forwards the
  marker and exits; the terminal stage writes nothing once the halt flag is up. Stages upstream of a
  fault hold only later records: the coordinator sends them `:nc_halt`, which ends any wait.
  """
  alias Nanocrick.{ABI, Error, OpCtx, Operator, Pipeline, Validate}
  alias Nanocrick.Pipeline.{Sink, Source}
  alias Nanocrick.Savepoint.Store
  alias Nanocrick.State.Dirty

  @doc false
  def start(a) do
    wiring = receive(do: ({:nc_go, w} -> w))

    try do
      a |> init(wiring) |> loop()
    rescue
      e in Error -> fault(a, wiring, e, nil)
      e -> fault(a, wiring, Error.new("NC-E-INVARIANT", Exception.message(e)), nil)
    catch
      {:nc_fault, err, idx} -> fault(a, wiring, err, idx)
      :nc_abort -> :ok
      kind, reason -> fault(a, wiring, Error.new("NC-E-INVARIANT", "#{kind}: #{inspect(reason)}"), nil)
    end
  end

  # A fault outside an operator call: report it, and let the next stage drain what it already holds.
  defp fault(a, wiring, err, idx) do
    send(a.coord, {:nc_fault, err, idx, a.si})
    if wiring.next, do: send(wiring.next, {:nc_elems, [{:halt, idx}]})
    :ok
  end

  defp init(a, w) do
    st = %{
      si: a.si,
      first?: a.si == 0,
      last?: a.si == a.s_count - 1,
      s_count: a.s_count,
      ops: a.ops,
      op_count: a.op_count,
      table: a.table,
      bitmap: Dirty.new(a.table.slot_count),
      epoch: a.epoch,
      verify: a.verify,
      batch_size: a.batch_size,
      coord: a.coord,
      halted: a.halted,
      counters: a.counters,
      stage0: w.stage0,
      prev: w.prev,
      next: w.next,
      credit: a.ring_capacity,
      queue: [],
      queue_n: 0,
      ing: nil,
      term: nil
    }

    st = if st.first?, do: %{st | ing: open_ingress(a.ingress, a.epoch)}, else: st
    if st.last?, do: %{st | term: open_terminal(a.terminal)}, else: st
  end

  defp open_ingress(i, epoch) do
    case Source.open(i.path) do
      {:ok, src} ->
        %{src: Source.seek(src, i.start), buf: <<>>, next_index: i.start, layout_id: i.layout_id,
          slot_count: i.slot_count, last_epoch: epoch}

      {:error, err} ->
        raise err
    end
  end

  defp open_terminal(t) do
    %{
      sink: Sink.open_append(t.out, t.egress_off),
      dlq: Sink.open_append(t.dlq, t.dlq_off),
      out_buf: [],
      out_n: 0,
      dlq_buf: [],
      dlq_n: 0,
      store: t.store,
      stop_at: t.stop_at,
      c: %{records_in: 0, records_out: 0, records_dlq: 0, records_dropped: 0, records_control: 0,
           epochs_committed: 0, last_epoch: t.restored_epoch}
    }
  end

  defp loop(st) do
    {batch, st} = next_batch(st)

    case process(st, batch) do
      {batch, nil} ->
        if st.last?, do: finish(st, batch), else: forward(st, batch)

      {batch, {err, idx}} ->
        # @spec NC-LIB-RT-013
        send(st.coord, {:nc_fault, err, idx, st.si})
        unless st.last?, do: forward(st, batch ++ [{:halt, idx}])
        :ok
    end
  end

  defp finish(st, batch) do
    case handle(st, batch) do
      {:continue, st} ->
        loop(st)

      {:committed, e, st} ->
        loop(committed(st, e))

      {:stop, reason, st} ->
        publish(st)
        unless halted?(st), do: send(st.coord, {:nc_done, self(), reason})
        :ok

      :halted ->
        :ok
    end
  end

  defp committed(st, e) do
    st = %{st | epoch: e}
    if st.ing, do: %{st | ing: %{st.ing | last_epoch: e}}, else: st
  end

  # ------------------------------------------------------------------ inputs

  # Stage 0: validated records up to a barrier, END_OF_STREAM, end of input or the end of one read.
  # @spec NC-LIB-RT-020, NC-LIB-RT-024, NC-LIB-RT-025, NC-LIB-RT-026
  defp next_batch(%{first?: true, ing: %{buf: <<>>} = ing} = st) do
    case Source.pull(ing.src, st.batch_size) do
      {:ok, bin, src} -> next_batch(%{st | ing: %{ing | buf: bin, src: src}})
      :eof -> {[:end_of_input], st}
      {:truncated, err} -> {[{:truncated, err}], st}
    end
  end

  defp next_batch(%{first?: true, ing: ing} = st) do
    {elems, ing} = scan(ing.buf, ing, [])
    {elems, %{st | ing: ing}}
  end

  # Later stages: up to batch_size queued elements, ending after a boundary; the elements taken
  # return their credit to the producer.
  defp next_batch(%{queue: []} = st) do
    receive do
      {:nc_elems, elems} -> next_batch(%{st | queue: elems, queue_n: length(elems)})
      :nc_halt -> throw(:nc_abort)
    end
  end

  defp next_batch(%{queue: q, queue_n: qn} = st) do
    {q, qn} = top_up(q, qn, st.batch_size)
    {batch, n, rest} = take(q, st.batch_size, [], 0)
    send(st.prev, {:nc_demand, n})
    # Elements dequeued from the mailbox but not yet credited back are still in flight; their count is
    # published in the process dictionary for the in-flight bound test (NC-LIB-RT-010).
    Process.put(:nc_uncredited, qn - n)
    {batch, %{st | queue: rest, queue_n: qn - n}}
  end

  defp top_up(q, qn, size) do
    if qn < size and not Enum.any?(q, &boundary?/1) do
      receive do
        {:nc_elems, more} -> top_up(q ++ more, qn + length(more), size)
      after
        0 -> {q, qn}
      end
    else
      {q, qn}
    end
  end

  defp take([], _size, acc, n), do: {Enum.reverse(acc), n, []}
  defp take(q, size, acc, n) when n == size, do: {Enum.reverse(acc), n, q}

  defp take([e | rest], size, acc, n) do
    if boundary?(e), do: {Enum.reverse([e | acc]), n + 1, rest}, else: take(rest, size, [e | acc], n + 1)
  end

  defp boundary?({:barrier, _, _, _}), do: true
  defp boundary?({:rec, _, :eos, _, _}), do: true
  defp boundary?(:end_of_input), do: true
  defp boundary?({:truncated, _}), do: true
  defp boundary?({:halt, _}), do: true
  defp boundary?(_), do: false

  # The elements of a sub-batch that precede ingress index `limit`.
  defp before?({:rec, idx, _, _, _}, limit), do: idx < limit
  defp before?({:barrier, idx, _, _}, limit), do: idx < limit
  defp before?(_, _limit), do: false

  defp scan(<<>>, ing, acc), do: {Enum.reverse(acc), %{ing | buf: <<>>}}

  defp scan(<<rec::binary-128, rest::binary>>, ing, acc) do
    idx = ing.next_index
    ing = %{ing | next_index: idx + 1}

    case Validate.validate(rec, ing.layout_id, ing.slot_count, ing.last_epoch) do
      {:error, reason} ->
        scan(rest, ing, [{:rec, idx, {:dead, Validate.dlq_form(rec, ABI.dlq_op_host(), reason)}, nil, nil} | acc])

      :ok ->
        case Validate.status(rec) do
          0x01 -> scan(rest, ing, [{:rec, idx, :live, rec, ABI.decode_wire(rec)} | acc])
          0xFC -> scan(rest, ing, [{:rec, idx, :tick, nil, nil} | acc])
          # Bytes after a valid END_OF_STREAM are never read.
          0xFE -> {Enum.reverse([{:rec, idx, :eos, nil, nil} | acc]), %{ing | buf: <<>>}}
          0xFF -> {Enum.reverse([{:barrier, idx, rec, []} | acc]), %{ing | buf: rest}}
        end
    end
  end

  # ------------------------------------------------------------------ operators

  # Operator-major execution of one sub-batch over its live records: `{batch, nil}`, or, when an
  # operator faults, `{elements before the earliest fault, {error, ingress_index}}`. An operator that
  # faults at record `i` stops there; the stage's later operators still run over the records before
  # `i`, and a fault one of them meets there is earlier and replaces it (runtime-design §3).
  # @spec NC-LIB-RT-014, NC-LIB-RT-016, NC-LIB-RT-017, NC-LIB-RT-013, NC-LIB-ABI-053, NC-LIB-STATE-003
  defp process(st, batch) do
    live = for {:rec, idx, :live, _orig, w} <- batch, do: {idx, w}

    if live == [] do
      {batch, nil}
    else
      Enum.each(live, fn {_, w} -> Dirty.mark(st.bitmap, w.domain_id) end)
      idxs = Enum.map(live, &elem(&1, 0))
      wires = Enum.map(live, &elem(&1, 1))
      verdicts = List.duplicate(:pass, length(wires))

      {wires, verdicts, _idxs, fault} =
        Enum.reduce(st.ops, {wires, verdicts, idxs, nil}, fn op, {ws, vs, is, f} -> run_op(st, op, ws, vs, is, f) end)

      case fault do
        nil -> {assign(batch, wires, verdicts, st.last?, []), nil}
        {_err, limit} -> {assign(Enum.filter(batch, &before?(&1, limit)), wires, verdicts, st.last?, []), fault}
      end
    end
  end

  # One operator over the records (`ws`, `vs`, `idxs`) left by the earlier operators of the stage:
  # `{wires, verdicts, idxs, fault}`, truncated before the operator's fault when it meets one.
  defp run_op(_st, _op, [], [], [], fault), do: {[], [], [], fault}

  defp run_op(st, op, ws, vs, idxs, fault) do
    ctx = %OpCtx{epoch_id: st.epoch, op_index: op.index, op_count: st.op_count, abi_version: 1}

    if st.verify do
      # --verify-ownership: one record per call, so every comparison brackets exactly one record.
      verify_each(st, op, ctx, ws, vs, idxs, [], [], [], fault)
    else
      run_chunks(st, op, ctx, ws, vs, idxs, [], [], [], fault)
    end
  end

  defp verify_each(_st, _op, _ctx, [], [], [], wacc, vacc, iacc, fault),
    do: {Enum.reverse(wacc), Enum.reverse(vacc), Enum.reverse(iacc), fault}

  defp verify_each(st, op, ctx, [w | ws], [v | vs], [i | is], wacc, vacc, iacc, fault) do
    case Operator.apply_batch(op.mod, ctx, [w], [v], st.table, info: op.info, check: op.check) do
      {1, [w2], [v2], nil} -> verify_each(st, op, ctx, ws, vs, is, [w2 | wacc], [v2 | vacc], [i | iacc], fault)
      {1, _, _, f} -> {Enum.reverse(wacc), Enum.reverse(vacc), Enum.reverse(iacc), fault_at(op, w, i, f)}
    end
  end

  # apply_batch resumes after a REJECT at `recs + m`; a fault at `recs + m - 1` ends the operator there.
  defp run_chunks(_st, _op, _ctx, [], [], [], wacc, vacc, iacc, fault),
    do: {Enum.concat(Enum.reverse(wacc)), Enum.concat(Enum.reverse(vacc)), Enum.concat(Enum.reverse(iacc)), fault}

  defp run_chunks(st, op, ctx, ws, vs, idxs, wacc, vacc, iacc, fault) do
    case Operator.apply_batch(op.mod, ctx, ws, vs, st.table, info: op.info) do
      {m, w2, v2, nil} ->
        {done, rest} = Enum.split(idxs, m)
        run_chunks(st, op, ctx, Enum.drop(ws, m), Enum.drop(vs, m), rest, [w2 | wacc], [v2 | vacc], [done | iacc], fault)

      {m, w2, v2, f} ->
        f = fault_at(op, Enum.at(ws, m - 1), Enum.at(idxs, m - 1), f)
        wacc = [Enum.take(w2, m - 1) | wacc]
        vacc = [Enum.take(v2, m - 1) | vacc]
        iacc = [Enum.take(idxs, m - 1) | iacc]
        run_chunks(st, op, ctx, [], [], [], wacc, vacc, iacc, f)
    end
  end

  defp fault_at(op, w, idx, {code, violation}) do
    err =
      Error.new(code, "operator #{op.index}: #{violation} on sequence_id #{w.sequence_id}",
        op_index: op.index,
        sequence_id: w.sequence_id,
        violation: violation
      )

    {err, idx}
  end

  defp assign([], [], [], _last, acc), do: Enum.reverse(acc)

  defp assign([{:rec, idx, :live, orig, _} | rest], [w | ws], [v | vs], last?, acc) do
    e =
      case v do
        :pass when not last? -> {:rec, idx, :live, orig, w}
        :pass -> {:rec, idx, :drop, nil, nil}
        :drop -> {:rec, idx, :drop, nil, nil}
        :emit -> {:rec, idx, :emit, orig, nil}
        :reject -> {:rec, idx, {:dead, Validate.dlq_form(orig, 0, ABI.dlq_reason(:operator_reject))}, nil, nil}
      end

    assign(rest, ws, vs, last?, [e | acc])
  end

  defp assign([e | rest], ws, vs, last?, acc), do: assign(rest, ws, vs, last?, [e | acc])

  # ------------------------------------------------------------------ forwarding

  defp forward(st, batch) do
    {batch, st} =
      case List.last(batch) do
        {:barrier, idx, rec, bms} ->
          {List.replace_at(batch, -1, {:barrier, idx, rec, [st.bitmap | bms]}),
           %{st | bitmap: Dirty.new(st.table.slot_count)}}

        _ ->
          {batch, st}
      end

    st = send_elems(st, batch)

    case List.last(batch) do
      {:barrier, _, rec, _} ->
        if st.first? do
          receive do
            {:nc_committed, e} -> loop(committed(st, e))
            :nc_stop -> :ok
            :nc_halt -> :ok
          end
        else
          loop(%{st | epoch: Validate.sequence_id(rec)})
        end

      last ->
        if boundary?(last), do: :ok, else: loop(st)
    end
  end

  # Sends within the credit; a producer with no credit waits for the consumer's demand.
  defp send_elems(st, []), do: st

  defp send_elems(st, elems) do
    credit = drain_demand(st.credit)
    credit = if credit == 0, do: receive(do: ({:nc_demand, n} -> n; :nc_halt -> throw(:nc_abort))), else: credit
    {now, rest} = Enum.split(elems, credit)
    send(st.next, {:nc_elems, now})
    send_elems(%{st | credit: credit - length(now)}, rest)
  end

  defp drain_demand(c) do
    receive do
      {:nc_demand, n} -> drain_demand(c + n)
    after
      0 -> c
    end
  end

  # ------------------------------------------------------------------ terminal stage

  # Writes egress and DLQ in ingress order, counts, and commits at a barrier. A boundary element
  # (barrier, END_OF_STREAM, end of input, truncation) is always the last element of a sub-batch.
  # @spec NC-LIB-RT-012, NC-LIB-RT-022, NC-LIB-STATE-022, NC-LIB-STATE-024
  defp handle(st, batch) do
    t = st.term
    {out, out_n, dlq, dlq_n, {i, o, d, x, k}, last} = tally(batch, t.out_buf, t.out_n, t.dlq_buf, t.dlq_n, {0, 0, 0, 0, 0})

    c = %{t.c | records_in: t.c.records_in + i, records_out: t.c.records_out + o, records_dlq: t.c.records_dlq + d,
               records_dropped: t.c.records_dropped + x, records_control: t.c.records_control + k}

    st = put_t(st, %{t | out_buf: out, out_n: out_n, dlq_buf: dlq, dlq_n: dlq_n, c: c})

    case last do
      nil ->
        st = flush(st)
        publish(st)
        {:continue, st}

      {:rec, _, :eos, _, _} ->
        {:stop, :end_of_stream, flush_sync(st)}

      {:barrier, idx, rec, bms} ->
        barrier(st, idx, rec, bms)

      :end_of_input ->
        {:stop, :end_of_input, flush_sync(st)}

      {:truncated, err} ->
        st = flush_sync(st)
        publish(st)
        raise err

      {:halt, _} ->
        :halted
    end
  end

  # Buffers egress and DLQ forms and counts every element; returns the boundary element, if any.
  defp tally([], out, on, dlq, dn, c), do: {out, on, dlq, dn, c, nil}

  defp tally([{:rec, _, :emit, orig, _} | r], out, on, dlq, dn, {i, o, d, x, k}),
    do: tally(r, [Validate.egress_form(orig) | out], on + 1, dlq, dn, {i + 1, o + 1, d, x, k})

  defp tally([{:rec, _, {:dead, bin}, _, _} | r], out, on, dlq, dn, {i, o, d, x, k}),
    do: tally(r, out, on, [bin | dlq], dn + 1, {i + 1, o, d + 1, x, k})

  defp tally([{:rec, _, :drop, _, _} | r], out, on, dlq, dn, {i, o, d, x, k}),
    do: tally(r, out, on, dlq, dn, {i + 1, o, d, x + 1, k})

  defp tally([{:rec, _, :tick, _, _} | r], out, on, dlq, dn, {i, o, d, x, k}),
    do: tally(r, out, on, dlq, dn, {i + 1, o, d, x, k + 1})

  defp tally([{:rec, _, :eos, _, _} = e], out, on, dlq, dn, {i, o, d, x, k}),
    do: {out, on, dlq, dn, {i + 1, o, d, x, k + 1}, e}

  defp tally([{:barrier, _, _, _} = e], out, on, dlq, dn, {i, o, d, x, k}),
    do: {out, on, dlq, dn, {i + 1, o, d, x, k + 1}, e}

  defp tally([:end_of_input = e], out, on, dlq, dn, c), do: {out, on, dlq, dn, c, e}
  defp tally([{:truncated, _} = e], out, on, dlq, dn, c), do: {out, on, dlq, dn, c, e}
  defp tally([{:halt, _} = e], out, on, dlq, dn, c), do: {out, on, dlq, dn, c, e}

  defp tally([{:rec, idx, :live, _, _} | _], _out, _on, _dlq, _dn, _c),
    do: throw({:nc_fault, Error.new("NC-E-INVARIANT", "a LIVE record reached the end of the chain"), idx})

  defp barrier(st, idx, rec, bms) do
    st = flush_sync(st)

    # Nothing commits after a halt; the stage keeps draining until the halt marker reaches it.
    if halted?(st),
      do: {:continue, %{st | bitmap: Dirty.new(st.table.slot_count)}},
      else: commit(st, idx, rec, bms)
  end

  defp commit(st, idx, rec, bms) do
    t = st.term
    store = Store.merge_barrier(t.store, [st.bitmap | bms])
    epoch = Validate.sequence_id(rec)

    h = %{
      epoch_id: epoch,
      ingress_record_offset: idx + 1,
      egress_record_offset: t.sink.records,
      dlq_record_offset: t.dlq.records,
      barrier_timestamp_ns: Validate.timestamp_ns(rec)
    }

    store =
      case Store.commit(store, st.table, h) do
        {:ok, store} -> store
        {:error, err} -> raise err
      end

    c = t.c |> inc([:epochs_committed]) |> Map.put(:last_epoch, epoch)
    st = %{put_t(st, %{t | store: store, c: c}) | bitmap: Dirty.new(st.table.slot_count)}
    publish(st)

    # The first committed epoch >= E ends the run, also when the stream's barriers skip E.
    # @spec NC-LIB-RT-023
    if is_integer(t.stop_at) and epoch >= t.stop_at do
      if st.s_count > 1, do: send(st.stage0, :nc_stop)
      {:stop, :stop_at_epoch, st}
    else
      if st.s_count > 1, do: send(st.stage0, {:nc_committed, epoch})
      {:committed, epoch, st}
    end
  end

  defp put_t(st, t), do: %{st | term: t}
  defp inc(c, keys), do: Enum.reduce(keys, c, fn k, c -> Map.update!(c, k, &(&1 + 1)) end)

  defp halted?(st), do: :atomics.get(st.halted, 1) == 1

  # Nothing reaches the sinks once the run has halted: the buffers are dropped, and the stage keeps
  # running its operators until the halt marker reaches it.
  defp flush(%{term: t} = st) do
    if halted?(st), do: put_t(st, %{t | out_buf: [], out_n: 0, dlq_buf: [], dlq_n: 0}), else: push(st, t)
  end

  defp push(st, t) do
    sink = Sink.push(t.sink, Enum.reverse(t.out_buf), t.out_n)
    dlq = Sink.push(t.dlq, Enum.reverse(t.dlq_buf), t.dlq_n)
    put_t(st, %{t | sink: sink, dlq: dlq, out_buf: [], out_n: 0, dlq_buf: [], dlq_n: 0})
  end

  defp flush_sync(st) do
    %{term: t} = st = flush(st)
    if halted?(st), do: st, else: put_t(st, %{t | sink: Sink.sync(t.sink), dlq: Sink.sync(t.dlq)})
  end

  # The shared counters stop at the halt.
  defp publish(%{term: %{c: c}, counters: counters} = st) do
    unless halted?(st), do: for({k, v} <- c, do: :atomics.put(counters, Pipeline.counter_index(k), v))
    :ok
  end

end
