defmodule Nanocrick.Savepoint do
  @moduledoc """
  A/B Merkle savepoints (state-design §4–7): the file format, the in-memory image, validation in the
  normative order, `verify`, `inspect`, `export`, and (in `Nanocrick.Savepoint.Store`) the A/B commit
  and restore protocols.
  """
  import Bitwise
  alias Nanocrick.{ABI, Error, State}

  @page 4096
  @chunk 65_536

  def align4096(n), do: div(n + @page - 1, @page) * @page

  @doc "`ceil(slot_count * 64 / 65536)`."
  # @spec NC-LIB-STATE-010
  def chunk_count(slot_count), do: div(slot_count * 64 + @chunk - 1, @chunk)

  @doc "`4096 + align4096(slot_count * 64) + align4096(chunk_count * 32)`."
  # @spec NC-LIB-STATE-010
  def file_size(slot_count), do: @page + align4096(slot_count * 64) + align4096(chunk_count(slot_count) * 32)

  @doc "Offset of the Merkle trailer."
  def trailer_offset(slot_count), do: @page + align4096(slot_count * 64)

  def trailer_page_count(slot_count), do: div(align4096(chunk_count(slot_count) * 32), @page)

  @doc "`SHA-256(0x00 || chunk)`."
  # @spec NC-LIB-STATE-012
  def merkle_leaf(chunk), do: :crypto.hash(:sha256, [<<0>>, chunk])

  @doc "The leaves of an unpadded slot region (`slot_count * 64` bytes); the last chunk is not padded."
  # @spec NC-LIB-STATE-012
  def merkle_leaves(slots) do
    n = div(byte_size(slots) + @chunk - 1, @chunk)
    for i <- 0..(n - 1)//1, do: merkle_leaf(binary_part(slots, i * @chunk, min(@chunk, byte_size(slots) - i * @chunk)))
  end

  @doc "`SHA-256(0x01 || leaf[0] || ... || leaf[n - 1])`."
  # @spec NC-LIB-STATE-013
  def root(leaves) when is_tuple(leaves), do: root(Tuple.to_list(leaves))
  def root(leaves), do: :crypto.hash(:sha256, [<<1>> | leaves])

  @doc """
  The 128-byte header for a commit: `h` holds `epoch_id`, `ingress_record_offset`,
  `egress_record_offset`, `dlq_record_offset` and `barrier_timestamp_ns`; `header_crc32` covers bytes
  0..123.
  """
  # @spec NC-LIB-STATE-014
  def header(profile_id, slot_count, h, root) do
    ABI.encode_header(%{
      magic: ABI.savepoint_magic(),
      layout_version: ABI.savepoint_layout_version(),
      header_size: 128,
      slot_size: 64,
      profile_id: profile_id,
      chunk_size: @chunk,
      chunk_count: chunk_count(slot_count),
      slot_count: slot_count,
      epoch_id: h.epoch_id,
      ingress_record_offset: h.ingress_record_offset,
      egress_record_offset: h.egress_record_offset,
      dlq_record_offset: h.dlq_record_offset,
      state_root: root,
      barrier_timestamp_ns: h.barrier_timestamp_ns
    })
  end

  @doc "The 4096-byte header page."
  def header_page(profile_id, slot_count, h, root),
    do: <<header(profile_id, slot_count, h, root)::binary, 0::size((@page - 128) * 8)>>

  @doc "Trailer page `tp` of `leaves` (a tuple), zero-padded."
  def trailer_page(leaves, tp) do
    lo = tp * 128
    hi = min(lo + 128, tuple_size(leaves))
    bytes = for i <- lo..(hi - 1)//1, into: <<>>, do: elem(leaves, i)
    <<bytes::binary, 0::size((@page - byte_size(bytes)) * 8)>>
  end

  @doc """
  The canonical savepoint image of `table`: header page, slot region, Merkle trailer and zero padding,
  exactly the bytes a creation commit writes for the same table, profile and header fields.
  """
  # @spec NC-LIB-STATE-048
  def image(%State{slot_count: n} = table, profile_id, h) do
    slots = State.slot_region(table)
    leaves = List.to_tuple(merkle_leaves(slots))

    IO.iodata_to_binary([
      header_page(profile_id, n, h, root(leaves)),
      slots,
      <<0::size((align4096(n * 64) - n * 64) * 8)>>,
      for(tp <- 0..(trailer_page_count(n) - 1)//1, do: trailer_page(leaves, tp))
    ])
  end

  defp zero?(bin), do: bin == <<0::size(byte_size(bin) * 8)>>

  @doc """
  Validates a whole savepoint file image (state-design §6 step 3): `{:ok, header}` or
  `{:error, reason}` naming the first failing check.
  """
  # @spec NC-LIB-STATE-011, NC-LIB-STATE-031
  def validate_bytes(file) when byte_size(file) < @page, do: {:error, :too_short}

  def validate_bytes(file) do
    h = ABI.decode_header(file)
    sc = h.slot_count

    cond do
      h.magic != ABI.savepoint_magic() -> {:error, :magic}
      h.layout_version != ABI.savepoint_layout_version() -> {:error, :layout_version}
      h.header_size != 128 -> {:error, :header_size}
      h.slot_size != 64 -> {:error, :slot_size}
      h.chunk_size != @chunk -> {:error, :chunk_size}
      sc == 0 or sc > 1 <<< 32 -> {:error, :slot_count}
      h.chunk_count != chunk_count(sc) -> {:error, :chunk_count}
      not zero?(h.reserved) -> {:error, :header_reserved}
      not zero?(binary_part(file, 128, @page - 128)) -> {:error, :header_padding}
      ABI.crc32(binary_part(file, 0, 124)) != h.header_crc32 -> {:error, :header_crc}
      byte_size(file) != file_size(sc) -> {:error, :file_size}
      not zero?(binary_part(file, @page + sc * 64, align4096(sc * 64) - sc * 64)) -> {:error, :slot_tail_padding}
      not zero?(trailer_tail(file, sc, h.chunk_count)) -> {:error, :trailer_tail_padding}
      true -> check_merkle(file, h)
    end
  end

  defp trailer_tail(file, sc, cc) do
    start = trailer_offset(sc) + cc * 32
    binary_part(file, start, byte_size(file) - start)
  end

  defp check_merkle(file, h) do
    sc = h.slot_count
    trailer = trailer_offset(sc)

    result =
      Enum.reduce_while(0..(h.chunk_count - 1)//1, [], fn i, acc ->
        len = min(@chunk, sc * 64 - i * @chunk)
        leaf = merkle_leaf(binary_part(file, @page + i * @chunk, len))

        if leaf == binary_part(file, trailer + i * 32, 32),
          do: {:cont, [leaf | acc]},
          else: {:halt, {:leaf, i}}
      end)

    case result do
      {:leaf, i} -> {:error, {:leaf, i}}
      leaves -> if root(Enum.reverse(leaves)) == h.state_root, do: {:ok, h}, else: {:error, :root}
    end
  end

  @doc "`savepoint verify FILE`: validation of one file; never writes."
  # @spec NC-LIB-STATE-031, NC-LIB-STATE-045
  def verify(path) do
    with {:ok, bytes} <- read_file(path) do
      case validate_bytes(bytes) do
        {:ok, h} -> {:ok, h}
        {:error, why} -> {:error, invalid(path, why)}
      end
    end
  end

  @doc "`savepoint inspect FILE`: the header as one JSON object; never writes."
  # @spec NC-LIB-STATE-045
  def inspect(path) do
    with {:ok, bytes} <- read_file(path) do
      if byte_size(bytes) < 128 do
        {:error, invalid(path, :too_short)}
      else
        h = ABI.decode_header(bytes)

        {:ok,
         ~s({"magic":"#{hex(h.magic)}","layout_version":#{h.layout_version},"header_size":#{h.header_size},) <>
           ~s("slot_size":#{h.slot_size},"profile_id":#{h.profile_id},"chunk_size":#{h.chunk_size},) <>
           ~s("chunk_count":#{h.chunk_count},"slot_count":#{h.slot_count},"epoch_id":#{h.epoch_id},) <>
           ~s("ingress_record_offset":#{h.ingress_record_offset},"egress_record_offset":#{h.egress_record_offset},) <>
           ~s("dlq_record_offset":#{h.dlq_record_offset},"state_root":"#{hex(h.state_root)}",) <>
           ~s("barrier_timestamp_ns":#{h.barrier_timestamp_ns},"header_crc32":#{h.header_crc32}})}
      end
    end
  end

  defp hex(b), do: Base.encode16(b, case: :lower)

  defp read_file(path) do
    case File.read(path) do
      {:ok, bytes} -> {:ok, bytes}
      {:error, :enoent} -> {:error, Error.new("NC-E-INPUT-MISSING", "#{path}: no such file")}
      {:error, r} -> {:error, Error.io(path, r)}
    end
  end

  defp invalid(path, why), do: Error.new("NC-E-SAVEPOINT-INVALID", "#{path}: #{Kernel.inspect(why)}")

  @doc """
  `savepoint export B --out F`: refuses an `F` that resolves to `B.a`, `B.b`, `B.a.tmp` or `B.b.tmp`
  (`NC-E-USAGE`), writes the selected valid file's bytes to `F.tmp` with `write` (default: create or
  truncate, write, `fdatasync`), validates what `F.tmp` holds, and only then renames it to `F` and
  fsyncs `F`'s directory. A failed validation deletes `F.tmp` and leaves `F` untouched.
  """
  # @spec NC-LIB-STATE-038, NC-LIB-STATE-045, NC-LIB-STATE-046, NC-LIB-STATE-047, NC-LIB-STATE-025
  def export(base, out, write \\ &write_synced/2) do
    target = resolve(out)

    if Enum.any?([".a", ".b", ".a.tmp", ".b.tmp"], &(resolve(base <> &1) == target)) do
      {:error, Error.new("NC-E-USAGE", "--out #{out} names a savepoint file of #{base}")}
    else
      with {:ok, scanned} <- scan(base),
           {:ok, selected} <- select(base, scanned) do
        case selected do
          nil -> {:error, Error.new("NC-E-INPUT-MISSING", "#{base}: neither .a nor .b exists")}
          {_which, _h, bytes} -> export_bytes(bytes, out, write)
        end
      end
    end
  end

  defp export_bytes(bytes, out, write) do
    tmp = out <> ".tmp"

    with :ok <- io(write.(tmp, bytes), tmp),
         {:ok, reread} <- io(File.read(tmp), tmp) do
      case validate_bytes(reread) do
        {:ok, h} ->
          with :ok <- io(:file.rename(tmp, out), out),
               :ok <- sync_dir(Path.dirname(out)) do
            {:ok, h}
          end

        {:error, why} ->
          File.rm(tmp)
          {:error, invalid(tmp, why)}
      end
    end
  end

  defp io(:ok, _what), do: :ok
  defp io({:ok, x}, _what), do: {:ok, x}
  defp io({:error, r}, what), do: {:error, Error.io(what, r)}

  @doc "Creates or truncates `path`, writes `bytes` and `fdatasync`s it."
  def write_synced(path, bytes) do
    with {:ok, fd} <- :file.open(path, [:raw, :write, :binary]) do
      result =
        with :ok <- :file.write(fd, bytes),
             do: :file.datasync(fd)

      :file.close(fd)
      result
    end
  end

  @doc """
  `fsync` of a directory: opens it with the `:directory` mode and calls `:file.sync/1`, which issues
  `fsync(2)` on the directory descriptor.
  """
  # @spec NC-LIB-STATE-025
  def sync_dir(dir) do
    dir = if dir == "", do: ".", else: dir

    case :file.open(dir, [:raw, :read, :directory]) do
      {:ok, fd} ->
        result = :file.sync(fd)
        :file.close(fd)
        if result == :ok, do: :ok, else: {:error, Error.io(dir, elem(result, 1))}

      {:error, r} ->
        {:error, Error.io(dir, r)}
    end
  end

  # ------------------------------------------------------------------ restore helpers

  @doc false
  # Reads and validates B.a and B.b: {:ok, [{exists?, nil | {:ok, header, bytes} | {:error, why}}, ...]}.
  def scan(base) do
    Enum.reduce_while([base <> ".a", base <> ".b"], {:ok, []}, fn path, {:ok, acc} ->
      case File.read(path) do
        {:ok, bytes} ->
          v =
            case validate_bytes(bytes) do
              {:ok, h} -> {:ok, h, bytes}
              {:error, why} -> {:error, why}
            end

          {:cont, {:ok, acc ++ [{true, v}]}}

        {:error, :enoent} ->
          {:cont, {:ok, acc ++ [{false, nil}]}}

        {:error, r} ->
          {:halt, {:error, Error.io(path, r)}}
      end
    end)
  end

  @doc false
  # The valid file with the greatest epoch: {:ok, nil} when neither file exists.
  def select(base, [{ea, va}, {eb, vb}]) do
    a = valid(va)
    b = valid(vb)

    cond do
      not ea and not eb ->
        {:ok, nil}

      a == nil and b == nil ->
        {:error, Error.new("NC-E-SAVEPOINT-INVALID", "#{base}: no valid savepoint in .a or .b")}

      b == nil ->
        {:ok, {:a, elem(a, 0), elem(a, 1)}}

      a == nil ->
        {:ok, {:b, elem(b, 0), elem(b, 1)}}

      elem(a, 0).epoch_id == elem(b, 0).epoch_id ->
        {:error, Error.new("NC-E-INVARIANT", "#{base}: .a and .b both hold epoch #{elem(a, 0).epoch_id}")}

      elem(a, 0).epoch_id > elem(b, 0).epoch_id ->
        {:ok, {:a, elem(a, 0), elem(a, 1)}}

      true ->
        {:ok, {:b, elem(b, 0), elem(b, 1)}}
    end
  end

  defp valid({:ok, h, bytes}), do: {h, bytes}
  defp valid(_), do: nil

  @doc """
  Lexically normalized absolute path whose parent directory is canonicalized (symlinks resolved) when
  it exists; the final component itself is never followed.
  """
  def resolve(p) do
    norm = normalize(if Path.type(p) == :absolute, do: p, else: Path.join(cwd(), p))

    case Path.split(norm) do
      ["/"] ->
        norm

      parts ->
        parent = Path.join(Enum.drop(parts, -1))

        case canonicalize(parent) do
          {:ok, c} -> Path.join(c, List.last(parts))
          :error -> norm
        end
    end
  end

  # The current directory as bytes.
  defp cwd do
    {:ok, cwd} = :file.get_cwd()
    name_bytes(cwd)
  end

  # A file name returned by `:file` as the path's exact bytes: under the escript's Latin-1 name
  # encoding each character of a list is one byte; under UTF-8 a list holds code points and a name
  # that is not valid UTF-8 comes back as a binary of its raw bytes.
  defp name_bytes(name) when is_binary(name), do: name

  defp name_bytes(name) when is_list(name) do
    if :file.native_name_encoding() == :latin1,
      do: :erlang.list_to_binary(name),
      else: :unicode.characters_to_binary(name)
  end

  defp normalize(abs) do
    abs
    |> Path.split()
    |> tl()
    |> Enum.reduce([], fn
      ".", acc -> acc
      "..", [] -> []
      "..", [_ | acc] -> acc
      part, acc -> [part | acc]
    end)
    |> Enum.reverse()
    |> then(&Path.join(["/" | &1]))
  end

  defp canonicalize(path), do: walk(tl(Path.split(path)), "/", 0)

  defp walk(_parts, _acc, depth) when depth > 40, do: :error
  defp walk([], acc, _depth), do: {:ok, acc}

  defp walk([part | rest], acc, depth) do
    next = Path.join(acc, part)

    # :file with binary names throughout, so no path byte is re-encoded (File.read_link/1 would turn
    # each Latin-1 character of the target into UTF-8).
    case :file.read_link_info(next) do
      {:ok, info} when elem(info, 2) == :symlink ->
        case :file.read_link_all(next) do
          {:ok, target} ->
            target = name_bytes(target)
            abs = normalize(if Path.type(target) == :absolute, do: target, else: Path.join(acc, target))
            walk(tl(Path.split(abs)) ++ rest, "/", depth + 1)

          _ ->
            :error
        end

      {:ok, _} ->
        walk(rest, next, depth)

      _ ->
        :error
    end
  end
end
