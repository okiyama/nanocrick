defmodule Nanocrick.ABI do
  @moduledoc """
  The Elixir binding of `libraries/abi/copybooks/NC*.cpy` (abi-design §10): the `NCCONST.cpy`
  constants, the `fields.txt` field offset/width table as data, one decode and encode function per
  record type over little-endian binary patterns, and CRC-32/ISO-HDLC through `:erlang.crc32/1`.

  This module depends at compile time only on `Nanocrick.Wire`, so the layout dumper
  (`libraries/conformance/layout/dumpers/elixir.sh`) can load the two files without building the
  project.
  """
  import Bitwise
  alias Nanocrick.Wire

  # ------------------------------------------------------------------ NCCONST.cpy

  @constants %{
    "NC-ABI-VERSION" => 1,
    "NC-WIRE-RECORD-SIZE" => 128,
    "NC-STATE-SLOT-SIZE" => 64,
    "NC-SVPT-HEADER-SIZE" => 128,
    "NC-SVPT-HEADER-PAGE" => 4096,
    "NC-SVPT-CHUNK-SIZE" => 65_536,
    "NC-SVPT-SLOTS-PER-CHUNK" => 1024,
    "NC-SVPT-HASH-SIZE" => 32,
    "NC-AUDIO-EVENT-SIZE" => 32,
    "NC-RING-HEADER-SIZE" => 384,
    "NC-RING-DATA-OFFSET" => 4096,
    "NC-SAVEPOINT-MAGIC" => "NCRKSVPT",
    "NC-RING-MAGIC" => "NCRKRING",
    "NC-RECFLAG-CRC-PRESENT" => 1,
    "NC-DLQ-NONE" => 0,
    "NC-DLQ-POISON-MARKED" => 1,
    "NC-DLQ-UNKNOWN-STATUS" => 2,
    "NC-DLQ-UNEXPECTED-STATUS" => 3,
    "NC-DLQ-CRC-MISMATCH" => 4,
    "NC-DLQ-RESERVED-NONZERO" => 5,
    "NC-DLQ-UNKNOWN-LAYOUT" => 6,
    "NC-DLQ-LAYOUT-MISMATCH" => 7,
    "NC-DLQ-DOMAIN-OUT-OF-RANGE" => 8,
    "NC-DLQ-BARRIER-REGRESSION" => 9,
    "NC-DLQ-MALFORMED-CONTROL" => 10,
    "NC-DLQ-OPERATOR-REJECT" => 11,
    "NC-DLQ-OPERATOR-TRAP" => 12,
    "NC-DLQ-OPERATOR-PROTOCOL" => 13,
    "NC-DLQ-KEYDIR-FULL" => 14,
    "NC-DLQ-OP-HOST" => 255,
    "NC-VERDICT-PASS" => 0,
    "NC-VERDICT-EMIT" => 1,
    "NC-VERDICT-DROP" => 2,
    "NC-VERDICT-REJECT" => 3,
    "NC-PROFILE-ACCOUNT" => 1,
    "NC-PROFILE-ENTITY" => 2,
    "NC-PROFILE-ACCOUNT-WINDOWED" => 3
  }

  @doc "The `NCCONST.cpy` level-78 constants by copybook name."
  def constants, do: @constants

  def abi_version, do: 1
  def savepoint_layout_version, do: 1
  def savepoint_magic, do: "NCRKSVPT"

  @doc "`NC_DLQ_OP_HOST`: the `dlq_op_index` of records dead-lettered by host validation."
  # @spec NC-LIB-ABI-061
  def dlq_op_host, do: 0xFF

  def recflag_crc_present, do: 0x01

  # Status codes (abi-design §4).
  def status_invalid, do: 0x00
  def status_normal, do: 0x01
  def status_alert, do: 0x02
  def status_poison, do: 0xEE
  def status_tick, do: 0xFC
  def status_end_of_stream, do: 0xFE
  def status_checkpoint, do: 0xFF

  # Layouts (abi-design §7) and profiles (§8).
  def layout_control, do: 0
  def layout_fraud_auth, do: 1
  def layout_lob_order, do: 2
  def layout_ecs_command, do: 3
  def layout_clearing_auth, do: 4
  def layout_clearing_settle, do: 5
  def profile_account, do: 1
  def profile_entity, do: 2
  def profile_account_windowed, do: 3
  def profile_tubulin_dimer, do: 4

  @dlq %{
    poison_marked: 1,
    unknown_status: 2,
    unexpected_status: 3,
    crc_mismatch: 4,
    reserved_nonzero: 5,
    unknown_layout: 6,
    layout_mismatch: 7,
    domain_out_of_range: 8,
    barrier_regression: 9,
    malformed_control: 10,
    operator_reject: 11,
    operator_trap: 12,
    operator_protocol: 13,
    keydir_full: 14
  }

  @doc "The DLQ reason code (abi-design §6) of `name`, e.g. `dlq_reason(:crc_mismatch) == 4`."
  def dlq_reason(name), do: Map.fetch!(@dlq, name)

  # Algebra flags (abi-design §9).
  def alg_associative, do: 0x01
  def alg_commutative, do: 0x02
  def alg_sticky_only, do: 0x04

  # ------------------------------------------------------------------ fields.txt rows

  @layout_rows [
    {"NC-WIRE-RECORD", "WR-SEQUENCE-ID", 0, 8},
    {"NC-WIRE-RECORD", "WR-TIMESTAMP-NS", 8, 8},
    {"NC-WIRE-RECORD", "WR-DOMAIN-ID", 16, 4},
    {"NC-WIRE-RECORD", "WR-CATEGORY-CODE", 20, 2},
    {"NC-WIRE-RECORD", "WR-STATUS-FLAG", 22, 1},
    {"NC-WIRE-RECORD", "WR-LAYOUT-ID", 23, 1},
    {"NC-WIRE-RECORD", "WR-PRIMARY-VALUE", 24, 8},
    {"NC-WIRE-RECORD", "WR-SECONDARY-VALUE", 32, 8},
    {"NC-WIRE-RECORD", "WR-PRIMARY-A", 24, 4},
    {"NC-WIRE-RECORD", "WR-PRIMARY-B", 28, 4},
    {"NC-WIRE-RECORD", "WR-SECONDARY-C", 32, 4},
    {"NC-WIRE-RECORD", "WR-SECONDARY-D", 36, 4},
    {"NC-WIRE-RECORD", "WR-RECORD-CRC32", 40, 4},
    {"NC-WIRE-RECORD", "WR-RECORD-FLAGS", 44, 1},
    {"NC-WIRE-RECORD", "WR-DLQ-OP-INDEX", 45, 1},
    {"NC-WIRE-RECORD", "WR-DLQ-REASON", 46, 2},
    {"NC-WIRE-RECORD", "WR-OP-SCRATCH", 48, 16},
    {"NC-WIRE-RECORD", "WR-OP-SCRATCH-BYTE", 48, 1},
    {"NC-WIRE-RECORD", "WR-PAYLOAD", 64, 64},
    {"NC-WIRE-RECORD", "WRF-MERCHANT-ID", 64, 8},
    {"NC-WIRE-RECORD", "WRF-TERMINAL-ID", 72, 4},
    {"NC-WIRE-RECORD", "WRF-CURRENCY-NUMERIC", 76, 2},
    {"NC-WIRE-RECORD", "WRF-ENTRY-MODE", 78, 1},
    {"NC-WIRE-RECORD", "WRF-CARD-PRESENT", 79, 1},
    {"NC-WIRE-RECORD", "WRL-ORDER-ID", 64, 8},
    {"NC-WIRE-RECORD", "WRL-ORIG-ORDER-ID", 72, 8},
    {"NC-WIRE-RECORD", "WRL-TRADER-ID", 80, 4},
    {"NC-WIRE-RECORD", "WRL-SIDE", 84, 1},
    {"NC-WIRE-RECORD", "WRL-TIME-IN-FORCE", 85, 1},
    {"NC-WIRE-RECORD", "WRL-ORDER-TYPE", 86, 1},
    {"NC-WIRE-RECORD", "WRL-EXEC-QTY", 88, 8},
    {"NC-WIRE-RECORD", "WRL-EXEC-PRICE-TICKS", 96, 8},
    {"NC-WIRE-RECORD", "WRE-TARGET-TICK", 64, 8},
    {"NC-WIRE-RECORD", "WRE-PLAYER-ID", 72, 4},
    {"NC-WIRE-RECORD", "WRE-TARGET-ENTITY", 76, 4},
    {"NC-WIRE-RECORD", "WRE-AMOUNT", 80, 4},
    {"NC-WIRE-RECORD", "WRE-ENTITY-TYPE", 84, 2},
    {"NC-WIRE-RECORD", "WRE-ANIM-STATE", 86, 2},
    {"NC-WIRE-RECORD", "WRE-POS-Z-UM", 88, 4},
    {"NC-WIRE-RECORD", "WRE-VEL-Z-MM-S", 92, 4},
    {"NC-WIRE-RECORD", "WRC-AUTH-SEQUENCE-ID", 64, 8},
    {"NC-WIRE-RECORD", "WRC-WINDOW-ID", 72, 4},
    {"NC-WIRE-RECORD", "WRC-CURRENCY-NUMERIC", 76, 2},
    {"NC-STATE-SLOT", "SSA-TOTAL-SPEND-CENTS", 0, 8},
    {"NC-STATE-SLOT", "SSA-TX-COUNT", 8, 8},
    {"NC-STATE-SLOT", "SSA-LAST-TIMESTAMP-NS", 16, 8},
    {"NC-STATE-SLOT", "SSA-LAST-GEO-HASH", 24, 8},
    {"NC-STATE-SLOT", "SSA-RISK-SPEND", 32, 1},
    {"NC-STATE-SLOT", "SSA-RISK-VELOCITY", 33, 1},
    {"NC-STATE-SLOT", "SSA-RISK-GEO", 34, 1},
    {"NC-STATE-SLOT", "SSE-POS-X-UM", 0, 4},
    {"NC-STATE-SLOT", "SSE-POS-Y-UM", 4, 4},
    {"NC-STATE-SLOT", "SSE-VEL-X-MM-S", 8, 4},
    {"NC-STATE-SLOT", "SSE-VEL-Y-MM-S", 12, 4},
    {"NC-STATE-SLOT", "SSE-ROTATION-MRAD", 16, 4},
    {"NC-STATE-SLOT", "SSE-HEALTH", 20, 4},
    {"NC-STATE-SLOT", "SSE-ENTITY-TYPE", 24, 2},
    {"NC-STATE-SLOT", "SSE-ANIM-STATE", 26, 2},
    {"NC-STATE-SLOT", "SSE-STATE-FLAGS", 28, 4},
    {"NC-STATE-SLOT", "SSE-OWNER-PLAYER-ID", 32, 4},
    {"NC-STATE-SLOT", "SSE-LAST-ABILITY-TICK", 36, 4},
    {"NC-STATE-SLOT", "SSE-POS-Z-UM", 40, 4},
    {"NC-STATE-SLOT", "SSE-VEL-Z-MM-S", 44, 4},
    {"NC-STATE-SLOT", "SSAW-TOTAL-SPEND-CENTS", 0, 8},
    {"NC-STATE-SLOT", "SSAW-TX-COUNT", 8, 8},
    {"NC-STATE-SLOT", "SSAW-LAST-TIMESTAMP-NS", 16, 8},
    {"NC-STATE-SLOT", "SSAW-LAST-GEO-HASH", 24, 8},
    {"NC-STATE-SLOT", "SSAW-RISK-SPEND", 32, 1},
    {"NC-STATE-SLOT", "SSAW-RISK-VELOCITY", 33, 1},
    {"NC-STATE-SLOT", "SSAW-RISK-GEO", 34, 1},
    {"NC-STATE-SLOT", "SSAW-WINDOW-HEAD", 35, 2},
    {"NC-STATE-SLOT", "SSAW-WINDOW-BUCKETS", 40, 24},
    {"NC-STATE-SLOT", "SST-DISORDER-SEED", 0, 8},
    {"NC-STATE-SLOT", "SST-FRAME-INDEX", 8, 4},
    {"NC-STATE-SLOT", "SST-SITE-PRESENT", 12, 8},
    {"NC-STATE-SLOT", "SST-DIMER-FLAGS", 20, 1},
    {"NC-SAVEPOINT-HEADER", "SH-MAGIC", 0, 8},
    {"NC-SAVEPOINT-HEADER", "SH-LAYOUT-VERSION", 8, 2},
    {"NC-SAVEPOINT-HEADER", "SH-HEADER-SIZE", 10, 2},
    {"NC-SAVEPOINT-HEADER", "SH-SLOT-SIZE", 12, 2},
    {"NC-SAVEPOINT-HEADER", "SH-PROFILE-ID", 14, 2},
    {"NC-SAVEPOINT-HEADER", "SH-CHUNK-SIZE", 16, 4},
    {"NC-SAVEPOINT-HEADER", "SH-CHUNK-COUNT", 20, 4},
    {"NC-SAVEPOINT-HEADER", "SH-SLOT-COUNT", 24, 8},
    {"NC-SAVEPOINT-HEADER", "SH-EPOCH-ID", 32, 8},
    {"NC-SAVEPOINT-HEADER", "SH-INGRESS-REC-OFFSET", 40, 8},
    {"NC-SAVEPOINT-HEADER", "SH-EGRESS-REC-OFFSET", 48, 8},
    {"NC-SAVEPOINT-HEADER", "SH-DLQ-REC-OFFSET", 56, 8},
    {"NC-SAVEPOINT-HEADER", "SH-STATE-ROOT", 64, 32},
    {"NC-SAVEPOINT-HEADER", "SH-BARRIER-TS-NS", 96, 8},
    {"NC-SAVEPOINT-HEADER", "SH-HEADER-CRC32", 124, 4},
    {"NC-SAVEPOINT-MERKLE-LEAF", "SM-CHUNK-HASH", 0, 32},
    {"NC-AUDIO-EVENT", "AE-TICK-ID", 0, 8},
    {"NC-AUDIO-EVENT", "AE-POS-X-MM", 8, 4},
    {"NC-AUDIO-EVENT", "AE-POS-Y-MM", 12, 4},
    {"NC-AUDIO-EVENT", "AE-SOUND-PATCH-ID", 16, 2},
    {"NC-AUDIO-EVENT", "AE-PITCH-CENTS", 18, 2},
    {"NC-AUDIO-EVENT", "AE-GAIN-MILLI-DB", 20, 2},
    {"NC-AUDIO-EVENT", "AE-FLAGS", 22, 2},
    {"NC-AUDIO-EVENT", "AE-SOURCE-ENTITY-ID", 24, 4},
    {"NC-AUDIO-EVENT", "AE-POS-Z-MM", 28, 4},
    {"NC-RING-HEADER", "RH-MAGIC", 0, 8},
    {"NC-RING-HEADER", "RH-LAYOUT-VERSION", 8, 2},
    {"NC-RING-HEADER", "RH-RECORD-SIZE", 10, 2},
    {"NC-RING-HEADER", "RH-CAPACITY", 16, 8},
    {"NC-RING-HEADER", "RH-PRODUCER-CURSOR", 128, 8},
    {"NC-RING-HEADER", "RH-CONSUMER-CURSOR", 256, 8},
    {"NC-KEYDIR-ENTRY", "KD-EXTERNAL-KEY", 0, 8},
    {"NC-KEYDIR-ENTRY", "KD-SLOT-INDEX", 8, 4},
    {"NC-KEYDIR-ENTRY", "KD-STATE", 12, 4},
    {"NC-OP-INFO", "OI-ABI-VERSION", 0, 4},
    {"NC-OP-INFO", "OI-LAYOUT-ID", 4, 1},
    {"NC-OP-INFO", "OI-PROFILE-ID", 6, 2},
    {"NC-OP-INFO", "OI-OWNED-SLOT-BYTES", 8, 8},
    {"NC-OP-INFO", "OI-ALGEBRA-FLAGS", 16, 4},
    {"NC-OP-INFO", "OI-OWNED-SCRATCH", 20, 4},
    {"NC-OP-INFO", "OI-NAME", 24, 32},
    {"NC-OP-CTX", "OC-EPOCH-ID", 0, 8},
    {"NC-OP-CTX", "OC-OP-INDEX", 8, 4},
    {"NC-OP-CTX", "OC-OP-COUNT", 12, 4},
    {"NC-OP-CTX", "OC-ABI-VERSION", 16, 4},
    {"NC-WIRE-RECORD", "@SIZE", 0, 128},
    {"NC-STATE-SLOT", "@SIZE", 0, 64},
    {"NC-SAVEPOINT-HEADER", "@SIZE", 0, 128},
    {"NC-SAVEPOINT-MERKLE-LEAF", "@SIZE", 0, 32},
    {"NC-AUDIO-EVENT", "@SIZE", 0, 32},
    {"NC-RING-HEADER", "@SIZE", 0, 384},
    {"NC-KEYDIR-ENTRY", "@SIZE", 0, 16},
    {"NC-OP-INFO", "@SIZE", 0, 64},
    {"NC-OP-CTX", "@SIZE", 0, 24}
  ]

  @doc "Every `{record, field, offset, size}` row this binding declares (the `fields.txt` rows)."
  # @spec NC-LIB-ABI-009
  def layout_rows, do: @layout_rows

  @doc """
  The `<record> <field> <offset> <size>` listing for `fields.txt` lines, in their order, or
  `{:error, "<record> <field>"}` for the first line the binding has no row for.
  """
  # @spec NC-LIB-ABI-009, NC-LIB-CONF-001
  def listing(field_lines) do
    rows = Map.new(@layout_rows, fn {r, f, o, s} -> {{r, f}, {o, s}} end)

    field_lines
    |> Enum.reject(&(String.trim(&1) == ""))
    |> Enum.reduce_while({:ok, []}, fn line, {:ok, acc} ->
      [rec, field | _] = String.split(line)

      case rows do
        %{{^rec, ^field} => {off, size}} -> {:cont, {:ok, ["#{rec} #{field} #{off} #{size}" | acc]}}
        _ -> {:halt, {:error, "#{rec} #{field}"}}
      end
    end)
    |> case do
      {:ok, acc} -> {:ok, Enum.reverse(acc)}
      err -> err
    end
  end

  @doc "Prints the listing for the `fields.txt` at `path` (the layout dumper); exits 1 on a missing row."
  def dump_listing(path) do
    case listing(File.read!(path) |> String.split("\n")) do
      {:ok, lines} ->
        IO.write(Enum.map(lines, &[&1, ?\n]))

      {:error, row} ->
        IO.puts(:stderr, "no binding row for fields.txt line #{row}")
        System.halt(1)
    end
  end

  # ------------------------------------------------------------------ NC-WIRE-RECORD

  @doc "Decodes a 128-byte record."
  # @spec NC-LIB-ABI-011
  def decode_wire(
        <<seq::little-64, ts::little-64, dom::little-32, cat::little-16, st::8, lay::8, pv::little-signed-64,
          sv::little-64, crc::little-32, rf::8, di::8, dr::little-16, scratch::binary-16, payload::binary-64>>
      ) do
    %Wire{
      sequence_id: seq,
      timestamp_ns: ts,
      domain_id: dom,
      category_code: cat,
      status_flag: st,
      layout_id: lay,
      primary_value: pv,
      secondary_value: sv,
      record_crc32: crc,
      record_flags: rf,
      dlq_op_index: di,
      dlq_reason: dr,
      op_scratch: scratch,
      payload: payload
    }
  end

  @doc "Encodes a record to its 128 bytes."
  # @spec NC-LIB-ABI-011
  def encode_wire(%Wire{} = w) do
    <<w.sequence_id::little-64, w.timestamp_ns::little-64, w.domain_id::little-32, w.category_code::little-16,
      w.status_flag::8, w.layout_id::8, w.primary_value::little-signed-64, w.secondary_value::little-64,
      w.record_crc32::little-32, w.record_flags::8, w.dlq_op_index::8, w.dlq_reason::little-16,
      w.op_scratch::binary-16, w.payload::binary-64>>
  end

  @doc "CRC-32/ISO-HDLC (`zlib.crc32`) of iodata."
  # @spec NC-LIB-ABI-013
  def crc32(iodata), do: :erlang.crc32(iodata)

  @doc "`record_crc32` of a 128-byte record: CRC-32/ISO-HDLC with bytes 40..43 taken as zero."
  # @spec NC-LIB-ABI-012, NC-LIB-ABI-013
  def record_crc32(<<a::binary-40, _::binary-4, b::binary-84>>), do: :erlang.crc32([a, <<0::32>>, b])

  # ------------------------------------------------------------------ NC-SAVEPOINT-HEADER

  @doc "Encodes a savepoint header map (keys as in `NCSVPT.cpy`, `header_crc32` computed) to 128 bytes."
  def encode_header(h) do
    first =
      <<h.magic::binary-8, h.layout_version::little-16, h.header_size::little-16, h.slot_size::little-16,
        h.profile_id::little-16, h.chunk_size::little-32, h.chunk_count::little-32, h.slot_count::little-64,
        h.epoch_id::little-64, h.ingress_record_offset::little-64, h.egress_record_offset::little-64,
        h.dlq_record_offset::little-64, h.state_root::binary-32, h.barrier_timestamp_ns::little-64, 0::160>>

    <<first::binary, :erlang.crc32(first)::little-32>>
  end

  @doc "Decodes the first 128 bytes of a savepoint file into a header map."
  def decode_header(
        <<magic::binary-8, lv::little-16, hs::little-16, ss::little-16, prof::little-16, cs::little-32,
          cc::little-32, sc::little-64, ep::little-64, ing::little-64, egr::little-64, dlq::little-64,
          root::binary-32, bts::little-64, reserved::binary-20, crc::little-32, _::binary>>
      ) do
    %{
      magic: magic,
      layout_version: lv,
      header_size: hs,
      slot_size: ss,
      profile_id: prof,
      chunk_size: cs,
      chunk_count: cc,
      slot_count: sc,
      epoch_id: ep,
      ingress_record_offset: ing,
      egress_record_offset: egr,
      dlq_record_offset: dlq,
      state_root: root,
      barrier_timestamp_ns: bts,
      reserved: reserved,
      header_crc32: crc
    }
  end

  # ------------------------------------------------------------------ NC-OP-INFO / NC-OP-CTX

  @doc "The 64-byte `NC-OP-INFO` form of a `Nanocrick.OpInfo`."
  def encode_op_info(info) do
    name = binary_part(info.name, 0, min(byte_size(info.name), 31))

    <<info.abi_version::little-32, info.layout_id::8, 0::8, info.profile_id::little-16,
      info.owned_slot_bytes::little-64, info.algebra_flags::little-32, info.owned_scratch_bytes::little-32,
      name::binary, 0::size((32 - byte_size(name)) * 8), 0::64>>
  end

  @doc "The 24-byte `NC-OP-CTX` form of a `Nanocrick.OpCtx`."
  def encode_op_ctx(ctx) do
    <<ctx.epoch_id::little-64, ctx.op_index::little-32, ctx.op_count::little-32, ctx.abi_version::little-32, 0::32>>
  end

  @doc "Decodes a 64-byte `NC-OP-INFO`; `encode_op_info/1` of the result, with `pad` and `reserved`, is the input."
  def decode_op_info(
        <<abi::little-32, layout::8, pad::8, profile::little-16, owned_slot::little-64, alg::little-32,
          owned_scratch::little-32, name::binary-32, reserved::binary-8>>
      ) do
    %{abi_version: abi, layout_id: layout, pad: pad, profile_id: profile, owned_slot_bytes: owned_slot,
      algebra_flags: alg, owned_scratch_bytes: owned_scratch, name_bytes: name, reserved: reserved}
  end

  @doc "Encodes a decoded `NC-OP-INFO` map (with its raw `name_bytes`, `pad` and `reserved`)."
  def encode_op_info_raw(i) do
    <<i.abi_version::little-32, i.layout_id::8, i.pad::8, i.profile_id::little-16, i.owned_slot_bytes::little-64,
      i.algebra_flags::little-32, i.owned_scratch_bytes::little-32, i.name_bytes::binary-32, i.reserved::binary-8>>
  end

  @doc "Decodes a 24-byte `NC-OP-CTX`."
  def decode_op_ctx(<<epoch::little-64, k::little-32, n::little-32, abi::little-32, reserved::little-32>>),
    do: %{epoch_id: epoch, op_index: k, op_count: n, abi_version: abi, reserved: reserved}

  @doc "Encodes a decoded `NC-OP-CTX` map."
  def encode_op_ctx_raw(c),
    do: <<c.epoch_id::little-64, c.op_index::little-32, c.op_count::little-32, c.abi_version::little-32, c.reserved::little-32>>

  @doc "Decodes a 64-byte `NC-STATE-SLOT` as profile 1 `ACCOUNT` (`SS-ACCOUNT`)."
  def decode_account(<<spend::little-signed-64, tx::little-64, ts::little-64, geo::little-64, flags::binary-3,
                       reserved0::binary-5, reserved::binary-24>>),
      do: %{total_spend_cents: spend, tx_count: tx, last_timestamp_ns: ts, last_geo_hash: geo, risk_flags: flags,
            reserved0: reserved0, reserved: reserved}

  def encode_account(a) do
    <<a.total_spend_cents::little-signed-64, a.tx_count::little-64, a.last_timestamp_ns::little-64,
      a.last_geo_hash::little-64, a.risk_flags::binary-3, a.reserved0::binary-5, a.reserved::binary-24>>
  end

  @doc "Decodes a 64-byte `NC-STATE-SLOT` as profile 2 `ENTITY` (`SS-ENTITY`)."
  def decode_entity(<<px::little-signed-32, py::little-signed-32, vx::little-signed-32, vy::little-signed-32,
                      rot::little-signed-32, hp::little-signed-32, et::little-16, as::little-16, sf::little-32,
                      owner::little-32, lat::little-32, pz::little-signed-32, vz::little-signed-32, reserved::binary-16>>),
      do: %{pos_x_um: px, pos_y_um: py, vel_x_mm_s: vx, vel_y_mm_s: vy, rotation_mrad: rot, health: hp, entity_type: et,
            anim_state: as, state_flags: sf, owner_player_id: owner, last_ability_tick: lat, pos_z_um: pz,
            vel_z_mm_s: vz, reserved: reserved}

  def encode_entity(e) do
    <<e.pos_x_um::little-signed-32, e.pos_y_um::little-signed-32, e.vel_x_mm_s::little-signed-32,
      e.vel_y_mm_s::little-signed-32, e.rotation_mrad::little-signed-32, e.health::little-signed-32,
      e.entity_type::little-16, e.anim_state::little-16, e.state_flags::little-32, e.owner_player_id::little-32,
      e.last_ability_tick::little-32, e.pos_z_um::little-signed-32, e.vel_z_mm_s::little-signed-32,
      e.reserved::binary-16>>
  end

  @doc "Decodes a 64-byte `NC-STATE-SLOT` as profile 3 `ACCOUNT_WINDOWED` (`window_head` u16 at the odd offset 35)."
  def decode_account_windowed(<<spend::little-signed-64, tx::little-64, ts::little-64, geo::little-64, flags::binary-3,
                                head::little-16, reserved0::binary-3, buckets::binary-24>>),
      do: %{total_spend_cents: spend, tx_count: tx, last_timestamp_ns: ts, last_geo_hash: geo, risk_flags: flags,
            window_head: head, reserved0: reserved0, window_buckets: for(<<b::little-16 <- buckets>>, do: b)}

  def encode_account_windowed(a) do
    <<a.total_spend_cents::little-signed-64, a.tx_count::little-64, a.last_timestamp_ns::little-64,
      a.last_geo_hash::little-64, a.risk_flags::binary-3, a.window_head::little-16, a.reserved0::binary-3,
      (for b <- a.window_buckets, into: <<>>, do: <<b::little-16>>)::binary-24>>
  end

  @doc "Decodes a 64-byte `NC-STATE-SLOT` as profile 4 `TUBULIN_DIMER`."
  def decode_tubulin_dimer(<<seed::little-64, frame::little-32, sites::binary-8, flags::8, reserved::binary-43>>),
    do: %{disorder_seed: seed, frame_index: frame, site_present: sites, dimer_flags: flags, reserved: reserved}

  def encode_tubulin_dimer(t),
    do: <<t.disorder_seed::little-64, t.frame_index::little-32, t.site_present::binary-8, t.dimer_flags::8, t.reserved::binary-43>>

  @doc "Decodes a 32-byte `NC-SAVEPOINT-MERKLE-LEAF`."
  def decode_merkle_leaf(<<hash::binary-32>>), do: %{chunk_hash: hash}
  def encode_merkle_leaf(%{chunk_hash: <<_::binary-32>> = hash}), do: hash

  @doc "Decodes a 32-byte `NC-AUDIO-EVENT`."
  def decode_audio_event(<<tick::little-64, px::little-signed-32, py::little-signed-32, patch::little-16,
                           pitch::little-signed-16, gain::little-signed-16, flags::little-16, src::little-32,
                           pz::little-signed-32>>),
      do: %{tick_id: tick, pos_x_mm: px, pos_y_mm: py, sound_patch_id: patch, pitch_offset_cents: pitch,
            gain_milli_db: gain, flags: flags, source_entity_id: src, pos_z_mm: pz}

  def encode_audio_event(e) do
    <<e.tick_id::little-64, e.pos_x_mm::little-signed-32, e.pos_y_mm::little-signed-32, e.sound_patch_id::little-16,
      e.pitch_offset_cents::little-signed-16, e.gain_milli_db::little-signed-16, e.flags::little-16,
      e.source_entity_id::little-32, e.pos_z_mm::little-signed-32>>
  end

  @doc "Decodes a 384-byte `NC-RING-HEADER` (producer cursor at 128, consumer cursor at 256)."
  def decode_ring_header(<<magic::binary-8, lv::little-16, rs::little-16, r0::binary-4, cap::little-64, r1::binary-104,
                           prod::little-64, pad_p::binary-120, cons::little-64, pad_c::binary-120>>),
      do: %{magic: magic, layout_version: lv, record_size: rs, reserved0: r0, capacity: cap, reserved1: r1,
            producer_cursor: prod, pad_producer: pad_p, consumer_cursor: cons, pad_consumer: pad_c}

  def encode_ring_header(h) do
    <<h.magic::binary-8, h.layout_version::little-16, h.record_size::little-16, h.reserved0::binary-4,
      h.capacity::little-64, h.reserved1::binary-104, h.producer_cursor::little-64, h.pad_producer::binary-120,
      h.consumer_cursor::little-64, h.pad_consumer::binary-120>>
  end

  @doc "Decodes a 16-byte `NC-KEYDIR-ENTRY` (draft)."
  def decode_keydir_entry(<<key::little-64, slot::little-32, state::little-32>>),
    do: %{external_key: key, slot_index: slot, state: state}

  def encode_keydir_entry(k), do: <<k.external_key::little-64, k.slot_index::little-32, k.state::little-32>>

  @doc "Decodes a full 128-byte `NC-SAVEPOINT-HEADER` and re-encodes it bit for bit (including a stored CRC)."
  def encode_header_raw(h) do
    <<h.magic::binary-8, h.layout_version::little-16, h.header_size::little-16, h.slot_size::little-16,
      h.profile_id::little-16, h.chunk_size::little-32, h.chunk_count::little-32, h.slot_count::little-64,
      h.epoch_id::little-64, h.ingress_record_offset::little-64, h.egress_record_offset::little-64,
      h.dlq_record_offset::little-64, h.state_root::binary-32, h.barrier_timestamp_ns::little-64,
      h.reserved::binary-20, h.header_crc32::little-32>>
  end

  @doc "Bit mask of record bytes (bit i = byte i of 128) outside the `op_scratch` bytes in `owned_scratch`."
  def rec_mask_outside_scratch(owned_scratch) do
    Enum.reduce(0..15, (1 <<< 128) - 1, fn k, m ->
      if band(owned_scratch >>> k, 1) == 1, do: band(m, bnot(1 <<< (48 + k))), else: m
    end)
  end
end
