defmodule Nanocrick.OpCtx do
  @moduledoc """
  The per-call operator context (`NC-OP-CTX`, `NCOPABI.cpy`): last committed epoch, the operator's
  chain index and the chain length. `Nanocrick.ABI.encode_op_ctx/1` gives its 24-byte form.
  """
  defstruct epoch_id: 0, op_index: 0, op_count: 1, abi_version: 1

  @type t :: %__MODULE__{
          epoch_id: non_neg_integer(),
          op_index: non_neg_integer(),
          op_count: pos_integer(),
          abi_version: non_neg_integer()
        }
end
