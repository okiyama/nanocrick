defmodule Nanocrick.StateTest do
  use ExUnit.Case, async: true
  import Bitwise
  alias Nanocrick.{Savepoint, State}

  # @spec NC-LIB-RT-031
  test "live state is an :atomics array of slot_count * 8 unsigned words" do
    t = State.new(3000)
    assert %{size: 24_000, min: 0, max: 0xFFFF_FFFF_FFFF_FFFF} = :atomics.info(t.ref)
    assert byte_size(State.slot_region(t)) == 3000 * 64
    assert State.slot_region(t) == <<0::size(3000 * 64 * 8)>>
  end

  # @spec NC-LIB-RT-030, NC-LIB-RT-031
  test "word puts mask to 64 bits and signed reads are two's complement" do
    t = State.new(2)
    s = State.slot(t, 1)
    State.put_i64(s, 0, -1)
    assert State.get_u64(s, 0) == 0xFFFF_FFFF_FFFF_FFFF
    assert State.get_i64(s, 0) == -1
    State.put_u64(s, 1, 0xFFFF_FFFF_FFFF_FFFF + 1)
    assert State.get_u64(s, 1) == 0
    State.put_i64(s, 2, 0x7FFF_FFFF_FFFF_FFFF + 1)
    assert State.get_i64(s, 2) == -0x8000_0000_0000_0000
    assert State.wrap_u64(-1) == 0xFFFF_FFFF_FFFF_FFFF
    assert State.wrap_i64(1 <<< 63) == -(1 <<< 63)
    # Slot 0 untouched; slot 1 little-endian bytes.
    assert State.read_slot(t, 0) == <<0::512>>
    assert <<0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0::64, 0::48, 0, 0x80, _::binary>> = State.read_slot(t, 1)
  end

  # @spec NC-LIB-RT-031
  test "set_flag is an idempotent sticky 0 -> 1 byte that never disturbs the word's other bytes" do
    t = State.new(1)
    s = State.slot(t, 0)
    State.set_flag(s, 34)
    State.set_flag(s, 34)
    State.set_flag(s, 32)
    assert State.get_byte(s, 32) == 1
    assert State.get_byte(s, 33) == 0
    assert State.get_byte(s, 34) == 1
    assert State.get_u64(s, 4) == 0x01_00_01
    # Concurrent owners of different bytes of one word.
    tasks = for b <- 32..34, do: Task.async(fn -> for _ <- 1..10_000, do: State.set_flag(s, b) end)
    Enum.each(tasks, &Task.await/1)
    assert State.get_u64(s, 4) == 0x01_01_01
  end

  # @spec NC-LIB-STATE-001, NC-LIB-STATE-049
  test "load copies a slot region and page binaries pad the tail page with zeros" do
    t = State.new(100)
    region = :crypto.strong_rand_bytes(100 * 64)
    State.load(t, region)
    assert State.slot_region(t) == region
    assert State.page(t, 0) == binary_part(region, 0, 4096)
    assert State.page(t, 1) == binary_part(region, 4096, 2304) <> <<0::size(1792 * 8)>>
    State.zero(t)
    assert State.slot_region(t) == <<0::size(6400 * 8)>>
  end

  # @spec NC-LIB-STATE-002, NC-LIB-STATE-003
  test "a private dirty bitmap marks page domain_id >>> 6 and keeps bits >= page_count zero" do
    bm = State.Dirty.new(3000)
    assert :atomics.info(bm).size == 1
    for d <- [0, 63, 64, 2999], do: State.Dirty.mark(bm, d)
    assert State.Dirty.pages(bm) == [0, 1, 46]
    all = State.Dirty.all(3000)
    assert :atomics.get(all, 1) == (1 <<< 47) - 1
    assert State.Dirty.full?(all, 47) and State.Dirty.count(all) == 47
    big = State.Dirty.new(64 * 64 * 2 + 1)
    State.Dirty.mark(big, 64 * 64 * 2)
    assert :atomics.info(big).size == 3
    assert State.Dirty.pages(big) == [128]
    refute State.Dirty.full?(big, 129)
  end

  # @spec NC-LIB-STATE-012, NC-LIB-STATE-013, NC-LIB-STATE-014, NC-LIB-STATE-015
  test "Merkle leaves, root and header CRC match the known-answer vectors" do
    zero3000 = <<0::size(3000 * 64 * 8)>>
    leaves = Savepoint.merkle_leaves(zero3000)
    assert length(leaves) == 3
    assert Base.encode16(Enum.at(leaves, 0), case: :lower) ==
             "3266304f31be278d06c3bd3eb9aa3e00c59bedec0a890de466568b0b90b0e01f"
    assert Base.encode16(Enum.at(leaves, 2), case: :lower) ==
             "4f06a201ddda7aed9c2514fe8df80be05872bfa1e4178175db2ef1b7163036a1"
    assert Base.encode16(Savepoint.root(leaves), case: :lower) ==
             "54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb"

    big = <<0::size(1_000_000 * 64 * 8)>>
    leaves = Savepoint.merkle_leaves(big)
    assert length(leaves) == 977
    root = Savepoint.root(leaves)
    assert Base.encode16(root, case: :lower) == "acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd"

    h =
      Savepoint.header(1, 1_000_000, %{epoch_id: 1, ingress_record_offset: 250_001, egress_record_offset: 0,
        dlq_record_offset: 0, barrier_timestamp_ns: 1_700_000_000_250_000_000}, root)
    assert byte_size(h) == 128
    assert <<_::binary-124, 0xC902D889::little-32>> = h
    assert Savepoint.file_size(1_000_000) == 64_036_864
  end

  # @spec NC-LIB-STATE-002, NC-LIB-STATE-004
  test "word-array bitmaps fold, merge and enumerate at page_count 2^23 in bounded time" do
    # 2^23 pages (2^29 slots): past the VM's bignum limit of about 2^22 bits; no slot table.
    pc = 1 <<< 23
    marks = [[0, 63, 64], [pc >>> 1, pc - 65], [pc - 1, 5]]

    {us, {da, db, d}} =
      :timer.tc(fn ->
        privates = for ps <- marks, do: (bm = State.Dirty.for_pages(pc); for(p <- ps, do: State.Dirty.mark(bm, p <<< 6)); bm)
        d = State.Dirty.for_pages(pc)
        # Barrier merge: OR every private bitmap into D and clear it, OR D into DA and DB, clear D.
        for bm <- privates, do: (State.Dirty.or_into(d, bm); State.Dirty.clear(bm); assert(State.Dirty.empty?(bm)))
        da = State.Dirty.for_pages(pc)
        db = State.Dirty.all_pages(pc)
        for acc <- [da, db], do: State.Dirty.or_into(acc, d)
        State.Dirty.clear(d)
        {da, db, d}
      end)

    want = marks |> List.flatten() |> Enum.sort()
    {us2, got} = :timer.tc(fn -> State.Dirty.pages(da) end)
    assert got == want
    assert State.Dirty.empty?(d) and State.Dirty.pages(d) == []
    assert State.Dirty.count(da) == length(want)
    assert State.Dirty.full?(db, pc) and State.Dirty.count(db) == pc
    refute State.Dirty.full?(da, pc)
    # Bits >= page_count stay zero: page_count 2^23 + 1 needs one more word, holding one bit.
    odd = State.Dirty.all_pages(pc + 1)
    assert :atomics.info(odd).size == (pc >>> 6) + 1 and :atomics.get(odd, (pc >>> 6) + 1) == 1
    assert us + us2 < 10_000_000, "merge #{us} us, pages #{us2} us"
  end
end
