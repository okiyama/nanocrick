defmodule Nanocrick.Validate do
  @moduledoc """
  Host validation of ingress records (abi-design §5) and the DLQ and egress record forms (§6), over
  the raw 128-byte binaries.
  """
  import Bitwise
  alias Nanocrick.ABI

  @doc """
  `:ok` when the record passes host validation, else `{:error, reason}` with the DLQ reason of the
  first failing check in the normative order: CRC, status, reserved bytes, then the control or the
  data-record checks.
  """
  # @spec NC-LIB-ABI-020, NC-LIB-ABI-021, NC-LIB-ABI-022, NC-LIB-ABI-023, NC-LIB-ABI-024, NC-LIB-ABI-025, NC-LIB-ABI-026, NC-LIB-ABI-027, NC-LIB-ABI-028, NC-LIB-ABI-029, NC-LIB-ABI-030
  def validate(
        <<seq::little-64, _ts::64, dom::little-32, cat::little-16, st::8, lay::8, pv::64, sv::64, crc::little-32,
          rf::8, di::8, dr::little-16, scratch::binary-16, payload::binary-64>> = rec,
        layout_id,
        slot_count,
        last_committed_epoch
      ) do
    cond do
      band(rf, 1) == 1 and ABI.record_crc32(rec) != crc -> {:error, 4}
      st == 0x02 -> {:error, 3}
      st == 0xEE -> {:error, 1}
      st not in [0x01, 0xFC, 0xFE, 0xFF] -> {:error, 2}
      band(rf, 0xFE) != 0 or di != 0 or dr != 0 or scratch != <<0::128>> -> {:error, 5}
      st != 0x01 -> control(st, seq, lay, dom, cat, pv, sv, payload, last_committed_epoch)
      lay < 1 or lay > 5 -> {:error, 6}
      lay != layout_id -> {:error, 7}
      dom >= slot_count -> {:error, 8}
      true -> :ok
    end
  end

  defp control(st, seq, lay, dom, cat, pv, sv, payload, last) do
    cond do
      lay != 0 or dom != 0 or cat != 0 or pv != 0 or sv != 0 or payload != <<0::512>> -> {:error, 10}
      st == 0xFF and seq <= last -> {:error, 9}
      true -> :ok
    end
  end

  @doc "True when the record's CRC is absent or matches."
  def crc_ok?(<<_::binary-40, crc::little-32, rf::8, _::binary>> = rec),
    do: band(rf, 1) == 0 or ABI.record_crc32(rec) == crc

  @doc "True when every field of the control zero-list (abi-design §4) is zero."
  def control_fields_zero?(
        <<_::binary-16, dom::little-32, cat::little-16, _st::8, lay::8, pv::64, sv::64, _::binary-24,
          payload::binary-64>>
      ),
      do: lay == 0 and dom == 0 and cat == 0 and pv == 0 and sv == 0 and payload == <<0::512>>

  @doc """
  The DLQ form of an ingress record: its exact bytes except bytes 45..47 (`dlq_op_index`,
  `dlq_reason`); `record_crc32` is not recomputed.
  """
  # @spec NC-LIB-ABI-031
  def dlq_form(<<pre::binary-45, _::binary-3, post::binary-80>>, op_index, reason),
    do: <<pre::binary, op_index::8, reason::little-16, post::binary>>

  @doc """
  The egress form of a record that passed the operator chain: `status_flag = 0x02`, `op_scratch`
  zeroed, `record_crc32` recomputed when `CRC_PRESENT` is set. Operators write only their owned
  `op_scratch` bytes, which egress zeroes, so the form is a function of the ingress bytes.
  """
  # @spec NC-LIB-ABI-040
  def egress_form(
        <<a::binary-22, _st::8, b::binary-17, crc::binary-4, rf::8, c::binary-3, _scratch::binary-16, p::binary-64>>
      ) do
    if band(rf, 1) == 1 do
      zeroed = <<a::binary, 0x02, b::binary, 0::32, rf::8, c::binary, 0::128, p::binary>>
      <<a::binary, 0x02, b::binary, ABI.record_crc32(zeroed)::little-32, rf::8, c::binary, 0::128, p::binary>>
    else
      <<a::binary, 0x02, b::binary, crc::binary, rf::8, c::binary, 0::128, p::binary>>
    end
  end

  @doc "`sequence_id` of a raw record."
  def sequence_id(<<seq::little-64, _::binary>>), do: seq

  @doc "`timestamp_ns` of a raw record."
  def timestamp_ns(<<_::binary-8, ts::little-64, _::binary>>), do: ts

  @doc "`status_flag` of a raw record."
  def status(<<_::binary-22, st::8, _::binary>>), do: st
end
