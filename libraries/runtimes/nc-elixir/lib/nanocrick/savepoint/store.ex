defmodule Nanocrick.Savepoint.Store do
  @moduledoc """
  The A/B savepoint pair at base path `B` (`B.a`, `B.b`) with its dirty accumulators (state-design
  §3, §5, §6): `d` (pages dirty since the last commit) and `acc = {DA, DB}`, word-array bitmaps
  (`Nanocrick.State.Dirty`, one bit per 4 KiB page) updated in place, the Merkle leaf cache of each
  file, and the file holding the latest valid epoch.
  """
  import Bitwise
  alias Nanocrick.{Error, Fault, Savepoint, State}
  alias Nanocrick.State.Dirty

  @page 4096

  defstruct [:paths, :slot_count, :page_count, :profile_id, :d, acc: {nil, nil}, leaves: {nil, nil}, latest: nil]

  @doc """
  Startup for `run`: deletes stale `B.a.tmp` / `B.b.tmp`, validates `B.a` and `B.b`, selects the
  valid file with the greatest epoch, compares its `slot_count` and `profile_id` with the
  configuration and loads its slots into `table`. Returns `{:ok, store, header}` or
  `{:ok, store, nil}` for a fresh start (zeroed table, both accumulators full).
  """
  # @spec NC-LIB-STATE-030, NC-LIB-STATE-031, NC-LIB-STATE-032, NC-LIB-STATE-033, NC-LIB-STATE-034, NC-LIB-STATE-035
  def open(base, slot_count, profile_id, %State{} = table) do
    store = %__MODULE__{
      paths: {base <> ".a", base <> ".b"},
      slot_count: slot_count,
      page_count: State.page_count(slot_count),
      profile_id: profile_id,
      d: Dirty.new(slot_count),
      acc: {Dirty.all(slot_count), Dirty.all(slot_count)}
    }

    with :ok <- remove_stale_tmp(base),
         {:ok, scanned} <- Savepoint.scan(base),
         {:ok, selected} <- Savepoint.select(base, scanned) do
      case selected do
        nil ->
          State.zero(table)
          {:ok, store, nil}

        {which, h, bytes} ->
          restore(store, table, which, h, bytes)
      end
    end
  end

  defp remove_stale_tmp(base) do
    Enum.reduce_while([base <> ".a.tmp", base <> ".b.tmp"], :ok, fn tmp, :ok ->
      case File.rm(tmp) do
        :ok -> {:cont, :ok}
        {:error, :enoent} -> {:cont, :ok}
        {:error, r} -> {:halt, {:error, Error.io(tmp, r)}}
      end
    end)
  end

  defp restore(store, table, which, h, bytes) do
    cond do
      h.slot_count != store.slot_count or h.profile_id != store.profile_id ->
        {:error,
         Error.new(
           "NC-E-SAVEPOINT-CONFIG",
           "#{path(store, which)}: savepoint slot_count #{h.slot_count} profile #{h.profile_id} vs configured " <>
             "slot_count #{store.slot_count} profile #{store.profile_id}"
         )}

      table.slot_count != store.slot_count ->
        {:error, Error.new("NC-E-INVARIANT", "live table slot_count differs from the configuration")}

      true ->
        State.load(table, binary_part(bytes, @page, h.slot_count * 64))
        trailer = Savepoint.trailer_offset(h.slot_count)
        # Copies: a sub-binary of `bytes` would keep the whole savepoint file alive for the run.
        leaves = for i <- 0..(h.chunk_count - 1), do: :binary.copy(binary_part(bytes, trailer + i * 32, 32))
        Dirty.clear(elem(store.acc, idx(which)))
        store = %{store | leaves: put(store.leaves, which, List.to_tuple(leaves))}
        {:ok, %{store | latest: which}, h}
    end
  end

  @doc """
  Barrier merge: ORs every private bitmap into `D` and clears it, ORs `D` into `DA` and `DB`, and
  clears `D`, word by word in place.
  """
  # @spec NC-LIB-STATE-004
  def merge_barrier(%__MODULE__{d: d, acc: {a, b}} = s, bitmaps) do
    for bm <- bitmaps do
      Dirty.or_into(d, bm)
      Dirty.clear(bm)
    end

    Dirty.or_into(a, d)
    Dirty.or_into(b, d)
    Dirty.clear(d)
    s
  end

  @doc """
  Commits epoch `h.epoch_id` of `table` to the target (the file not holding the latest valid epoch,
  `B.a` when neither does): a creation commit through `target.tmp` when the target does not exist,
  otherwise an in-place commit of the pages dirty since the target's last commit.
  """
  # @spec NC-LIB-STATE-020, NC-LIB-STATE-021, NC-LIB-STATE-023, NC-LIB-STATE-025
  def commit(%__MODULE__{} = s, %State{} = table, h) do
    target = if s.latest == :a, do: :b, else: :a
    path = path(s, target)

    try do
      exists =
        case :file.read_link_info(path) do
          {:ok, _} -> true
          {:error, :enoent} -> false
          {:error, r} -> throw({:io, path, r})
        end

      leaves = if exists, do: commit_in_place(s, table, h, target, path), else: commit_create(s, table, h, path)
      Dirty.clear(elem(s.acc, idx(target)))
      {:ok, %{s | leaves: put(s.leaves, target, leaves), latest: target}}
    catch
      {:io, what, reason} -> {:error, Error.io(what, reason)}
    end
  end

  # Creation commit: full image to target.tmp, fdatasync, rename, fsync of the directory.
  defp commit_create(s, table, h, path) do
    n = s.slot_count
    slots = State.slot_region(table)
    leaves = List.to_tuple(Savepoint.merkle_leaves(slots))
    tmp = path <> ".tmp"
    fd = ok!(:file.open(tmp, [:raw, :write, :binary]), tmp)

    image = [
      Savepoint.header_page(s.profile_id, n, h, Savepoint.root(leaves)),
      slots,
      <<0::size((Savepoint.align4096(n * 64) - n * 64) * 8)>>,
      for(tp <- 0..(Savepoint.trailer_page_count(n) - 1), do: Savepoint.trailer_page(leaves, tp))
    ]

    ok!(:file.write(fd, image), tmp)
    Fault.point("tmp_written", h.epoch_id)
    ok!(:file.datasync(fd), tmp)
    Fault.point("tmp_synced", h.epoch_id)
    :file.close(fd)
    ok!(:file.rename(tmp, path), path)
    Fault.point("renamed", h.epoch_id)
    ok!(Savepoint.sync_dir(Path.dirname(path)), Path.dirname(path))
    Fault.point("dir_synced", h.epoch_id)
    leaves
  end

  # In-place commit: dirty slot pages, touched trailer pages, fdatasync, header page, fdatasync.
  defp commit_in_place(s, table, h, target, path) do
    n = s.slot_count
    pages = s.page_count
    acc = elem(s.acc, idx(target))
    cached = elem(s.leaves, idx(target))
    # Without a leaf cache the file's divergence from live state is unknown: rewrite it in full.
    full = cached == nil or Dirty.full?(acc, pages)
    fd = ok!(:file.open(path, [:raw, :read, :write, :binary]), path)

    if full do
      ok!(:file.position(fd, 0), path)
      ok!(:file.truncate(fd), path)
      ok!(:file.position(fd, Savepoint.file_size(n)), path)
      ok!(:file.truncate(fd), path)
    end

    leaves =
      if full,
        do: List.to_tuple(List.duplicate(<<0::256>>, Savepoint.chunk_count(n))),
        else: cached

    # The dirty pages in ascending order, streamed from the bitmap (every page on a full rewrite).
    each_dirty = fn acc0, fun -> if full, do: Enum.reduce(0..(pages - 1)//1, acc0, fun), else: Dirty.fold(acc, acc0, fun) end
    half = div(if(full, do: pages, else: Dirty.count(acc)) + 1, 2)
    if half == 0, do: Fault.point("payload_partial", h.epoch_id)

    {_written, touched} =
      each_dirty.({0, []}, fn p, {written, touched} ->
        ok!(:file.pwrite(fd, @page + p * @page, State.page(table, p)), path)
        written = written + 1
        if written == half, do: Fault.point("payload_partial", h.epoch_id)
        c = p >>> 4
        {written, if(match?([^c | _], touched), do: touched, else: [c | touched])}
      end)

    touched = Enum.reverse(touched)
    leaves = Enum.reduce(touched, leaves, fn c, l -> put_elem(l, c, Savepoint.merkle_leaf(State.chunk(table, c))) end)
    toff = Savepoint.trailer_offset(n)

    for tp <- touched |> Enum.map(&(&1 * 32 >>> 12)) |> Enum.dedup() do
      ok!(:file.pwrite(fd, toff + tp * @page, Savepoint.trailer_page(leaves, tp)), path)
    end

    ok!(:file.datasync(fd), path)
    ok!(:file.pwrite(fd, 0, Savepoint.header_page(s.profile_id, n, h, Savepoint.root(leaves))), path)
    Fault.point("header_written", h.epoch_id)
    ok!(:file.datasync(fd), path)
    Fault.point("synced", h.epoch_id)
    :file.close(fd)
    leaves
  end

  defp ok!(:ok, _what), do: :ok
  defp ok!({:ok, x}, _what), do: x
  defp ok!({:error, %Error{detail: d}}, what), do: throw({:io, what, d})
  defp ok!({:error, r}, what), do: throw({:io, what, r})

  defp idx(:a), do: 0
  defp idx(:b), do: 1
  defp put(pair, which, v), do: put_elem(pair, idx(which), v)
  defp path(s, which), do: elem(s.paths, idx(which))
end
