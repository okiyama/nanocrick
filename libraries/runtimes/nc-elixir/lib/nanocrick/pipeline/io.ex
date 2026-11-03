defmodule Nanocrick.Pipeline.Source do
  @moduledoc """
  The ingress file (runtime-design §5): whole 128-byte records read with `pread`; a trailing partial
  record is `NC-E-INPUT-TRUNCATED` once every complete record before it has been read. A raw file
  belongs to the process that opened it, so stage 0 opens its own source.
  """
  alias Nanocrick.Error

  defstruct [:fd, :path, :len_bytes, pos: 0]

  @doc "Opens `path`: `NC-E-INPUT-MISSING` when it does not exist, `NC-E-IO` on any other failure."
  def open(path) do
    case :file.open(path, [:raw, :read, :binary]) do
      {:ok, fd} ->
        case :file.read_file_info(path) do
          {:ok, info} -> {:ok, %__MODULE__{fd: fd, path: path, len_bytes: elem(info, 1)}}
          {:error, r} -> {:error, Error.io(path, r)}
        end

      {:error, :enoent} ->
        {:error, Error.new("NC-E-INPUT-MISSING", "#{path}: no such file")}

      {:error, r} ->
        {:error, Error.io(path, r)}
    end
  end

  def close(%__MODULE__{fd: fd}), do: :file.close(fd)

  @doc "Number of whole records in the file."
  def len_records(%__MODULE__{len_bytes: n}), do: div(n, 128)

  def seek(%__MODULE__{} = s, record_index), do: %{s | pos: record_index}

  @doc """
  Up to `n` whole records from the current position: `{:ok, binary, source}`, `:eof` at a record
  boundary, or `{:truncated, error}` when only a partial record remains.
  """
  def pull(%__MODULE__{fd: fd, pos: pos, len_bytes: len} = s, n) do
    whole = div(len, 128)
    k = min(max(whole - pos, 0), n)

    cond do
      k > 0 ->
        case :file.pread(fd, pos * 128, k * 128) do
          {:ok, bin} when byte_size(bin) == k * 128 -> {:ok, bin, %{s | pos: pos + k}}
          {:ok, _} -> raise Error.new("NC-E-IO", "#{s.path}: short read at record #{pos}")
          :eof -> raise Error.new("NC-E-IO", "#{s.path}: file shrank at record #{pos}")
          {:error, r} -> raise Error.io(s.path, r)
        end

      rem(len, 128) != 0 ->
        {:truncated,
         Error.new("NC-E-INPUT-TRUNCATED", "#{s.path}: #{rem(len, 128)} trailing bytes after record #{whole}")}

      true ->
        :eof
    end
  end
end

defmodule Nanocrick.Pipeline.Sink do
  @moduledoc """
  An egress or DLQ sink file (runtime-design §5): whole records appended, `sync` is `fdatasync` and
  returns the durable record count. The parent directory is checked at startup; the file is created
  only by the restore that truncates it to its committed offset.
  """
  alias Nanocrick.Error

  defstruct [:fd, :path, records: 0]

  @doc """
  `NC-E-IO` when the sink's parent directory does not exist (runtime-design §7 step 2a). The parent is
  the path with its trailing separators removed and its last component dropped; an empty result is
  the current directory, and a path of separators only has the root as its parent. A path ending in a
  separator therefore passes when that parent exists and fails later, when the file cannot be created.
  """
  # @spec NC-LIB-STATE-044, NC-LIB-RT-043
  def check_parent(path) do
    if File.dir?(parent(path)),
      do: :ok,
      else: {:error, Error.new("NC-E-IO", "#{path}: parent directory does not exist")}
  end

  @doc false
  def parent(path) do
    case String.trim_trailing(path, "/") do
      "" ->
        "/"

      trimmed ->
        case :binary.matches(trimmed, "/") do
          [] -> "."
          ms ->
            {at, _} = List.last(ms)
            if at == 0, do: "/", else: binary_part(trimmed, 0, at)
        end
    end
  end

  @doc "Records in the sink file; a missing file holds 0."
  def len_records(path) do
    case :file.read_file_info(path) do
      {:ok, info} -> {:ok, div(elem(info, 1), 128)}
      {:error, :enoent} -> {:ok, 0}
      {:error, r} -> {:error, Error.io(path, r)}
    end
  end

  @doc "Creates the file when missing and sets its length to `records * 128`."
  def truncate(path, records) do
    with {:ok, fd} <- :file.open(path, [:raw, :read, :write, :binary]),
         {:ok, _} <- :file.position(fd, records * 128),
         :ok <- :file.truncate(fd),
         :ok <- :file.close(fd) do
      :ok
    else
      {:error, r} -> {:error, Error.io(path, r)}
    end
  end

  @doc "Opens the sink for appending in the calling process; `records` is its current record count."
  def open_append(path, records) do
    case :file.open(path, [:raw, :append, :binary]) do
      {:ok, fd} -> %__MODULE__{fd: fd, path: path, records: records}
      {:error, r} -> raise Error.io(path, r)
    end
  end

  def push(%__MODULE__{} = s, [], _n), do: s

  def push(%__MODULE__{fd: fd} = s, iodata, n) do
    case :file.write(fd, iodata) do
      :ok -> %{s | records: s.records + n}
      {:error, r} -> raise Error.io(s.path, r)
    end
  end

  def sync(%__MODULE__{fd: fd} = s) do
    case :file.datasync(fd) do
      :ok -> s
      {:error, r} -> raise Error.io(s.path, r)
    end
  end
end
