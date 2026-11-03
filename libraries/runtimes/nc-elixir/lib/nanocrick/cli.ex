defmodule Nanocrick.CLI do
  @moduledoc """
  `nc-elixir run | savepoint verify|export|inspect` (runtime-design §7). `main/1` is the escript entry
  point: it runs the command, writes the one-line JSON stop report to stderr and halts with the exit
  code. `run/1` does the same work without halting and returns `{exit_code, json_line}`.
  """
  import Bitwise
  alias Nanocrick.{Error, Fraud, Pipeline, RunReport, Savepoint}

  @usage "usage: nc-elixir run --in PATH --out PATH --dlq PATH --savepoint BASE --profile P --layout L " <>
           "--slots N --operators OPS --partition PART [--batch B] [--ring R] [--stop-at-epoch E] " <>
           "[--verify-ownership]\n       nc-elixir savepoint verify FILE | export BASE --out FILE | inspect FILE"

  @doc "Escript entry point."
  def main(args) do
    {code, json} = run(raw_args(args))
    IO.puts(:stderr, json)
    System.halt(code)
  end

  # Under `+fnl` the VM hands each argument over one character per byte and the Mix escript wrapper
  # encodes those characters as UTF-8; encoding them back as Latin-1 recovers the argument's bytes.
  defp raw_args(args) do
    if :file.native_name_encoding() == :latin1,
      do: Enum.map(args, &:unicode.characters_to_binary(&1, :utf8, :latin1)),
      else: args
  end

  @doc """
  Writes one result line to standard output through `/dev/stdout` opened as a raw file, so a
  failed write returns `{:error, reason}`.
  """
  def write_stdout(line) do
    case :file.open("/dev/stdout", [:append, :raw, :binary]) do
      {:ok, fd} ->
        result = :file.write(fd, [line, ?\n])
        :file.close(fd)
        result

      {:error, reason} ->
        {:error, reason}
    end
  end

  @doc """
  Dispatches a command and returns `{exit_code, json_line}`; `write_stdout` writes the result line of
  `savepoint verify|inspect` and returns `:ok` or `{:error, reason}`. An argument that is not valid
  UTF-8 is a usage error. A raise, throw or exit outside an operator call is reported as
  `NC-E-INVARIANT` (exit 70).
  """
  # @spec NC-LIB-RT-040, NC-LIB-RT-041, NC-LIB-RT-043
  def run(argv, write_stdout \\ &write_stdout/1) do
    t0 = System.monotonic_time(:nanosecond)

    result =
      try do
        case Enum.find_index(argv, &(not String.valid?(&1))) do
          nil ->
            Nanocrick.Fault.cli_panic()
            dispatch(argv, write_stdout)

          i ->
            usage("argument #{i + 1} is not valid UTF-8: #{inspect(Enum.at(argv, i))}")
        end
      rescue
        e -> {:panic, Exception.message(e)}
      catch
        kind, reason -> {:panic, "#{kind}: #{inspect(reason)}"}
      end

    elapsed = System.monotonic_time(:nanosecond) - t0

    case result do
      {:ok, rep} ->
        {0, json_line("NC-OK", rep, if(rep, do: Atom.to_string(rep.stop), else: "end_of_input"), elapsed, nil)}

      {:error, %Error{} = e} ->
        IO.puts(:stderr, "nc-elixir: " <> Exception.message(e))
        {e.exit_code, json_line(e.code, e.report, "error", elapsed, e)}

      {:panic, msg} ->
        IO.puts(:stderr, "nc-elixir: panic: " <> msg)
        {70, json_line("NC-E-INVARIANT", nil, "error", elapsed, nil)}
    end
  end

  defp dispatch(["run" | args], _w) do
    with {:ok, config} <- parse_run(args), do: Pipeline.run(config)
  end

  defp dispatch(["savepoint", "verify", file], w) do
    with {:ok, h} <- Savepoint.verify(file), do: print(w, ~s({"valid":true,"epoch_id":#{h.epoch_id}}))
  end

  defp dispatch(["savepoint", "inspect", file], w) do
    with {:ok, json} <- Savepoint.inspect(file), do: print(w, json)
  end

  defp dispatch(["savepoint", "export", base, "--out", out], _w) do
    with {:ok, _h} <- Savepoint.export(base, out), do: {:ok, nil}
  end

  defp dispatch(_, _w), do: usage(@usage)

  # A failed write of the result line is an I/O error (exit 74).
  defp print(w, line) do
    case w.(line) do
      :ok -> {:ok, nil}
      {:error, reason} -> {:error, Error.io("stdout", reason)}
    end
  end

  defp usage(detail), do: {:error, Error.new("NC-E-USAGE", detail)}

  @profiles %{"account" => 1, "1" => 1, "entity" => 2, "2" => 2, "account_windowed" => 3, "3" => 3}
  @layouts %{
    "fraud_auth" => 1, "1" => 1, "lob_order" => 2, "2" => 2, "ecs_command" => 3, "3" => 3,
    "clearing_auth" => 4, "4" => 4, "clearing_settle" => 5, "5" => 5
  }
  @stages %{"1" => [3], "2" => [2, 1], "3" => [1, 1, 1]}
  @value_flags ~w(--in --out --dlq --savepoint --profile --layout --slots --operators --partition
                  --topology-stages --batch --ring --stop-at-epoch)

  @doc """
  Parses `run` flags into a `Nanocrick.Pipeline.run/1` keyword list; every failure is a usage error
  (exit 64), including `--operator-impl`, which only `nc-rust` accepts.
  """
  # @spec NC-LIB-RT-004, NC-LIB-RT-040, NC-LIB-RT-043
  def parse_run(args) do
    with {:ok, flags} <- flags(args, %{}),
         {:ok, c} <- values(flags),
         :ok <- ranges(c) do
      {:ok, Map.to_list(c)}
    end
  end

  defp flags([], acc), do: {:ok, acc}
  defp flags(["--verify-ownership" | rest], acc), do: flags(rest, Map.put(acc, "--verify-ownership", true))
  defp flags(["--operator-impl" | _], _acc), do: usage("--operator-impl is accepted only by nc-rust")
  defp flags([f, v | rest], acc) when f in @value_flags, do: flags(rest, Map.put(acc, f, v))
  defp flags([f], _acc) when f in @value_flags, do: usage("#{f} needs a value")
  defp flags([f | _], _acc), do: usage("unknown flag #{f}")

  defp values(f) do
    with {:ok, input} <- req(f, "--in"),
         {:ok, out} <- req(f, "--out"),
         {:ok, dlq} <- req(f, "--dlq"),
         {:ok, sp} <- req(f, "--savepoint"),
         {:ok, profile} <- lookup(f, "--profile", @profiles),
         {:ok, layout} <- lookup(f, "--layout", @layouts),
         {:ok, slots} <- num(f, "--slots", nil),
         {:ok, ops} <- operators(f),
         {:ok, partition} <- partition(f),
         {:ok, batch} <- num(f, "--batch", 4096),
         {:ok, ring} <- num(f, "--ring", 1024),
         {:ok, stop} <- num(f, "--stop-at-epoch", :none) do
      {:ok,
       %{in: input, out: out, dlq: dlq, savepoint: sp, profile_id: profile, layout_id: layout, slot_count: slots,
         operators: ops, partition: partition, batch_size: batch, ring_capacity: ring,
         stop_at_epoch: if(stop == :none, do: nil, else: stop), verify_ownership: Map.get(f, "--verify-ownership", false)}}
    end
  end

  defp req(f, flag), do: if(v = f[flag], do: {:ok, v}, else: usage("#{flag} is required"))

  defp lookup(f, flag, table) do
    with {:ok, v} <- req(f, flag) do
      case table do
        %{^v => id} -> {:ok, id}
        _ -> usage("unknown #{flag} #{v}")
      end
    end
  end

  defp num(f, flag, default) do
    case f[flag] do
      nil when default == nil -> usage("#{flag} is required")
      nil -> {:ok, default}
      v -> parse_u64(flag, v)
    end
  end

  # `\A` and `\z` anchor at the ends of the value: `$` would also match before a final newline.
  defp parse_u64(flag, v) do
    case Regex.run(~r/\A\+?([0-9]+)\z/, v) do
      [_, digits] ->
        n = String.to_integer(digits)
        if n <= 0xFFFF_FFFF_FFFF_FFFF, do: {:ok, n}, else: usage("#{flag} #{v} does not fit in 64 bits")

      _ ->
        usage("#{flag} expects a non-negative integer, got #{inspect(v)}")
    end
  end

  defp operators(f) do
    with {:ok, v} <- req(f, "--operators") do
      v
      |> String.split(",")
      |> Enum.map(&String.trim/1)
      |> Enum.reduce_while({:ok, []}, fn name, {:ok, acc} ->
        case Fraud.by_name(name) do
          {:ok, mod} -> {:cont, {:ok, acc ++ [mod]}}
          :error -> {:halt, usage("unknown operator #{name}")}
        end
      end)
    end
  end

  defp partition(f) do
    case {f["--partition"], f["--topology-stages"]} do
      {nil, nil} ->
        usage("--partition is required")

      {_, s} when s != nil ->
        case @stages do
          %{^s => p} -> {:ok, p}
          _ -> usage("--topology-stages expects 1, 2 or 3, got #{s}")
        end

      {p, nil} ->
        p
        |> String.split(",")
        |> Enum.reduce_while({:ok, []}, fn part, {:ok, acc} ->
          case Regex.run(~r/\A\+?([0-9]+)\z/, String.trim(part)) do
            # Any size: an entry outside 1..n is the build-time partition error (exit 78).
            [_, digits] -> {:cont, {:ok, acc ++ [String.to_integer(digits)]}}
            nil -> {:halt, usage("--partition expects non-negative integers, got #{inspect(String.trim(part))}")}
          end
        end)
    end
  end

  defp ranges(c) do
    cond do
      c.slot_count < 1 or c.slot_count > 1 <<< 32 -> usage("--slots #{c.slot_count} is outside 1..2^32")
      c.batch_size < 1 or c.batch_size > 1 <<< 20 -> usage("--batch #{c.batch_size} is outside 1..2^20")
      c.ring_capacity < 1 or c.ring_capacity > 1 <<< 20 or band(c.ring_capacity, c.ring_capacity - 1) != 0 ->
        usage("--ring #{c.ring_capacity} is not a power of two in 1..2^20")
      c.stop_at_epoch == 0 -> usage("--stop-at-epoch must be > 0")
      true -> :ok
    end
  end

  @doc "The JSON stop line (runtime-design §7)."
  def json_line(code, rep, stop, elapsed_ns, err) do
    r = rep || %RunReport{}

    base =
      ~s({"code":"#{code}","records_in":#{r.records_in},"records_out":#{r.records_out},) <>
        ~s("records_dlq":#{r.records_dlq},"records_dropped":#{r.records_dropped},) <>
        ~s("records_control":#{r.records_control},"epochs_committed":#{r.epochs_committed},) <>
        ~s("last_epoch":#{r.last_epoch},"stop":"#{stop}","elapsed_ns":#{elapsed_ns})

    extra =
      case err do
        %Error{op_index: k, sequence_id: s, violation: v} when k != nil and s != nil and v != nil ->
          ~s(,"op_index":#{k},"sequence_id":#{s},"violation":"#{v}")

        _ ->
          ""
      end

    base <> extra <> "}"
  end
end
