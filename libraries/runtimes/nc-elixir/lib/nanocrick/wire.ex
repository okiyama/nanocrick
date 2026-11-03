defmodule Nanocrick.Wire do
  @moduledoc """
  `NC-WIRE-RECORD` (`NCWIRE.cpy`, 128 bytes) as a struct. `Nanocrick.ABI.decode_wire/1` builds it from
  the binary and `Nanocrick.ABI.encode_wire/1` writes it back. `op_scratch` is the 16-byte binary at
  record offset 48 and `payload` the 64-byte binary at offset 64; `primary_value` is signed.
  """

  defstruct sequence_id: 0,
            timestamp_ns: 0,
            domain_id: 0,
            category_code: 0,
            status_flag: 0,
            layout_id: 0,
            primary_value: 0,
            secondary_value: 0,
            record_crc32: 0,
            record_flags: 0,
            dlq_op_index: 0,
            dlq_reason: 0,
            op_scratch: <<0::128>>,
            payload: <<0::512>>

  @type t :: %__MODULE__{
          sequence_id: non_neg_integer(),
          timestamp_ns: non_neg_integer(),
          domain_id: non_neg_integer(),
          category_code: non_neg_integer(),
          status_flag: byte(),
          layout_id: byte(),
          primary_value: integer(),
          secondary_value: non_neg_integer(),
          record_crc32: non_neg_integer(),
          record_flags: byte(),
          dlq_op_index: byte(),
          dlq_reason: non_neg_integer(),
          op_scratch: <<_::128>>,
          payload: <<_::512>>
        }

  @doc "`op_scratch[k]`."
  def scratch(%__MODULE__{op_scratch: s}, k) when k in 0..15, do: :binary.at(s, k)

  @doc "The wire with `op_scratch[k] = v`."
  def put_scratch(%__MODULE__{op_scratch: s} = w, k, v) when k in 0..15 and v in 0..255 do
    <<a::binary-size(^k), _, b::binary>> = s
    %{w | op_scratch: <<a::binary, v, b::binary>>}
  end
end
