defmodule Nanocrick.Test.Datagen do
  @moduledoc """
  Test-only port of `libraries/conformance/datagen` (conformance-design §4–5): the golden fixtures
  G1, G2, G3 and the crash fixture K1 as lists of 128-byte binaries. It encodes records itself,
  independently of `Nanocrick.ABI`, so the runtime's encoder is not checked against itself.
  """
  import Bitwise

  @mask 0xFFFF_FFFF_FFFF_FFFF
  @t0 1_700_000_000_000_000_000
  @step 500_000
  @golden_seed 0x4E41_4E4F_4352_4B01

  def golden_seed, do: @golden_seed

  @doc "One SplitMix64 step: `{output, new_state}`."
  def next(state) do
    s = band(state + 0x9E37_79B9_7F4A_7C15, @mask)
    z = band(bxor(s, s >>> 30) * 0xBF58_476D_1CE4_E5B9, @mask)
    z = band(bxor(z, z >>> 27) * 0x94D0_49BB_1331_11EB, @mask)
    {bxor(z, z >>> 31), s}
  end

  def once(x), do: elem(next(x), 0)

  @zero %{
    seq: 0, ts: 0, dom: 0, cat: 0, st: 0, lay: 0, pv: 0, sv: 0, crc: 0, rf: 0, di: 0, dr: 0,
    scratch: <<0::128>>, payload: <<0::512>>
  }

  def encode(r) do
    <<r.seq::little-64, r.ts::little-64, r.dom::little-32, r.cat::little-16, r.st::8, r.lay::8,
      r.pv::little-signed-64, r.sv::little-64, r.crc::little-32, r.rf::8, r.di::8, r.dr::little-16,
      r.scratch::binary-16, r.payload::binary-64>>
  end

  def decode(
        <<seq::little-64, ts::little-64, dom::little-32, cat::little-16, st::8, lay::8, pv::little-signed-64,
          sv::little-64, crc::little-32, rf::8, di::8, dr::little-16, scratch::binary-16, payload::binary-64>>
      ) do
    %{seq: seq, ts: ts, dom: dom, cat: cat, st: st, lay: lay, pv: pv, sv: sv, crc: crc, rf: rf, di: di, dr: dr,
      scratch: scratch, payload: payload}
  end

  @doc "CRC-32/ISO-HDLC over the 128 bytes with bytes 40..43 taken as zero."
  def crc(r) do
    <<a::binary-40, _::binary-4, b::binary-84>> = encode(%{r | crc: 0})
    :erlang.crc32([a, <<0::32>>, b])
  end

  defp seal(r, true), do: (r = %{r | rf: 1}; %{r | crc: crc(r)})
  defp seal(r, false), do: r

  defp control(st, seq, ts, crc?), do: seal(%{@zero | st: st, seq: seq, ts: ts}, crc?)

  def config(dist, barrier_every, record_count \\ 10_000) do
    %{seed: @golden_seed, record_count: record_count, slot_count: 3000, barrier_every: barrier_every,
      poison_every: 997, dist: dist, crc: true}
  end

  @doc "The record stream for `cfg` as a list of 128-byte binaries."
  def generate(cfg) do
    domains = domains(cfg)

    {recs, _rng, epoch, last_cp} =
      Enum.reduce(0..(cfg.record_count - 1), {[], cfg.seed, 0, false}, fn i, {acc, rng, epoch, _} ->
        if rem(i + 1, cfg.barrier_every) == 0 do
          {[encode(control(0xFF, epoch + 1, @t0 + i * @step, cfg.crc)) | acc], rng, epoch + 1, true}
        else
          {w0, rng} = next(rng)
          {w1, rng} = next(rng)
          {w2, rng} = next(rng)
          {w3, rng} = next(rng)
          ts = @t0 + i * @step + rem(w0, 250_000)
          ts = if rem(i, 997) == 500, do: ts - 120_000_000_000, else: ts
          dom = domain(domains, w1)

          pv =
            cond do
              rem(w2 >>> 32, 1000) == 0 -> 500_001 + rem(w2, 2_000_000)
              rem(w2 >>> 32, 200) == 1 -> -(rem(w2, 20_000) + 100)
              true -> rem(w2, 20_000) + 100
            end

          sv = if rem(w3, 500) == 0, do: w3 >>> 16, else: band(once(bxor(cfg.seed, dom)), 0xFFFF_FFFF)
          st = if cfg.poison_every > 0 and rem(i + 1, cfg.poison_every) == 0, do: 0xEE, else: 0x01

          payload =
            <<w0 >>> 32::little-64, band(w1 >>> 40, 0xFFFF_FFFF)::little-32, 840::little-16, 5, 1, 0::384>>

          r = %{@zero | seq: i + 1, ts: ts, dom: dom, cat: 5411 + rem(w2 >>> 48, 16), st: st, lay: 1, pv: pv,
                sv: sv, payload: payload}
          {[encode(seal(r, cfg.crc)) | acc], rng, epoch, false}
        end
      end)

    recs =
      if last_cp,
        do: recs,
        else: [encode(control(0xFF, epoch + 1, @t0 + cfg.record_count * @step, cfg.crc)) | recs]

    Enum.reverse([encode(control(0xFE, 0, 0, cfg.crc)) | recs])
  end

  defp domains(%{dist: :uniform, slot_count: n}), do: {:uniform, n}

  defp domains(%{dist: :zipf, slot_count: n, seed: seed}) do
    {cum, _} =
      Enum.map_reduce(0..(n - 1), 0, fn j, acc ->
        a = band(acc + div(1 <<< 40, j + 1), @mask)
        {a, a}
      end)

    perm0 = Map.new(0..(n - 1), &{&1, &1})

    {perm, _} =
      Enum.reduce((n - 1)..1//-1, {perm0, bxor(seed, 0x5A5A_5A5A_5A5A_5A5A)}, fn i, {p, rng} ->
        {r, rng} = next(rng)
        j = rem(r, i + 1)
        {%{p | i => p[j], j => p[i]}, rng}
      end)

    {:zipf, List.to_tuple(cum), perm}
  end

  defp domain({:uniform, n}, w1), do: rem(w1, n)

  defp domain({:zipf, cum, perm}, w1) do
    x = rem(w1, elem(cum, tuple_size(cum) - 1))
    perm[first_above(cum, x, 0, tuple_size(cum) - 1)]
  end

  # Smallest k in lo..hi with cum[k] > x (cum strictly increasing, cum[hi] > x).
  defp first_above(_cum, _x, lo, lo), do: lo

  defp first_above(cum, x, lo, hi) do
    mid = div(lo + hi, 2)
    if elem(cum, mid) > x, do: first_above(cum, x, lo, mid), else: first_above(cum, x, mid + 1, hi)
  end

  def g1, do: generate(config(:uniform, 2500))
  def g2, do: generate(config(:zipf, 2500))
  def k1, do: generate(config(:uniform, 1000))

  @doc "G1 with the bad records of conformance-design §5."
  def g3 do
    g = List.to_tuple(g1())
    m = fn g, i, f -> put_elem(g, i, encode((r = f.(decode(elem(g, i))); %{r | crc: crc(r)}))) end

    c = fn g, i, st, seq, f ->
      r = f.(%{@zero | st: st, seq: seq, ts: decode(elem(g, i)).ts, rf: 1})
      put_elem(g, i, encode(%{r | crc: crc(r)}))
    end

    raw = fn g, i, f -> put_elem(g, i, encode(f.(decode(elem(g, i))))) end

    g
    |> m.(100, &%{&1 | st: 0x00})
    |> m.(200, &%{&1 | st: 0x7F})
    |> m.(300, &%{&1 | st: 0x02})
    |> raw.(400, &%{&1 | crc: bxor(&1.crc, 0xFFFF_FFFF)})
    |> raw.(501, &%{&1 | st: 0xEE, di: 9, dom: 99_999, crc: bxor(&1.crc, 0xFFFF_FFFF)})
    |> m.(2600, &%{&1 | rf: 0x03})
    |> m.(2700, &%{&1 | di: 1})
    |> m.(2800, &%{&1 | dr: 1})
    |> m.(2900, &%{&1 | scratch: <<1, 0::120>>})
    |> m.(3000, &%{&1 | st: 0xEE, scratch: <<1, 0::120>>, dom: 99_999})
    |> m.(5100, &%{&1 | lay: 99})
    |> m.(5200, &%{&1 | lay: 2})
    |> m.(5300, &%{&1 | dom: 3000})
    |> m.(5400, &%{&1 | dom: 99_999})
    |> c.(5500, 0xFF, 2, & &1)
    |> c.(7600, 0xFF, 99, &%{&1 | dom: 1})
    |> c.(7700, 0xFC, 1, &%{&1 | payload: <<1, 0::504>>})
    |> m.(7800, &%{&1 | ts: 0})
    |> m.(7900, &%{&1 | scratch: <<0, 0, 0, 7, 0::96>>, dom: 99_999, ts: 0})
    |> Tuple.to_list()
  end

  def write_file(path, recs), do: File.write!(path, recs)
end
