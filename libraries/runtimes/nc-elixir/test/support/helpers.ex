defmodule Nanocrick.Test.Helpers do
  @moduledoc "Run directories, in-process CLI runs and digests for the nc-elixir tests."
  import ExUnit.CaptureIO

  @root Path.expand("../../../../..", __DIR__)

  def repo(rel), do: Path.join(@root, rel)

  @doc "A fresh, empty scratch directory under `_build/test-tmp`."
  def tmpdir(name) do
    n = System.unique_integer([:positive])
    d = Path.expand("../../_build/test-tmp/#{name}-#{n}", __DIR__)
    File.rm_rf!(d)
    File.mkdir_p!(d)
    d
  end

  @doc "A run directory holding `in.bin` with `recs`."
  def run_dir(name, recs) do
    d = tmpdir(name)
    File.write!(Path.join(d, "in.bin"), recs)
    d
  end

  def p(d, f), do: Path.join(d, f)

  def run_args(d, partition, extra \\ []) do
    ["run", "--in", p(d, "in.bin"), "--out", p(d, "out.bin"), "--dlq", p(d, "dlq.bin"), "--savepoint",
     p(d, "sp"), "--profile", "account", "--layout", "fraud_auth", "--slots", "3000", "--operators",
     "fraud.spend,fraud.velocity,fraud.geo", "--partition", partition] ++ extra
  end

  @doc "Runs the CLI in-process: `{exit_code, json_line, stderr, stdout}`."
  def cli(argv) do
    me = self()

    stdout =
      capture_io(fn ->
        # The result line goes through the captured group leader instead of /dev/stdout.
        writer = fn line -> IO.puts(line) end
        err = capture_io(:stderr, fn -> send(me, {:result, Nanocrick.CLI.run(argv, writer)}) end)
        send(me, {:stderr, err})
      end)

    {code, json} = receive(do: ({:result, r} -> r))
    err = receive(do: ({:stderr, e} -> e))
    {code, json, err, stdout}
  end

  def run(d, partition, extra \\ []), do: cli(run_args(d, partition, extra))

  @doc "The built escript `nc-elixir` (`mix escript.build`)."
  def escript do
    exe = Path.expand("../../nc-elixir", __DIR__)
    unless File.exists?(exe), do: raise("build the escript first: mix escript.build")
    exe
  end

  @doc "Runs the escript: `{exit_code, json_line}` (the last stderr line)."
  def escript_run(args, shell_redirect \\ "") do
    {out, code} =
      System.cmd("sh", ["-c", ~s(exec "$0" "$@" ) <> shell_redirect, escript() | args], stderr_to_stdout: true)

    {code, out |> String.split("\n", trim: true) |> List.last()}
  end

  def set(args, flag, val) do
    i = Enum.find_index(args, &(&1 == flag))
    List.replace_at(args, i + 1, val)
  end

  @doc "`\"key\":value` of a flat JSON line (numbers and strings)."
  def field(line, key) do
    case Regex.run(~r/"#{key}":("([^"]*)"|[^,}]*)/, line) do
      [_, _, s] when s != "" -> s
      [_, v] -> v
      [_, v, _] -> v
      nil -> nil
    end
  end

  def sha256(path), do: :crypto.hash(:sha256, File.read!(path)) |> Base.encode16(case: :lower)

  @doc "`{egress, dlq, export}` digests of a finished run directory."
  def digests(d) do
    {0, _, _, _} = cli(["savepoint", "export", p(d, "sp"), "--out", p(d, "export.bin")])
    {sha256(p(d, "out.bin")), sha256(p(d, "dlq.bin")), sha256(p(d, "export.bin"))}
  end

  def golden(fixture) do
    r = fn a -> File.read!(repo("libraries/conformance/fixtures/#{fixture}/#{a}.sha256")) |> String.trim() end
    {r.("egress"), r.("dlq"), r.("export")}
  end
end
