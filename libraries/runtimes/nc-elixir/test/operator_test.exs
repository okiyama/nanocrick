defmodule Nanocrick.OperatorTest do
  use ExUnit.Case, async: true
  import Bitwise
  alias Nanocrick.{Operator, OpCtx, OpInfo, State, Wire}
  alias Nanocrick.Fraud

  defmodule Script do
    @moduledoc "Test operator: returns whatever the record's category_code selects, reporting each call."
    @behaviour Nanocrick.Operator
    def info,
      do: %OpInfo{name: "test.script", layout_id: 1, profile_id: 1, owned_slot_bytes: 0xFF00, owned_scratch_bytes: 0x2}

    def apply(_ctx, w, slot) do
      send(self(), {:applied, w.sequence_id})

      case w.category_code do
        0 -> {:pass, w}
        1 -> {:emit, w}
        2 -> {:drop, w}
        3 -> {:reject, w}
        4 -> {:maybe, w}
        5 -> :pass
        6 -> {:pass, :not_a_wire}
        7 -> raise "operator bug"
        8 -> {:pass, %{Wire.put_scratch(w, 1, 7) | sequence_id: 999, op_scratch: <<9, 7, 0::112>>}}
        9 -> (State.put_u64(slot, 0, 1); {:pass, w})
        10 -> {:pass, %{w | op_scratch: <<1, 2, 3>>}}
        11 -> throw(:oops)
      end
    end
  end

  defp ctx(k, n \\ 3), do: %OpCtx{epoch_id: 0, op_index: k, op_count: n, abi_version: 1}

  defp w(seq, code, dom \\ 0),
    do: %Wire{sequence_id: seq, category_code: code, domain_id: dom, layout_id: 1, status_flag: 1}

  defp batch(op, k, wires, verdicts, opts \\ []) do
    Operator.apply_batch(op, ctx(k), wires, verdicts, State.new(4), opts)
  end

  defp applied do
    receive do
      {:applied, s} -> [s | applied()]
    after
      0 -> []
    end
  end

  # @spec NC-LIB-RT-015, NC-LIB-ABI-055
  test "apply_batch is an in-order loop over apply/3 that skips, stops and returns m" do
    ws = [w(1, 0), w(2, 0), w(3, 0)]
    assert {3, _, [:pass, :pass, :pass], nil} = batch(Script, 0, ws, [:pass, :pass, :pass])
    assert applied() == [1, 2, 3]
    # op_index > 0 skips records whose incoming verdict is not :pass and leaves it unchanged.
    assert {3, _, [:drop, :pass, :reject], nil} = batch(Script, 1, ws, [:drop, :pass, :reject])
    assert applied() == [2]
    # All skipped: m == n.
    assert {3, _, [:drop, :drop, :drop], nil} = batch(Script, 1, ws, [:drop, :drop, :drop])
    assert applied() == []
    # Stops at the first REJECT (op 0); m includes it.
    assert {2, [_, _], [:pass, :reject], nil} = batch(Script, 0, [w(1, 0), w(2, 3), w(3, 0)], [:pass, :pass, :pass])
    assert applied() == [1, 2]
    # Stops at a protocol failure (EMIT at a non-last operator); m includes it.
    assert {2, _, [:pass, :emit], {"NC-E-OPERATOR-PROTOCOL", "misplaced_emit"}} =
             batch(Script, 0, [w(1, 0), w(2, 1), w(3, 0)], [:pass, :pass, :pass])

    assert {1, _, [:reject], {"NC-E-OPERATOR-PROTOCOL", "misplaced_reject"}} = batch(Script, 1, [w(1, 3)], [:pass])
    assert {1, _, [:emit], nil} = Operator.apply_batch(Script, ctx(2), [w(1, 1)], [:pass], State.new(1))
    assert {1, _, [:drop], nil} = batch(Script, 1, [w(1, 2)], [:pass])
  end

  # @spec NC-LIB-ABI-060, NC-LIB-RT-018, NC-LIB-ABI-054
  test "any return other than {verdict atom, wire} is a bad_verdict protocol violation" do
    for code <- [4, 5, 6, 10] do
      assert {1, _, [_], {"NC-E-OPERATOR-PROTOCOL", "bad_verdict"}} = batch(Script, 1, [w(1, code)], [:pass]),
             "category #{code}"
    end
  end

  # @spec NC-LIB-ABI-059
  test "an exception, throw or exit in apply/3 is an operator trap" do
    assert {2, _, _, {"NC-E-OPERATOR-TRAP", "panic"}} = batch(Script, 1, [w(1, 0), w(2, 7)], [:pass, :pass])
    assert {1, _, _, {"NC-E-OPERATOR-TRAP", "panic"}} = batch(Script, 1, [w(1, 11)], [:pass])
  end

  # @spec NC-LIB-RT-018, NC-LIB-RT-013
  test "the host adopts only the operator's owned op_scratch bytes from the returned wire" do
    assert {1, [got], [:pass], nil} = batch(Script, 1, [w(1, 8)], [:pass])
    assert got.sequence_id == 1
    assert got.op_scratch == <<0, 7, 0::112>>
    # With --verify-ownership the whole returned wire is compared with the pre-call copy.
    assert {1, _, _, {"NC-E-OPERATOR-PROTOCOL", "ownership"}} =
             batch(Script, 1, [w(1, 8)], [:pass], check: band(bnot(0xFF00), 0xFFFF_FFFF_FFFF_FFFF))

    # A slot write outside the owned mask.
    assert {1, _, _, {"NC-E-OPERATOR-PROTOCOL", "ownership"}} =
             batch(Script, 1, [w(1, 9)], [:pass], check: band(bnot(0xFF00), 0xFFFF_FFFF_FFFF_FFFF))
  end

  # --- reference fraud operators (conformance-design §3) ---

  defp fraud(mod, k, wire, t) do
    {1, [out], [v], nil} = Operator.apply_batch(mod, ctx(k), [wire], [:pass], t)
    {v, out}
  end

  defp rec(fields), do: struct(%Wire{layout_id: 1, status_flag: 1, timestamp_ns: 1_000, domain_id: 0}, fields)

  # @spec NC-LIB-CONF-002
  test "the fraud operators declare the reference masks and flags" do
    assert %OpInfo{name: "fraud.spend", abi_version: 1, layout_id: 1, profile_id: 1,
                   owned_slot_bytes: 0x0000_0001_0000_00FF, owned_scratch_bytes: 0x1, algebra_flags: 0x07} =
             Fraud.Spend.info()

    assert %OpInfo{name: "fraud.velocity", owned_slot_bytes: 0x0000_0002_0000_FF00, owned_scratch_bytes: 0x2,
                   algebra_flags: 0x07} = Fraud.Velocity.info()

    assert %OpInfo{name: "fraud.geo", owned_slot_bytes: 0x0000_0004_FFFF_0000, owned_scratch_bytes: 0,
                   algebra_flags: 0x04} = Fraud.Geo.info()

    assert <<1::little-32, 1, 0, 1::little-16, 0x0000_0004_FFFF_0000::little-64, 4::little-32, 0::little-32,
             "fraud.geo", 0::size(23 * 8), 0::64>> = Nanocrick.ABI.encode_op_info(Fraud.Geo.info())
  end

  # @spec NC-LIB-CONF-003, NC-LIB-CONF-004, NC-LIB-RT-030
  test "fraud.spend rejects ts 0, wraps the i64 total and flags amounts over 500,000" do
    t = State.new(1)
    s = State.slot(t, 0)
    assert {:reject, _} = fraud(Fraud.Spend, 0, rec(timestamp_ns: 0, primary_value: 5), t)
    assert State.read_slot(t, 0) == <<0::512>>
    State.put_i64(s, 0, 0x7FFF_FFFF_FFFF_FFFF)
    assert {:pass, out} = fraud(Fraud.Spend, 0, rec(primary_value: 1), t)
    assert State.get_i64(s, 0) == -0x8000_0000_0000_0000
    assert Wire.scratch(out, 0) == 0
    assert {:pass, out} = fraud(Fraud.Spend, 0, rec(primary_value: 500_000), t)
    assert Wire.scratch(out, 0) == 0
    assert {:pass, out} = fraud(Fraud.Spend, 0, rec(primary_value: 500_001), t)
    assert Wire.scratch(out, 0) == 1 and State.get_byte(s, 32) == 1
    assert {:pass, out} = fraud(Fraud.Spend, 0, rec(primary_value: -3), t)
    assert Wire.scratch(out, 0) == 1
  end

  # @spec NC-LIB-CONF-005, NC-LIB-RT-030
  test "fraud.velocity counts with u64 wrap and flags counts over 25" do
    t = State.new(1)
    s = State.slot(t, 0)
    for _ <- 1..25, do: assert({:pass, %Wire{op_scratch: <<0, 0, _::binary>>}} = fraud(Fraud.Velocity, 1, rec([]), t))
    assert {:pass, out} = fraud(Fraud.Velocity, 1, rec([]), t)
    assert State.get_u64(s, 1) == 26 and State.get_byte(s, 33) == 1 and Wire.scratch(out, 1) == 1
    State.put_u64(s, 1, 0xFFFF_FFFF_FFFF_FFFF)
    fraud(Fraud.Velocity, 1, rec([]), t)
    assert State.get_u64(s, 1) == 0
  end

  # @spec NC-LIB-CONF-006, NC-LIB-CONF-007, NC-LIB-CONF-008
  test "fraud.geo flags a geo jump within 60 s, ignores late records and emits on any flag" do
    t = State.new(1)
    s = State.slot(t, 0)
    assert {:pass, _} = fraud(Fraud.Geo, 2, rec(timestamp_ns: 100_000_000_000, secondary_value: 7), t)
    assert {State.get_u64(s, 2), State.get_u64(s, 3)} == {100_000_000_000, 7}
    # Late record: no update, no rule.
    assert {:pass, _} = fraud(Fraud.Geo, 2, rec(timestamp_ns: 1, secondary_value: 8), t)
    assert {State.get_u64(s, 2), State.get_u64(s, 3), State.get_byte(s, 34)} == {100_000_000_000, 7, 0}
    # Scratch flags from earlier operators emit.
    assert {:emit, _} =
             fraud(Fraud.Geo, 2, rec(timestamp_ns: 200_000_000_000, secondary_value: 7, op_scratch: <<0, 1, 0::112>>), t)

    # 60 s apart with a different geo: no flag; then a jump 59.999... s later: flag and emit.
    assert {:pass, _} = fraud(Fraud.Geo, 2, rec(timestamp_ns: 260_000_000_000, secondary_value: 9), t)
    assert State.get_byte(s, 34) == 0
    assert {:emit, _} = fraud(Fraud.Geo, 2, rec(timestamp_ns: 319_999_999_999, secondary_value: 10), t)
    assert State.get_byte(s, 34) == 1
  end

  # @spec NC-LIB-RT-030
  test "no floating point and no floor division in the runtime sources" do
    for f <- Path.wildcard(Path.expand("../lib/**/*.ex", __DIR__)) do
      # Code only: heredocs, strings and comments removed.
      code =
        File.read!(f)
        |> String.replace(~r/"""(.|\n)*?"""/, "")
        |> String.replace(~r/"(\\.|[^"\\])*"/, "")
        |> String.replace(~r/#[^\n]*/, "")

      refute code =~ "floor_div", f
      refute code =~ ~r/\b\d+\.\d+\b/, "#{f}: float literal"
      refute code =~ ~r/[\w)\]]\s+\/\s+[\w(]/, "#{f}: float division"
    end
  end
end
