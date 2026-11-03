defmodule Nanocrick.State do
  @moduledoc """
  Live state (state-design §2, runtime-design §6.3): an `:atomics` array of `slot_count * 8` unsigned
  64-bit words, slot `d` occupying words `8d + 1 .. 8d + 8` (word `w` = slot bytes `8w .. 8w + 7`,
  little-endian). Signed fields are stored as their two's-complement bit pattern. Every value written
  is masked to 64 bits; signed reads map values `>= 2^63` to negative numbers.

  Operators address one slot (`Nanocrick.Slot.t`) with the word-granular `get_u64/2`, `get_i64/2`,
  `put_u64/3`, `put_i64/3`, the byte read `get_byte/2`, and `set_flag/2` for a sticky `0 -> 1` flag
  byte in a word shared with another operator.

  The table is never a mapping of a savepoint file: commits and exports read it word by word.
  """
  import Bitwise

  @mask 0xFFFF_FFFF_FFFF_FFFF
  @sign 0x8000_0000_0000_0000

  defstruct [:ref, :slot_count]
  @type t :: %__MODULE__{ref: :atomics.atomics_ref(), slot_count: pos_integer()}

  @doc "A zeroed table of `slot_count` slots."
  # @spec NC-LIB-RT-031, NC-LIB-STATE-001
  def new(slot_count) when is_integer(slot_count) and slot_count >= 1 do
    %__MODULE__{ref: :atomics.new(slot_count * 8, signed: false), slot_count: slot_count}
  end

  @doc "The slot of `domain_id`."
  def slot(%__MODULE__{ref: ref, slot_count: n}, domain_id) when domain_id >= 0 and domain_id < n,
    do: {ref, domain_id * 8}

  @doc "`x` wrapped to an unsigned 64-bit value."
  def wrap_u64(x), do: band(x, @mask)

  @doc "`x` wrapped to a signed 64-bit (two's complement) value."
  def wrap_i64(x), do: (v = band(x, @mask); if(v >= @sign, do: v - (1 <<< 64), else: v))

  @doc "Word `w` (0..7) of the slot, unsigned."
  def get_u64({ref, base}, w) when w in 0..7, do: :atomics.get(ref, base + w + 1)

  @doc "Word `w` of the slot as a signed 64-bit value."
  def get_i64(slot, w), do: wrap_i64(get_u64(slot, w))

  @doc "Writes word `w`, masked to 64 bits."
  # @spec NC-LIB-RT-030, NC-LIB-RT-031
  def put_u64({ref, base}, w, v) when w in 0..7, do: :atomics.put(ref, base + w + 1, band(v, @mask))

  @doc "Writes a signed value to word `w` as its two's-complement bit pattern."
  def put_i64(slot, w, v), do: put_u64(slot, w, v)

  @doc "Slot byte `off` (0..63)."
  def get_byte({ref, base}, off) when off in 0..63,
    do: band(:atomics.get(ref, base + (off >>> 3) + 1) >>> (8 * band(off, 7)), 0xFF)

  @doc """
  Sets slot byte `off` from 0 to 1, idempotently: it reads the word and adds `1 <<< (8 * (off &&& 7))`
  only when that byte is 0. Only the byte's single owning operator writes it, so the read-then-add never
  carries into a neighbouring byte that another operator owns.
  """
  # @spec NC-LIB-RT-031
  def set_flag({ref, base}, off) when off in 0..63 do
    idx = base + (off >>> 3) + 1
    shift = 8 * band(off, 7)

    if band(:atomics.get(ref, idx) >>> shift, 0xFF) == 0 do
      :atomics.add(ref, idx, 1 <<< shift)
    end

    :ok
  end

  @doc "The 64 bytes of slot `domain_id`."
  def read_slot(%__MODULE__{ref: ref} = t, domain_id) do
    {_, base} = slot(t, domain_id)
    words(ref, base + 1, base + 8)
  end

  @doc "Overwrites the 64 bytes of slot `domain_id`."
  def write_slot(%__MODULE__{ref: ref} = t, domain_id, <<_::binary-64>> = bytes) do
    {_, base} = slot(t, domain_id)
    put_words(ref, base + 1, bytes)
  end

  @doc "The unpadded slot region: `slot_count * 64` bytes."
  def slot_region(%__MODULE__{ref: ref, slot_count: n}), do: words(ref, 1, n * 8)

  @doc "4 KiB page `p` of the slot region, zero-padded past the last slot."
  def page(%__MODULE__{ref: ref, slot_count: n}, p) do
    first = p * 512 + 1
    last = min(p * 512 + 512, n * 8)
    bytes = if first <= last, do: words(ref, first, last), else: <<>>
    pad(bytes, 4096)
  end

  @doc "64 KiB Merkle chunk `c` of the unpadded slot region (the last chunk may be shorter)."
  def chunk(%__MODULE__{ref: ref, slot_count: n}, c) do
    words(ref, c * 8192 + 1, min(c * 8192 + 8192, n * 8))
  end

  @doc "Copies a `slot_count * 64`-byte slot region into the table."
  # @spec NC-LIB-STATE-049
  def load(%__MODULE__{ref: ref, slot_count: n}, region) when byte_size(region) == n * 64,
    do: put_words(ref, 1, region)

  @doc "Zeroes the table."
  def zero(%__MODULE__{ref: ref, slot_count: n}) do
    for i <- 1..(n * 8), do: :atomics.put(ref, i, 0)
    :ok
  end

  defp words(ref, first, last), do: for(i <- first..last//1, into: <<>>, do: <<:atomics.get(ref, i)::little-64>>)

  defp put_words(_ref, _i, <<>>), do: :ok

  defp put_words(ref, i, <<w::little-64, rest::binary>>) do
    :atomics.put(ref, i, w)
    put_words(ref, i + 1, rest)
  end

  defp pad(bytes, size) when byte_size(bytes) == size, do: bytes
  defp pad(bytes, size), do: <<bytes::binary, 0::size((size - byte_size(bytes)) * 8)>>

  @doc "`page_count = ceil(slot_count / 64)`."
  # @spec NC-LIB-STATE-002
  def page_count(slot_count), do: div(slot_count + 63, 64)

  defmodule Dirty do
    @moduledoc """
    A stage's private dirty-page bitmap (state-design §3): an `:atomics` array of
    `ceil(page_count / 64)` unsigned words that only its stage process writes; bit `p & 63` of word
    `p >>> 6` marks 4 KiB page `p = domain_id >>> 6`. The committer folds bitmaps into `D`, `DA` and
    `DB`, which it holds as non-negative integers with bit `p` per page.
    """
    import Bitwise

    @doc "A zeroed bitmap for a table of `slot_count` slots."
    # @spec NC-LIB-STATE-002
    def new(slot_count) do
      pages = Nanocrick.State.page_count(slot_count)
      :atomics.new(max(div(pages + 63, 64), 1), signed: false)
    end

    @doc "Marks the page holding `domain_id` (one unconditional OR)."
    # @spec NC-LIB-STATE-003
    def mark(bm, domain_id) do
      p = domain_id >>> 6
      idx = (p >>> 6) + 1
      bit = 1 <<< band(p, 63)
      old = :atomics.get(bm, idx)
      if band(old, bit) == 0, do: :atomics.put(bm, idx, bor(old, bit))
      :ok
    end

    @doc """
    The bitmap as an integer with bit `p` per page: its words, most significant first, as one
    big-endian binary decoded once, so the work is linear in the word count.
    """
    def to_integer(bm) when is_integer(bm), do: bm

    def to_integer(bm) do
      %{size: n} = :atomics.info(bm)
      :binary.decode_unsigned(for(i <- n..1//-1, into: <<>>, do: <<:atomics.get(bm, i)::64>>))
    end

    @doc """
    The set bits of a page-set integer in ascending order, read one 64-bit little-endian word at a
    time, so the work is linear in the page count.
    """
    def pages(0), do: []

    def pages(int) when is_integer(int) and int > 0 do
      bin = :binary.encode_unsigned(int, :little)
      pad = rem(8 - rem(byte_size(bin), 8), 8)
      words(<<bin::binary, 0::size(pad * 8)>>, 0, [])
    end

    defp words(<<>>, _base, acc), do: Enum.reverse(acc)
    defp words(<<0::64, rest::binary>>, base, acc), do: words(rest, base + 64, acc)

    defp words(<<w::little-64, rest::binary>>, base, acc) do
      acc = Enum.reduce(0..63, acc, fn b, acc -> if band(w >>> b, 1) == 1, do: [base + b | acc], else: acc end)
      words(rest, base + 64, acc)
    end

    @doc "Bits `0 .. page_count - 1` set, bits `>= page_count` clear."
    def all(slot_count), do: (1 <<< Nanocrick.State.page_count(slot_count)) - 1
  end
end
