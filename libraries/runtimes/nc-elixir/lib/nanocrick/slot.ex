defmodule Nanocrick.Slot do
  @moduledoc """
  One live slot as handed to an operator: `{atomics_ref, base_word}`, where the slot's eight unsigned
  64-bit words are the atomics indices `base_word + 1 .. base_word + 8` (word `w` holds slot bytes
  `8w .. 8w + 7`, little-endian). Read and write it with `Nanocrick.State`.
  """
  @type t :: {:atomics.atomics_ref(), non_neg_integer()}
end
