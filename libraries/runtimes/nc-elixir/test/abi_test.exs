defmodule Nanocrick.ABITest do
  use ExUnit.Case, async: true
  import Bitwise
  alias Nanocrick.{ABI, Wire}
  alias Nanocrick.Test.Helpers

  # abi-design §11: the fraud known-answer record.
  @kat_hex "010000000000000000002a36fe9c97172a000000231501013930000000000000" <>
             "efbeadde00000000e7bc863c0100000000000000000000000000000000000000" <>
             "0903000000000000090000004803050100000000000000000000000000000000" <>
             "0000000000000000000000000000000000000000000000000000000000000000"

  # @spec NC-LIB-ABI-011
  test "decode then encode reproduces any 128-byte record" do
    :rand.seed(:exsss, {1, 2, 3})
    fixed = [<<0::1024>>, :binary.copy(<<0xFF>>, 128), :binary.copy(<<0x80>>, 128), :binary.copy(<<0x55, 0xAA>>, 64)]
    random = for _ <- 1..20_000, do: :crypto.strong_rand_bytes(128)
    # Sign-boundary values in every signed field.
    signed = for v <- [0x8000_0000_0000_0000, 0x7FFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFF] do
      <<0::192, v::little-64, 0::768>>
    end

    for bin <- fixed ++ random ++ signed do
      assert ABI.encode_wire(ABI.decode_wire(bin)) == bin
    end
  end

  # @spec NC-LIB-ABI-011, NC-LIB-ABI-012, NC-LIB-ABI-013
  test "the fraud known-answer record decodes to its fields and carries CRC 0x3c86bce7" do
    bin = Base.decode16!(@kat_hex, case: :lower)
    w = ABI.decode_wire(bin)
    assert %Wire{sequence_id: 1, timestamp_ns: 1_700_000_000_000_000_000, domain_id: 42, category_code: 5411,
             status_flag: 1, layout_id: 1, primary_value: 12_345, secondary_value: 0xDEADBEEF,
             record_flags: 1, record_crc32: 0x3C86BCE7} = w
    assert <<777::little-64, 9::little-32, 840::little-16, 5, 1, 0::384>> = w.payload
    assert ABI.record_crc32(bin) == 0x3C86BCE7
    assert ABI.encode_wire(w) == bin
  end

  # @spec NC-LIB-ABI-061
  test "NC_DLQ_OP_HOST is 0xFF and every NCCONST level-78 numeric constant matches the binding" do
    assert ABI.dlq_op_host() == 0xFF
    consts = ABI.constants()

    for line <- File.read!(Helpers.repo("libraries/abi/copybooks/NCCONST.cpy")) |> String.split("\n"),
        [_, name, val] <- [Regex.run(~r/^\s+78\s+(\S+)\s+VALUE\s+(\d+)\./, line)] do
      assert Map.fetch!(consts, name) == String.to_integer(val), name
    end

    assert consts["NC-DLQ-OP-HOST"] == 0xFF
  end

  # @spec NC-LIB-ABI-009
  test "the binding's layout table has one row per fields.txt line, in order" do
    fields = File.read!(Helpers.repo("libraries/conformance/layout/fields.txt")) |> String.split("\n", trim: true)
    rows = ABI.listing(fields)
    assert {:ok, lines} = rows
    assert length(lines) == length(fields)

    for {line, f} <- Enum.zip(lines, fields) do
      [rec, name | _] = String.split(f)
      assert [^rec, ^name, _off, _size] = String.split(line)
    end

    assert {:error, "NC-X NO-SUCH-FIELD"} = ABI.listing(["NC-X NO-SUCH-FIELD t x"])
  end

  # @spec NC-LIB-ABI-009, NC-LIB-ABI-001, NC-LIB-ABI-006
  test "every WireRecord row's declared offset and width is where the encoder puts that field" do
    plain = %{
      "WR-SEQUENCE-ID" => :sequence_id, "WR-TIMESTAMP-NS" => :timestamp_ns, "WR-DOMAIN-ID" => :domain_id,
      "WR-CATEGORY-CODE" => :category_code, "WR-STATUS-FLAG" => :status_flag, "WR-LAYOUT-ID" => :layout_id,
      "WR-SECONDARY-VALUE" => :secondary_value, "WR-RECORD-CRC32" => :record_crc32,
      "WR-RECORD-FLAGS" => :record_flags, "WR-DLQ-OP-INDEX" => :dlq_op_index, "WR-DLQ-REASON" => :dlq_reason
    }

    rows = for {"NC-WIRE-RECORD", f, off, size} <- ABI.layout_rows(), into: %{}, do: {f, {off, size}}

    for {name, key} <- plain do
      {off, size} = rows[name]
      max = (1 <<< (8 * size)) - 1
      bin = ABI.encode_wire(Map.put(%Wire{}, key, max))
      assert binary_part(bin, off, size) == :binary.copy(<<0xFF>>, size), name
      assert bin |> :binary.bin_to_list() |> Enum.count(&(&1 != 0)) == size, name
    end

    {off, 8} = rows["WR-PRIMARY-VALUE"]
    assert binary_part(ABI.encode_wire(%Wire{primary_value: -1}), off, 8) == <<-1::64>>
    assert {48, 16} = rows["WR-OP-SCRATCH"]
    assert {64, 64} = rows["WR-PAYLOAD"]
    assert {"NC-WIRE-RECORD", "@SIZE", 0, 128} in ABI.layout_rows()
    assert byte_size(ABI.encode_wire(%Wire{})) == 128
  end

  # @spec NC-LIB-ABI-009
  test "the Elixir layout dumper prints the listing and exits 0" do
    script = Helpers.repo("libraries/conformance/layout/dumpers/elixir.sh")
    fields = Helpers.repo("libraries/conformance/layout/fields.txt")
    {out, code} = System.cmd(script, [fields], stderr_to_stdout: true)
    assert code == 0, out
    {:ok, want} = ABI.listing(File.read!(fields) |> String.split("\n", trim: true))
    assert String.split(out, "\n", trim: true) == want
  end
end
