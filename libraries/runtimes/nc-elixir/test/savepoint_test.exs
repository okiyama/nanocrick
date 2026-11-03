defmodule Nanocrick.SavepointTest do
  use ExUnit.Case, async: false
  import Bitwise
  alias Nanocrick.{Savepoint, State}
  alias Nanocrick.Savepoint.Store
  import Nanocrick.Test.Helpers

  defp hdr(e), do: %{epoch_id: e, ingress_record_offset: e, egress_record_offset: 0, dlq_record_offset: 0,
                     barrier_timestamp_ns: e}

  defp store(base, slots \\ 3000) do
    t = State.new(slots)
    {:ok, s, nil} = Store.open(base, slots, 1, t)
    {s, t}
  end

  # @spec NC-LIB-STATE-010, NC-LIB-STATE-011, NC-LIB-STATE-020, NC-LIB-STATE-023, NC-LIB-STATE-048
  test "commits alternate A, B, A; each file is the canonical image and validates" do
    d = tmpdir("ab")
    base = p(d, "sp")
    {s, t} = store(base)
    State.put_u64(State.slot(t, 5), 0, 77)
    {:ok, s} = Store.commit(s, t, hdr(1))
    assert File.read!(base <> ".a") == Savepoint.image(t, 1, hdr(1))
    refute File.exists?(base <> ".a.tmp")
    refute File.exists?(base <> ".b")
    s = Store.merge_barrier(s, [State.Dirty.new(3000)])
    {:ok, s} = Store.commit(s, t, hdr(2))
    assert File.read!(base <> ".b") == Savepoint.image(t, 1, hdr(2))
    bm = State.Dirty.new(3000)
    State.Dirty.mark(bm, 2000)
    State.put_u64(State.slot(t, 2000), 1, 9)
    s = Store.merge_barrier(s, [bm])
    {:ok, _s} = Store.commit(s, t, hdr(3))
    assert File.read!(base <> ".a") == Savepoint.image(t, 1, hdr(3))
    assert {:ok, %{epoch_id: 3}} = Savepoint.validate_bytes(File.read!(base <> ".a"))
    assert {:ok, %{epoch_id: 2}} = Savepoint.validate_bytes(File.read!(base <> ".b"))
    assert byte_size(File.read!(base <> ".a")) == 4096 + 192_512 + 4096
    assert Savepoint.file_size(3000) == 200_704
  end

  # @spec NC-LIB-STATE-031
  test "validation reports the first failing check in the normative order" do
    t = State.new(3000)
    good = Savepoint.image(t, 1, hdr(1))
    put = fn bin, off, bytes -> <<binary_part(bin, 0, off)::binary, bytes::binary,
                                  binary_part(bin, off + byte_size(bytes), byte_size(bin) - off - byte_size(bytes))::binary>> end
    recrc = fn bin -> <<h::binary-124, _::binary-4, rest::binary>> = bin; <<h::binary, :erlang.crc32(h)::little-32, rest::binary>> end
    assert {:ok, _} = Savepoint.validate_bytes(good)
    assert {:error, :too_short} = Savepoint.validate_bytes(binary_part(good, 0, 4095))
    assert {:error, :magic} = Savepoint.validate_bytes(put.(good, 0, "NCRKSVPX"))
    assert {:error, :layout_version} = Savepoint.validate_bytes(put.(good, 8, <<2, 0>>))
    assert {:error, :header_size} = Savepoint.validate_bytes(put.(good, 10, <<64, 0>>))
    assert {:error, :slot_size} = Savepoint.validate_bytes(put.(good, 12, <<32, 0>>))
    assert {:error, :chunk_size} = Savepoint.validate_bytes(put.(good, 16, <<0, 0, 2, 0>>))
    assert {:error, :slot_count} = Savepoint.validate_bytes(put.(good, 24, <<0::64>>))
    assert {:error, :chunk_count} = Savepoint.validate_bytes(put.(good, 20, <<4::little-32>>))
    assert {:error, :header_reserved} = Savepoint.validate_bytes(put.(good, 110, <<1>>))
    assert {:error, :header_padding} = Savepoint.validate_bytes(put.(good, 200, <<1>>))
    assert {:error, :header_crc} = Savepoint.validate_bytes(put.(good, 32, <<9>>))
    assert {:error, :file_size} = Savepoint.validate_bytes(good <> <<0::32768>>)
    assert {:error, :slot_tail_padding} = Savepoint.validate_bytes(put.(good, 4096 + 3000 * 64, <<1>>))
    trailer = 4096 + 192_512
    assert {:error, :trailer_tail_padding} = Savepoint.validate_bytes(put.(good, trailer + 96, <<1>>))
    assert {:error, {:leaf, 1}} = Savepoint.validate_bytes(put.(good, 4096 + 65_536, <<1>>))
    assert {:error, :root} = Savepoint.validate_bytes(recrc.(put.(good, 64, <<1>>)))
    # A slot_count of 2^32 + 1 fails before any size arithmetic.
    assert {:error, :slot_count} = Savepoint.validate_bytes(recrc.(put.(good, 24, <<(1 <<< 32) + 1::little-64>>)))
  end

  # @spec NC-LIB-STATE-030, NC-LIB-STATE-032, NC-LIB-STATE-033, NC-LIB-STATE-034, NC-LIB-STATE-035
  test "restore selects the valid file with the greatest epoch and checks its configuration" do
    d = tmpdir("restore")
    base = p(d, "sp")
    {s, t} = store(base)
    State.put_u64(State.slot(t, 1), 0, 5)
    {:ok, s} = Store.commit(s, t, hdr(1))
    State.put_u64(State.slot(t, 1), 0, 6)
    {:ok, _} = Store.commit(Store.merge_barrier(s, [State.Dirty.new(3000)]), t, hdr(2))
    File.write!(base <> ".a.tmp", "stale")
    t2 = State.new(3000)
    assert {:ok, s2, %{epoch_id: 2}} = Store.open(base, 3000, 1, t2)
    refute File.exists?(base <> ".a.tmp")
    assert State.get_u64(State.slot(t2, 1), 0) == 6
    assert s2.latest == :b and State.Dirty.full?(elem(s2.acc, 0), 47) and State.Dirty.empty?(elem(s2.acc, 1))
    assert {:error, %{code: "NC-E-SAVEPOINT-CONFIG", exit_code: 78}} = Store.open(base, 3001, 1, State.new(3001))
    assert {:error, %{code: "NC-E-SAVEPOINT-CONFIG"}} = Store.open(base, 3000, 2, State.new(3000))
    # Corrupt B: A (epoch 1) is selected.
    File.write!(base <> ".b", "garbage")
    assert {:ok, _, %{epoch_id: 1}} = Store.open(base, 3000, 1, State.new(3000))
    File.write!(base <> ".a", "garbage")
    assert {:error, %{code: "NC-E-SAVEPOINT-INVALID", exit_code: 65}} = Store.open(base, 3000, 1, State.new(3000))
    # Equal epochs.
    d = tmpdir("equal")
    base = p(d, "sp")
    {s, t} = store(base)
    {:ok, _} = Store.commit(s, t, hdr(1))
    File.cp!(base <> ".a", base <> ".b")
    assert {:error, %{code: "NC-E-INVARIANT", exit_code: 70}} = Store.open(base, 3000, 1, State.new(3000))
  end

  # @spec NC-LIB-STATE-021
  test "a whole-file rewrite truncates the existing target to its exact size first" do
    d = tmpdir("full")
    base = p(d, "sp")
    {s, t} = store(base)
    {:ok, s} = Store.commit(s, t, hdr(1))
    {:ok, _} = Store.commit(Store.merge_barrier(s, []), t, hdr(2))
    # Restart from B (epoch 2): A has unknown divergence and is rewritten in full.
    File.write!(base <> ".a", :binary.copy(<<0xAB>>, 300_000), [:append])
    t2 = State.new(3000)
    {:ok, s2, _} = Store.open(base, 3000, 1, t2)
    {:ok, _} = Store.commit(Store.merge_barrier(s2, []), t2, hdr(3))
    assert File.read!(base <> ".a") == Savepoint.image(t2, 1, hdr(3))
  end

  # @spec NC-LIB-STATE-038, NC-LIB-STATE-045, NC-LIB-STATE-046, NC-LIB-STATE-047
  test "export writes the latest valid file through F.tmp and guards the savepoint files" do
    d = tmpdir("export")
    base = p(d, "sp")
    {s, t} = store(base)
    {:ok, s} = Store.commit(s, t, hdr(1))
    {:ok, _} = Store.commit(Store.merge_barrier(s, []), t, hdr(2))
    before = {File.read!(base <> ".a"), File.read!(base <> ".b")}
    out = p(d, "export.bin")
    File.write!(out <> ".tmp", "stale")
    assert {:ok, %{epoch_id: 2}} = Savepoint.export(base, out)
    assert File.read!(out) == File.read!(base <> ".b")
    refute File.exists?(out <> ".tmp")
    assert before == {File.read!(base <> ".a"), File.read!(base <> ".b")}
    for f <- [".a", ".b", ".a.tmp", ".b.tmp"] do
      assert {:error, %{code: "NC-E-USAGE", exit_code: 64}} = Savepoint.export(base, base <> f)
    end
    assert {:error, %{code: "NC-E-USAGE"}} = Savepoint.export(base, p(d, "x/../sp.b"))
    # An F.tmp that does not validate after its write is deleted and F is left untouched.
    File.write!(out, "previous")
    corrupt = fn path, bytes -> File.write!(path, binary_part(bytes, 0, byte_size(bytes) - 4096)) end
    assert {:error, %{code: "NC-E-SAVEPOINT-INVALID", exit_code: 65}} = Savepoint.export(base, out, corrupt)
    assert File.read!(out) == "previous"
    refute File.exists?(out <> ".tmp")
    assert {:error, %{code: "NC-E-INPUT-MISSING", exit_code: 66}} = Savepoint.export(p(d, "none"), out)
  end

  # @spec NC-LIB-STATE-025, NC-LIB-STATE-023
  test "a creation commit writes target.tmp, fdatasyncs it, renames it, then fsyncs the directory" do
    case strace!() do
      strace ->
        d = tmpdir("strace")
        recs = Nanocrick.Test.Datagen.generate(Nanocrick.Test.Datagen.config(:uniform, 2500, 5000))
        File.write!(p(d, "in.bin"), recs)
        exe = Path.expand("../nc-elixir", __DIR__)
        assert File.exists?(exe), "build the escript first: mix escript.build"
        trace = p(d, "trace.txt")
        args = ["-f", "-y", "-o", trace, "-e", "trace=openat,write,writev,pwrite64,pwritev,fdatasync,fsync,rename,renameat,renameat2", exe] ++
                 run_args(d, "3")
        {_, 0} = System.cmd(strace, args, stderr_to_stdout: true)
        lines = File.read!(trace) |> String.split("\n")
        sp = p(d, "sp")

        for {f, epoch} <- [{sp <> ".a", 1}, {sp <> ".b", 2}] do
          tmp = f <> ".tmp"
          idx = fn pred -> Enum.find_index(lines, pred) end
          writes = Enum.with_index(lines) |> Enum.filter(fn {l, _} -> l =~ ~r/(write|writev|pwrite64|pwritev)\(\d+<#{Regex.escape(tmp)}>/ end)
          assert writes != [], "epoch #{epoch}: no write to #{tmp}"
          {_, last_write} = List.last(writes)
          sync = idx.(&(&1 =~ ~r/fdatasync\(\d+<#{Regex.escape(tmp)}>/))
          ren = idx.(&(&1 =~ "rename" and &1 =~ tmp))
          dsync = Enum.find_index(Enum.drop(lines, ren + 1), &(&1 =~ ~r/(^|\s)fsync\(\d+<#{Regex.escape(d)}>[) ]/))
          assert sync && last_write < sync and sync < ren, "epoch #{epoch}: fdatasync(tmp) between the last write and rename"
          assert dsync, "epoch #{epoch}: fsync of #{d} after the rename"
        end
    end
  end

  defp strace! do
    System.find_executable("strace") ||
      flunk("strace is not on PATH: the syscall-order tests need it (README, Build)")
  end

  defp escript! do
    exe = Path.expand("../nc-elixir", __DIR__)
    assert File.exists?(exe), "build the escript first: mix escript.build"
    exe
  end

  # Syscall lines of `exe args` traced with paths shown (-y).
  defp trace(d, exe, args) do
    out = p(d, "trace-#{System.unique_integer([:positive])}.txt")
    calls = "trace=openat,write,writev,pwrite64,pwritev,fdatasync,fsync,rename,renameat,renameat2"
    {_, 0} = System.cmd(strace!(), ["-f", "-y", "-o", out, "-e", calls, exe | args], stderr_to_stdout: true)
    File.read!(out) |> String.split("\n")
  end

  defp write_to?(line, path), do: line =~ ~r/(write|writev|pwrite64|pwritev)\(\d+<#{Regex.escape(path)}>/
  defp sync_of?(line, path), do: line =~ ~r/fdatasync\(\d+<#{Regex.escape(path)}>/

  # @spec NC-LIB-STATE-022
  test "egress and DLQ are fdatasynced before each savepoint write" do
    d = tmpdir("strace-sinks")
    File.write!(p(d, "in.bin"), Nanocrick.Test.Datagen.generate(Nanocrick.Test.Datagen.config(:uniform, 1000, 3000)))
    lines = trace(d, escript!(), run_args(d, "2,1"))
    indexed = Enum.with_index(lines)
    sp = p(d, "sp")

    # Epoch 1 creates sp.a and epoch 2 creates sp.b through .tmp; epoch 3 rewrites sp.a in place.
    for {target, nth} <- [{sp <> ".a.tmp", 0}, {sp <> ".b.tmp", 0}, {sp <> ".a", 0}] do
      {_, first} = indexed |> Enum.filter(fn {l, _} -> write_to?(l, target) end) |> Enum.at(nth)

      for sink <- [p(d, "out.bin"), p(d, "dlq.bin")] do
        before = Enum.take(lines, first)
        # The last write to the sink before the commit (-1: none in this run so far).
        lw =
          case before |> Enum.with_index() |> Enum.filter(fn {l, _} -> write_to?(l, sink) end) |> List.last() do
            nil -> -1
            {_, i} -> i
          end

        assert Enum.any?(Enum.slice(before, (lw + 1)..-1//1), &sync_of?(&1, sink)),
               "#{sink}: fdatasync after its last write and before the first write to #{target}"
      end
    end
  end

  # @spec NC-LIB-STATE-038, NC-LIB-STATE-025
  test "export writes F.tmp, fdatasyncs it, renames it to F, then fsyncs F's directory" do
    d = tmpdir("strace-export")
    base = p(d, "sp")
    {s, t} = store(base)
    {:ok, _} = Store.commit(s, t, hdr(1))
    out = p(d, "export.bin")
    tmp = out <> ".tmp"
    lines = trace(d, escript!(), ["savepoint", "export", base, "--out", out])
    idx = fn pred -> Enum.find_index(lines, pred) end
    writes = lines |> Enum.with_index() |> Enum.filter(fn {l, _} -> write_to?(l, tmp) end)
    assert writes != [], "no write to #{tmp}"
    {_, last_write} = List.last(writes)
    sync = idx.(&sync_of?(&1, tmp))
    ren = idx.(&(&1 =~ "rename" and &1 =~ tmp))
    assert sync && ren && last_write < sync and sync < ren, "fdatasync(F.tmp) between its last write and the rename"
    dsync = Enum.find_index(Enum.drop(lines, ren + 1), &(&1 =~ ~r/(^|\s)fsync\(\d+<#{Regex.escape(d)}>[) ]/))
    assert dsync, "fsync of #{d} after the rename"
    assert File.read!(out) == File.read!(base <> ".a")
  end

  # @spec NC-LIB-STATE-035
  test "the restored leaf cache holds copies, so the savepoint file binary is not kept alive" do
    d = tmpdir("leaf-copy")
    base = p(d, "sp")
    slots = 40_000
    {s, t} = store(base, slots)
    {:ok, _} = Store.commit(s, t, hdr(1))
    size = Savepoint.file_size(slots)

    # In a fresh process: restore, collect garbage, and list the off-heap binaries still referenced.
    {leaves, big} =
      Task.async(fn ->
        {:ok, s2, _} = Store.open(base, slots, 1, State.new(slots))
        :erlang.garbage_collect()
        {:binary, bins} = Process.info(self(), :binary)
        {elem(s2.leaves, 0), for({_, sz, _} <- bins, sz >= size, do: sz)}
      end)
      |> Task.await(60_000)

    assert tuple_size(leaves) == Savepoint.chunk_count(slots)
    assert big == [], "the store references a #{size}-byte binary after the restore"
    # Each cached leaf owns its 32 bytes rather than pointing into a larger binary.
    for l <- Tuple.to_list(leaves), do: assert(:binary.referenced_byte_size(l) == 32)
  end

  # @spec NC-LIB-STATE-004, NC-LIB-STATE-035, NC-LIB-RT-040
  test "the store's accumulators cover --slots 2^32 (2^26 pages)" do
    d = tmpdir("acc-2-32")
    n = 1 <<< 32
    # Fresh start: only the accumulators are sized by slot_count, so a one-slot table stands in.
    {us, {s, bm}} =
      :timer.tc(fn ->
        {:ok, s, nil} = Store.open(p(d, "sp"), n, 1, State.new(1))
        bm = State.Dirty.new(n)
        State.Dirty.mark(bm, n - 1)
        {Store.merge_barrier(s, [bm]), bm}
      end)

    for acc <- Tuple.to_list(s.acc), do: assert(State.Dirty.full?(acc, 1 <<< 26))
    assert State.Dirty.empty?(s.d) and State.Dirty.empty?(bm)
    assert us < 20_000_000, "#{us} us"
  end
end
