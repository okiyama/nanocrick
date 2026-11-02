defmodule Nanocrick.Fraud do
  @moduledoc """
  The `NC-LIB-CONF` reference fraud chain (conformance-design §3) as `Nanocrick.Operator` modules over
  profile 1 `ACCOUNT` slots: `fraud.spend` (words 0 and byte 32), `fraud.velocity` (word 1 and byte 33)
  and `fraud.geo` (words 2..3 and byte 34). The three risk flags share word 4, so each operator sets its
  flag with `Nanocrick.State.set_flag/2` and declares `NC_ALG_STICKY_ONLY`. Arithmetic is masked to 64
  bits explicitly.
  """

  @doc "Looks up a reference operator by its `--operators` name."
  def by_name("fraud.spend"), do: {:ok, Nanocrick.Fraud.Spend}
  def by_name("fraud.velocity"), do: {:ok, Nanocrick.Fraud.Velocity}
  def by_name("fraud.geo"), do: {:ok, Nanocrick.Fraud.Geo}
  def by_name(_), do: :error

  defmodule Spend do
    @moduledoc "`fraud.spend` (operator 0)."
    @behaviour Nanocrick.Operator
    import Bitwise
    alias Nanocrick.{OpInfo, State, Wire}

    @mask 0xFFFF_FFFF_FFFF_FFFF
    @spend_limit 500_000

    @impl true
    # @spec NC-LIB-CONF-002
    def info,
      do: %OpInfo{name: "fraud.spend", layout_id: 1, profile_id: 1, owned_slot_bytes: 0x0000_0001_0000_00FF,
                  owned_scratch_bytes: 0x1, algebra_flags: 0x07}

    @impl true
    # @spec NC-LIB-CONF-003, NC-LIB-CONF-004, NC-LIB-RT-030
    def apply(_ctx, %Wire{timestamp_ns: 0} = w, _slot), do: {:reject, w}

    def apply(_ctx, %Wire{primary_value: amount} = w, slot) do
      State.put_u64(slot, 0, band(State.get_u64(slot, 0) + amount, @mask))
      if amount > @spend_limit, do: State.set_flag(slot, 32)
      {:pass, Wire.put_scratch(w, 0, State.get_byte(slot, 32))}
    end
  end

  defmodule Velocity do
    @moduledoc "`fraud.velocity` (operator 1), profile 1 cumulative count."
    @behaviour Nanocrick.Operator
    import Bitwise
    alias Nanocrick.{OpInfo, State, Wire}

    @mask 0xFFFF_FFFF_FFFF_FFFF
    @velocity_limit 25

    @impl true
    # @spec NC-LIB-CONF-002
    def info,
      do: %OpInfo{name: "fraud.velocity", layout_id: 1, profile_id: 1, owned_slot_bytes: 0x0000_0002_0000_FF00,
                  owned_scratch_bytes: 0x2, algebra_flags: 0x07}

    @impl true
    # @spec NC-LIB-CONF-005, NC-LIB-RT-030
    def apply(_ctx, w, slot) do
      n = band(State.get_u64(slot, 1) + 1, @mask)
      State.put_u64(slot, 1, n)
      if n > @velocity_limit, do: State.set_flag(slot, 33)
      {:pass, Wire.put_scratch(w, 1, State.get_byte(slot, 33))}
    end
  end

  defmodule Geo do
    @moduledoc "`fraud.geo` (operator 2, last)."
    @behaviour Nanocrick.Operator
    import Bitwise
    alias Nanocrick.{OpInfo, State, Wire}

    @mask 0xFFFF_FFFF_FFFF_FFFF
    @geo_window_ns 60_000_000_000

    @impl true
    # @spec NC-LIB-CONF-002
    def info,
      do: %OpInfo{name: "fraud.geo", layout_id: 1, profile_id: 1, owned_slot_bytes: 0x0000_0004_FFFF_0000,
                  owned_scratch_bytes: 0x0, algebra_flags: 0x04}

    @impl true
    # @spec NC-LIB-CONF-006, NC-LIB-CONF-007, NC-LIB-CONF-008, NC-LIB-RT-030
    def apply(_ctx, %Wire{timestamp_ns: ts, secondary_value: geo} = w, slot) do
      last_ts = State.get_u64(slot, 2)
      seen = last_ts != 0
      late = seen and ts < last_ts

      if seen and not late and geo != State.get_u64(slot, 3) and band(ts - last_ts, @mask) < @geo_window_ns do
        State.set_flag(slot, 34)
      end

      if not late do
        State.put_u64(slot, 2, ts)
        State.put_u64(slot, 3, geo)
      end

      if bor(bor(Wire.scratch(w, 0), Wire.scratch(w, 1)), State.get_byte(slot, 34)) != 0,
        do: {:emit, w},
        else: {:pass, w}
    end
  end
end
