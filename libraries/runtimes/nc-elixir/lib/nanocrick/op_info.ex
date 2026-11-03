defmodule Nanocrick.OpInfo do
  @moduledoc """
  What an operator declares (`NC-OP-INFO`, `NCOPABI.cpy`): ABI version, accepted `layout_id`, required
  `profile_id`, the slot bytes it may write (`owned_slot_bytes`, bit i = slot byte i), the `op_scratch`
  bytes it may write (`owned_scratch_bytes`, bit k = scratch byte k) and its `algebra_flags`
  (`NC_ALG_ASSOCIATIVE` 0x01, `NC_ALG_COMMUTATIVE` 0x02, `NC_ALG_STICKY_ONLY` 0x04).
  `Nanocrick.ABI.encode_op_info/1` gives its 64-byte form.
  """
  defstruct name: "",
            abi_version: 1,
            layout_id: 0,
            profile_id: 0,
            owned_slot_bytes: 0,
            owned_scratch_bytes: 0,
            algebra_flags: 0

  @type t :: %__MODULE__{
          name: String.t(),
          abi_version: non_neg_integer(),
          layout_id: byte(),
          profile_id: non_neg_integer(),
          owned_slot_bytes: non_neg_integer(),
          owned_scratch_bytes: non_neg_integer(),
          algebra_flags: non_neg_integer()
        }
end
