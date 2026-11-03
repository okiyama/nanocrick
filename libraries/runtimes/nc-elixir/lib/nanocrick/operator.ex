defmodule Nanocrick.Operator do
  @moduledoc """
  The Elixir operator behaviour (runtime-design §6.3) and the host's batch loop over it.

  An operator is a module with `info/0` and `apply/3`. `apply/3` receives the context, the host's copy
  of the record and the record's slot, and returns `{verdict, wire}` with `verdict` one of `:pass`,
  `:emit`, `:drop`, `:reject`. The host adopts only the operator's owned `op_scratch` bytes from the
  returned wire; every other record byte stays the host's.
  """
  import Bitwise
  alias Nanocrick.{ABI, OpCtx, OpInfo, State, Wire}

  @type verdict :: :pass | :emit | :drop | :reject
  @callback info() :: OpInfo.t()
  @callback apply(OpCtx.t(), Wire.t(), Nanocrick.Slot.t()) :: {verdict(), Wire.t()}

  @verdicts [:pass, :emit, :drop, :reject]
  @mask64 0xFFFF_FFFF_FFFF_FFFF

  @doc """
  The protocol violation, if any, of operator `ctx.op_index` returning verdict term `v`
  (abi-design §9): `nil`, `"misplaced_emit"`, `"misplaced_reject"` or `"bad_verdict"` (any term other
  than the four verdict atoms).
  """
  # @spec NC-LIB-ABI-054, NC-LIB-ABI-060
  def violation_of(%OpCtx{}, v) when v in [:pass, :drop], do: nil
  def violation_of(%OpCtx{op_index: k, op_count: n}, :emit), do: if(k + 1 == n, do: nil, else: "misplaced_emit")
  def violation_of(%OpCtx{op_index: k}, :reject), do: if(k == 0, do: nil, else: "misplaced_reject")
  def violation_of(%OpCtx{}, _), do: "bad_verdict"

  @doc """
  Runs operator `mod` over `wires` (`n >= 1`) in index order with the in/out `verdicts`: the in-order
  loop over `apply/3`. When `ctx.op_index > 0` a record whose incoming verdict is not `:pass` is skipped
  and keeps its verdict. The loop stops at the first `:reject` or protocol failure and returns
  `{m, wires, verdicts, fault}`: `m` (`1..n`) counts the records it reached including the failing one,
  `wires` and `verdicts` are the first `m` entries after the calls, and `fault` is `nil` or
  `{code, violation}` for the record at `m - 1` (`"NC-E-OPERATOR-PROTOCOL"` with `bad_verdict`,
  `misplaced_emit`, `misplaced_reject`, `ownership` or `write_before_reject`; `"NC-E-OPERATOR-TRAP"`
  with `panic`).

  Options: `info:` the operator's `OpInfo` (default `mod.info()`); `check:` the slot-byte mask
  compared before and after each call under `--verify-ownership` (`nil`: no check). With a check the
  whole record outside the operator's owned scratch bytes is compared too, and a `:reject` must leave
  every slot and record byte unchanged.
  """
  # @spec NC-LIB-RT-015, NC-LIB-RT-018, NC-LIB-ABI-055, NC-LIB-ABI-059, NC-LIB-ABI-060, NC-LIB-RT-013
  def apply_batch(mod, %OpCtx{} = ctx, [_ | _] = wires, verdicts, %State{} = state, opts \\ []) do
    info = Keyword.get_lazy(opts, :info, fn -> mod.info() end)

    check = Keyword.get(opts, :check)
    {scratch, slot_bits, reject_bits, rec_bits} = masks(info.owned_scratch_bytes, info.owned_slot_bytes, check)

    b = %{
      mod: mod,
      ctx: ctx,
      state: state,
      skip?: ctx.op_index > 0,
      scratch: scratch,
      check: check,
      slot_bits: slot_bits,
      reject_bits: reject_bits,
      rec_bits: rec_bits
    }

    loop(wires, verdicts, b, 0, [], [])
  end

  # The owned scratch byte list and, under a check, the bit masks over the little-endian integers of
  # the 64 slot bytes and the 128 record bytes; memoized per process, since a stage calls apply_batch
  # once per record under --verify-ownership.
  defp masks(owned_scratch, owned_slot, check) do
    key = {:nc_operator_masks, owned_scratch, owned_slot, check}

    case Process.get(key) do
      nil ->
        v =
          if check,
            do: {owned_list(owned_scratch), mask_bits(check, 64), mask_bits(band(bor(check, owned_slot), @mask64), 64),
                 mask_bits(ABI.rec_mask_outside_scratch(owned_scratch), 128)},
            else: {owned_list(owned_scratch), nil, nil, nil}

        Process.put(key, v)
        v

      v ->
        v
    end
  end

  defp loop([], [], _b, m, wacc, vacc), do: {m, Enum.reverse(wacc), Enum.reverse(vacc), nil}

  defp loop([w | ws], [v | vs], %{skip?: true} = b, m, wacc, vacc) when v != :pass,
    do: loop(ws, vs, b, m + 1, [w | wacc], [v | vacc])

  defp loop([w | ws], [_ | vs], b, m, wacc, vacc) do
    case call(b, w) do
      {:ok, :reject, w2} -> {m + 1, Enum.reverse([w2 | wacc]), Enum.reverse([:reject | vacc]), nil}
      {:ok, v2, w2} -> loop(ws, vs, b, m + 1, [w2 | wacc], [v2 | vacc])
      {:fault, v2, w2, fault} -> {m + 1, Enum.reverse([w2 | wacc]), Enum.reverse([v2 | vacc]), fault}
    end
  end

  # One apply/3 call: the returned wire's owned scratch bytes are adopted into the host's copy.
  defp call(b, w) do
    slot = State.slot(b.state, w.domain_id)
    before = if b.check, do: {State.read_slot(b.state, w.domain_id), ABI.encode_wire(w)}

    result =
      try do
        {:returned, b.mod.apply(b.ctx, w, slot)}
      rescue
        e -> {:raised, e}
      catch
        kind, reason -> {:raised, {kind, reason}}
      end

    case result do
      {:raised, _} ->
        {:fault, :panic, w, {"NC-E-OPERATOR-TRAP", "panic"}}

      {:returned, {v2, %Wire{op_scratch: <<_::binary-16>>} = w2}} when v2 in @verdicts ->
        adopted = adopt(w, w2, b.scratch)

        case violation_of(b.ctx, v2) do
          nil -> verify(b, w, v2, w2, adopted, before)
          kind -> {:fault, v2, adopted, {"NC-E-OPERATOR-PROTOCOL", kind}}
        end

      {:returned, {v2, _}} ->
        {:fault, v2, w, {"NC-E-OPERATOR-PROTOCOL", "bad_verdict"}}

      {:returned, other} ->
        {:fault, other, w, {"NC-E-OPERATOR-PROTOCOL", "bad_verdict"}}
    end
  end

  defp verify(%{check: nil}, _w, v2, _w2, adopted, _before), do: {:ok, v2, adopted}

  defp verify(b, w, v2, w2, adopted, {slot_before, wire_before}) do
    slot_after = State.read_slot(b.state, w.domain_id)
    wire_after = encode_or_nil(w2)

    cond do
      differ?(slot_before, slot_after, b.slot_bits) or wire_after == nil or
          differ?(wire_before, wire_after, b.rec_bits) ->
        {:fault, v2, adopted, {"NC-E-OPERATOR-PROTOCOL", "ownership"}}

      v2 == :reject and (differ?(slot_before, slot_after, b.reject_bits) or wire_after != wire_before) ->
        {:fault, v2, adopted, {"NC-E-OPERATOR-PROTOCOL", "write_before_reject"}}

      true ->
        {:ok, v2, adopted}
    end
  end

  defp encode_or_nil(w2) do
    ABI.encode_wire(w2)
  rescue
    _ -> nil
  end

  # True when the bytes selected by `bits` (see mask_bits/2) differ between `a` and `b`.
  defp differ?(a, b, bits),
    do: band(bxor(:binary.decode_unsigned(a, :little), :binary.decode_unsigned(b, :little)), bits) != 0

  # Byte mask (bit i = byte i) widened to a bit mask over the little-endian integer of the bytes.
  defp mask_bits(mask, n) do
    Enum.reduce(0..(n - 1), 0, fn i, acc ->
      if band(mask >>> i, 1) == 1, do: bor(acc, 0xFF <<< (8 * i)), else: acc
    end)
  end

  defp owned_list(owned_scratch), do: for(k <- 0..15, band(owned_scratch >>> k, 1) == 1, do: k)

  # The host's copy with only the operator's owned scratch bytes taken from the returned wire.
  defp adopt(host, _ret, []), do: host
  defp adopt(host, ret, [k | ks]), do: adopt(Wire.put_scratch(host, k, Wire.scratch(ret, k)), ret, ks)
end
