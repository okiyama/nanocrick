defmodule Nanocrick.CLITest do
  use ExUnit.Case, async: false
  import Nanocrick.Test.Helpers
  alias Nanocrick.CLI
  alias Nanocrick.Test.Datagen

  defp parse(args), do: CLI.parse_run(args)

  defp base_args do
    ["--in", "in.bin", "--out", "out.bin", "--dlq", "dlq.bin", "--savepoint", "sp", "--profile", "account", "--layout",
     "fraud_auth", "--slots", "3000", "--operators", "fraud.spend,fraud.velocity,fraud.geo", "--partition", "3"]
  end

  # @spec NC-LIB-RT-040
  test "profile and layout accept symbolic names and numeric ids; --topology-stages aliases the partitions" do
    for {name, id, want} <- [{"account", "1", 1}, {"entity", "2", 2}, {"account_windowed", "3", 3}] do
      assert {:ok, c} = parse(set(base_args(), "--profile", name))
      assert c[:profile_id] == want
      assert {:ok, c} = parse(set(base_args(), "--profile", id))
      assert c[:profile_id] == want
    end

    for {name, id, want} <- [{"fraud_auth", "1", 1}, {"lob_order", "2", 2}, {"ecs_command", "3", 3},
                             {"clearing_auth", "4", 4}, {"clearing_settle", "5", 5}] do
      assert {:ok, c} = parse(set(base_args(), "--layout", name))
      assert c[:layout_id] == want
      assert {:ok, c} = parse(set(base_args(), "--layout", id))
      assert c[:layout_id] == want
    end

    for {flag, bad} <- [{"--profile", "0"}, {"--profile", "4"}, {"--profile", "Account"}, {"--layout", "0"},
                        {"--layout", "6"}, {"--layout", "control"}] do
      assert {:error, %{exit_code: 64}} = parse(set(base_args(), flag, bad)), "#{flag} #{bad}"
    end

    no_partition = Enum.take(base_args(), length(base_args()) - 2)

    for {stages, want} <- [{"1", [3]}, {"2", [2, 1]}, {"3", [1, 1, 1]}] do
      assert {:ok, c} = parse(no_partition ++ ["--topology-stages", stages])
      assert c[:partition] == want
      assert {:ok, c} = parse(no_partition ++ ["--partition", Enum.join(want, ",")])
      assert c[:partition] == want
    end

    for bad <- ["0", "4", "1,1"] do
      assert {:error, %{exit_code: 64}} = parse(no_partition ++ ["--topology-stages", bad])
    end
  end

  # @spec NC-LIB-RT-043, NC-LIB-RT-004
  test "defaults, ranges and --operator-impl are usage checks" do
    assert {:ok, c} = parse(base_args())
    assert {c[:batch_size], c[:ring_capacity], c[:stop_at_epoch], c[:verify_ownership]} == {4096, 1024, nil, false}
    assert {:ok, c} = parse(base_args() ++ ["--batch", "7", "--ring", "2", "--stop-at-epoch", "3", "--verify-ownership"])
    assert {c[:batch_size], c[:ring_capacity], c[:stop_at_epoch], c[:verify_ownership]} == {7, 2, 3, true}

    for extra <- [["--operator-impl", "native"], ["--operator-impl", "c-ffi"], ["--batch", "0"],
                  ["--batch", "1048577"], ["--ring", "3"], ["--ring", "0"], ["--ring", "2097152"],
                  ["--stop-at-epoch", "0"], ["--batch", "-1"], ["--bogus", "1"], ["--batch"]] do
      assert {:error, %{code: "NC-E-USAGE", exit_code: 64}} = parse(base_args() ++ extra), inspect(extra)
    end

    for {flag, v} <- [{"--slots", "0"}, {"--slots", "4294967297"}, {"--operators", "fraud.spend,fraud.nope"}] do
      assert {:error, %{exit_code: 64}} = parse(set(base_args(), flag, v)), "#{flag} #{v}"
    end

    assert {:ok, _} = parse(set(base_args(), "--slots", "4294967296"))
  end

  # @spec NC-LIB-RT-043
  test "the first error in precedence order decides the exit code, and no sink file exists before restore" do
    d = run_dir("precedence", Datagen.g1())
    no_sinks = fn what -> refute File.exists?(p(d, "out.bin")) or File.exists?(p(d, "dlq.bin")), what end
    code = fn args -> {c, json, _, _} = cli(args); {c, field(json, "code")} end

    # usage (64) beats missing input (66)
    a = run_args(d, "3", ["--batch", "0"]) |> set("--in", "/nonexistent/in.bin")
    assert code.(a) == {64, "NC-E-USAGE"}
    a = run_args(d, "3", ["--operator-impl", "native"]) |> set("--in", "/nonexistent/in.bin")
    assert code.(a) == {64, "NC-E-USAGE"}
    # missing input (66) beats missing sink directory (74)
    a = run_args(d, "3") |> set("--in", "/nonexistent/in.bin") |> set("--out", "/nonexistent/dir/out.bin")
    assert code.(a) == {66, "NC-E-INPUT-MISSING"}
    # missing sink directory (74) beats a bad partition (78)
    a = run_args(d, "2,2") |> set("--dlq", "/nonexistent/dir/dlq.bin")
    assert code.(a) == {74, "NC-E-IO"}
    no_sinks.("74")
    # build-time configuration (78) beats an invalid savepoint (65)
    File.write!(p(d, "sp.a"), <<0::size(8192 * 8)>>)
    assert code.(run_args(d, "2,2")) == {78, "NC-E-PARTITION"}
    no_sinks.("78")
    # restore (65) beats --stop-at-epoch <= restored epoch (64)
    assert code.(run_args(d, "3", ["--stop-at-epoch", "1"])) == {65, "NC-E-SAVEPOINT-INVALID"}
    no_sinks.("65")
    # config mismatch (78) after a valid restore
    File.rm!(p(d, "sp.a"))
    assert {0, _, _, _} = run(d, "3", ["--stop-at-epoch", "1"])
    assert code.(run_args(d, "3") |> set("--slots", "3001")) == {78, "NC-E-SAVEPOINT-CONFIG"}
    # sinks shorter than the committed offsets (65)
    File.write!(p(d, "dlq.bin"), "")
    assert code.(run_args(d, "3")) == {65, "NC-E-SINK-SHORT"}
  end

  # @spec NC-LIB-STATE-036
  test "restore checks the barrier before the ingress cursor" do
    d = run_dir("mismatch", Datagen.g1())
    assert {0, _, _, _} = run(d, "3", ["--stop-at-epoch", "2"])
    g = Datagen.g1()
    # The record at ingress_record_offset - 1 (index 4999) is no longer the CHECKPOINT of epoch 2.
    File.write!(p(d, "in.bin"), List.replace_at(g, 4999, Enum.at(g, 4998)))
    {65, json, _, _} = run(d, "3")
    assert field(json, "code") == "NC-E-INPUT-MISMATCH"
    File.write!(p(d, "in.bin"), Enum.take(g, 4000))
    {65, json, _, _} = run(d, "3")
    assert field(json, "code") == "NC-E-INPUT-MISMATCH"
  end

  # @spec NC-LIB-RT-041
  test "the JSON stop line carries every field in order, with operator fields only for protocol errors" do
    d = run_dir("json", Datagen.g1())
    {0, json, _, _} = run(d, "3")

    assert json =~
             ~r/^\{"code":"NC-OK","records_in":10001,"records_out":\d+,"records_dlq":\d+,"records_dropped":\d+,"records_control":5,"epochs_committed":4,"last_epoch":4,"stop":"end_of_stream","elapsed_ns":\d+\}$/

    e = Nanocrick.Error.new("NC-E-OPERATOR-PROTOCOL", "x", op_index: 1, sequence_id: 5, violation: "bad_verdict")
    line = CLI.json_line(e.code, nil, "error", 7, e)
    assert String.ends_with?(line, ~s("stop":"error","elapsed_ns":7,"op_index":1,"sequence_id":5,"violation":"bad_verdict"}))
    assert {64, json, _, _} = cli(["frobnicate"])
    assert field(json, "stop") == "error" and field(json, "last_epoch") == "0"
  end

  # @spec NC-LIB-STATE-038, NC-LIB-STATE-045, NC-LIB-STATE-046
  test "savepoint verify, inspect and export" do
    d = run_dir("sp", Datagen.g1())
    {0, _, _, _} = run(d, "3")
    {0, json, _, out} = cli(["savepoint", "verify", p(d, "sp.b")])
    assert out == ~s({"valid":true,"epoch_id":4}\n)
    assert field(json, "code") == "NC-OK" and field(json, "stop") == "end_of_input"
    {0, _, _, out} = cli(["savepoint", "inspect", p(d, "sp.a")])
    assert out =~ ~r/^\{"magic":"4e43524b53565054","layout_version":1,"header_size":128,"slot_size":64,"profile_id":1,"chunk_size":65536,"chunk_count":3,"slot_count":3000,"epoch_id":3,"ingress_record_offset":7500,/
    {0, _, _, _} = cli(["savepoint", "export", p(d, "sp"), "--out", p(d, "export.bin")])
    assert File.read!(p(d, "export.bin")) == File.read!(p(d, "sp.b"))
    assert {64, _, _, _} = cli(["savepoint", "export", p(d, "sp"), "--out", p(d, "sp.a")])
    assert {66, _, _, _} = cli(["savepoint", "verify", p(d, "nope")])
    File.write!(p(d, "bad"), "x")
    assert {65, _, _, _} = cli(["savepoint", "verify", p(d, "bad")])
    assert {64, _, _, _} = cli(["savepoint", "export", p(d, "sp")])
  end
end

defmodule Nanocrick.CLIRulesTest do
  use ExUnit.Case, async: false
  import ExUnit.CaptureIO
  import Nanocrick.Test.Helpers
  alias Nanocrick.CLI
  alias Nanocrick.Test.Datagen

  # @spec NC-LIB-RT-003, NC-LIB-RT-043
  test "a partition that overflows or exceeds the chain is a partition error" do
    d = run_dir("partition-overflow", Datagen.g1())

    for part <- ["18446744073709551615,4", "18446744073709551616,4", "0,3", "4", "2,2", "1,1,1,1", " 2, +1, 0"] do
      {code, json, _, _} = run(d, part)
      assert {code, field(json, "code")} == {78, "NC-E-PARTITION"}, "--partition #{part}"
    end

    for part <- ["a,2", ",3", "-1,4", "2,1,", "1.5,1.5"] do
      {code, json, _, _} = run(d, part)
      assert {code, field(json, "code")} == {64, "NC-E-USAGE"}, "--partition #{part}"
    end

    assert {0, _, _, _} = run(d, " 2 , +1 ", ["--stop-at-epoch", "1"])
    File.rm!(p(d, "out.bin"))
    File.rm!(p(d, "dlq.bin"))
    {code, json, _, _} = cli(run_args(d, "18446744073709551615,4") |> set("--in", "/nonexistent/in.bin"))
    assert {code, field(json, "code")} == {66, "NC-E-INPUT-MISSING"}
    refute File.exists?(p(d, "out.bin")) or File.exists?(p(d, "dlq.bin")), "a sink file was created"
  end

  # @spec NC-LIB-RT-041, NC-LIB-RT-043
  test "a non-UTF-8 argument is a usage error reported with the JSON line" do
    d = run_dir("non-utf8", Datagen.g1())
    bad_out = set(run_args(d, "3"), "--out", p(d, <<"out", 0xFF, ".bin">>))

    for args <- [bad_out, [<<0xFF, 0xFE>>]] do
      {code, json, err, _} = cli(args)
      assert {code, field(json, "code"), field(json, "stop")} == {64, "NC-E-USAGE", "error"}, inspect(args)
      refute err =~ "panic"
    end

    assert File.ls!(d) == ["in.bin"], "no file is created"
  end

  # @spec NC-LIB-RT-041, NC-LIB-RT-043
  test "the escript receives every argument's bytes: non-UTF-8 is a usage error, UTF-8 paths work" do
    d = run_dir("non-utf8-escript", Datagen.g1())
    bad_out = set(run_args(d, "3"), "--out", p(d, <<"out", 0xFF, ".bin">>))

    for args <- [bad_out, [<<0xFF, 0xFE>>]] do
      {code, line} = escript_run(args)
      assert {code, field(line, "code"), field(line, "stop")} == {64, "NC-E-USAGE", "error"}, line
    end

    assert File.ls!(d) == ["in.bin"], "no file is created"
    # A valid UTF-8 path with non-ASCII characters is used byte for byte.
    {0, line} = escript_run(set(run_args(d, "3"), "--out", p(d, "égress-ü.bin")))
    assert field(line, "code") == "NC-OK"
    assert File.exists?(p(d, "égress-ü.bin"))
  end

  # @spec NC-LIB-RT-041, NC-LIB-RT-043
  test "a failed stdout write in savepoint verify or inspect is an I/O error" do
    d = run_dir("stdout-full", Datagen.g1())
    assert {0, _, _, _} = run(d, "3")

    for cmd <- ["verify", "inspect"] do
      me = self()
      err = capture_io(:stderr, fn -> send(me, CLI.run(["savepoint", cmd, p(d, "sp.b")], fn _ -> {:error, :enospc} end)) end)
      assert_received {code, json}
      assert {code, field(json, "code"), field(json, "stop")} == {74, "NC-E-IO", "error"}, "#{cmd}: #{err}"
      # The escript with stdout on /dev/full, then on a writable stdout.
      {code, line} = escript_run(["savepoint", cmd, p(d, "sp.b")], "> /dev/full")
      assert {code, field(line, "code"), field(line, "stop")} == {74, "NC-E-IO", "error"}, "#{cmd}: #{line}"
      {code, line} = escript_run(["savepoint", cmd, p(d, "sp.b")], "> /dev/null")
      assert {code, field(line, "code")} == {0, "NC-OK"}, "#{cmd}: #{line}"
    end
  end

  # @spec NC-LIB-STATE-038, NC-LIB-STATE-047
  test "savepoint export with neither B.a nor B.b is NC-E-INPUT-MISSING; with no valid file it is NC-E-SAVEPOINT-INVALID" do
    d = tmpdir("export-missing")
    out = p(d, "export.bin")
    {code, json, err, _} = cli(["savepoint", "export", p(d, "sp"), "--out", out])
    assert {code, field(json, "code"), field(json, "stop")} == {66, "NC-E-INPUT-MISSING", "error"}
    assert err =~ "#{p(d, "sp")}: neither .a nor .b exists"
    {code, line} = escript_run(["savepoint", "export", p(d, "sp"), "--out", out])
    assert {code, field(line, "code")} == {66, "NC-E-INPUT-MISSING"}

    for files <- [["sp.a"], ["sp.b"], ["sp.a", "sp.b"]] do
      for f <- ["sp.a", "sp.b"], do: File.rm(p(d, f))
      for f <- files, do: File.write!(p(d, f), <<0::size(8192 * 8)>>)
      {code, json, _, _} = cli(["savepoint", "export", p(d, "sp"), "--out", out])
      assert {code, field(json, "code")} == {65, "NC-E-SAVEPOINT-INVALID"}, inspect(files)
    end

    refute File.exists?(out) or File.exists?(out <> ".tmp")
  end

  # @spec NC-LIB-RT-041
  test "a panic outside an operator call is reported as an invariant failure" do
    d = run_dir("panic", Datagen.g1())
    System.put_env("NC_FAULT_POINT", "cli_panic")

    try do
      {code, json, err, _} = run(d, "3")
      assert {code, field(json, "code"), field(json, "stop")} == {70, "NC-E-INVARIANT", "error"}, err
      assert err =~ "nc-elixir: panic: "
    after
      System.delete_env("NC_FAULT_POINT")
    end

    refute File.exists?(p(d, "out.bin")) or File.exists?(p(d, "dlq.bin")), "the panic precedes the command"
  end

  # The A/B pair of epochs 1 and 2 under `dir`, written by the store (64 slots).
  defp pair(dir) do
    base = p(dir, "sp")
    t = Nanocrick.State.new(64)
    h = fn e -> %{epoch_id: e, ingress_record_offset: e, egress_record_offset: 0, dlq_record_offset: 0, barrier_timestamp_ns: e} end
    {:ok, s, nil} = Nanocrick.Savepoint.Store.open(base, 64, 1, t)
    {:ok, s} = Nanocrick.Savepoint.Store.commit(s, t, h.(1))
    {:ok, _} = Nanocrick.Savepoint.Store.commit(Nanocrick.Savepoint.Store.merge_barrier(s, []), t, h.(2))
    {File.read!(base <> ".a"), File.read!(base <> ".b")}
  end

  # @spec NC-LIB-STATE-045, NC-LIB-STATE-046
  test "export refuses an --out or base that reaches the pair through a symlinked parent, ASCII or not" do
    for {link, real} <- [{"link", "real"}, {<<"l", 0xC3, 0xA9, "nk">>, <<"r", 0xC3, 0xA9, "al">>}] do
      d = tmpdir("export-symlink")
      File.mkdir_p!(p(d, real))
      File.ln_s!(real, p(d, link))
      before = pair(p(d, real))
      what = inspect(link)

      cases = [
        ["savepoint", "export", p(p(d, real), "sp"), "--out", p(p(d, link), "sp.a")],
        ["savepoint", "export", p(p(d, real), "sp"), "--out", p(p(d, link), "sp.b.tmp")],
        ["savepoint", "export", p(p(d, link), "sp"), "--out", p(p(d, real), "sp.b")]
      ]

      for args <- cases do
        {code, json, _, _} = cli(args)
        assert {code, field(json, "code")} == {64, "NC-E-USAGE"}, "in-process #{what}: #{inspect(args)}"
        # The escript runs with +fnl: every path byte must survive readlink and canonicalization.
        {code, line} = escript_run(args)
        assert {code, field(line, "code")} == {64, "NC-E-USAGE"}, "escript #{what}: #{inspect(args)} #{line}"
      end

      assert {File.read!(p(p(d, real), "sp.a")), File.read!(p(p(d, real), "sp.b"))} == before, what
      assert Enum.sort(File.ls!(p(d, real))) == ["sp.a", "sp.b"], what
    end
  end

  # @spec NC-LIB-RT-040
  test "a numeric flag value with a trailing newline is a usage error" do
    d = run_dir("trailing-newline", Datagen.g1())

    for {flag, v} <- [{"--slots", "1100\n"}, {"--batch", "7\n"}, {"--ring", "2\n"}, {"--stop-at-epoch", "1\n"}] do
      args = if flag == "--slots", do: set(run_args(d, "3"), flag, v), else: run_args(d, "3") ++ [flag, v]
      {code, json, _, _} = cli(args)
      assert {code, field(json, "code")} == {64, "NC-E-USAGE"}, inspect({flag, v})
    end

    assert File.ls!(d) == ["in.bin"], "no file is created"
  end

  # @spec NC-LIB-RT-043
  test "a sink's parent is the path without trailing separators and its last component" do
    d = run_dir("sink-parent", Datagen.g1())
    code = fn args -> {c, json, _, _} = cli(args); {c, field(json, "code")} end
    # Path.join/2 drops a trailing separator, so these paths are concatenated.
    # The parent of out.bin/ is the run directory: step (2a) passes and the bad partition decides.
    for out <- [d <> "/out.bin/", d <> "/out.bin//"] do
      assert code.(run_args(d, "2,2") |> set("--out", out)) == {78, "NC-E-PARTITION"}, out
    end

    assert code.(run_args(d, "2,2") |> set("--dlq", d <> "/missing/dlq.bin/")) == {74, "NC-E-IO"}
    # With a valid configuration the sink file cannot be created: 74, and no sink file is left.
    for out <- [d <> "/out.bin/", d <> "/out.bin//"] do
      assert code.(run_args(d, "3") |> set("--out", out)) == {74, "NC-E-IO"}, out
    end

    refute File.exists?(p(d, "out.bin"))
  end

  # @spec NC-LIB-RT-043
  test "an --in path that is a directory or unreadable is NC-E-IO at step (2), before any sink file" do
    d = run_dir("in-dir", Datagen.g1())
    File.mkdir_p!(p(d, "indir"))
    File.write!(p(d, "unreadable.bin"), "")
    File.chmod!(p(d, "unreadable.bin"), 0o000)

    for input <- [p(d, "indir"), p(d, "unreadable.bin")] do
      # Step (2) precedes the sink directory (2a) and the build-time checks (3).
      a = run_args(d, "2,2") |> set("--in", input) |> set("--out", p(d, "missing/out.bin"))
      {c, json, _, _} = cli(a)
      assert {c, field(json, "code")} == {74, "NC-E-IO"}, input
      {c, json, _, _} = cli(run_args(d, "3") |> set("--in", input))
      assert {c, field(json, "code")} == {74, "NC-E-IO"}, input
    end

    refute File.exists?(p(d, "out.bin")) or File.exists?(p(d, "dlq.bin")), "a sink file was created"
  end

  # @spec NC-LIB-RT-041
  test "after a restore, every exit with no new commit reports the restored epoch as last_epoch" do
    g = Datagen.g1()
    d = run_dir("last-epoch", g)
    assert {0, _, _, _} = run(d, "3", ["--stop-at-epoch", "2"])
    last = fn args -> {c, json, _, _} = cli(args); {c, field(json, "code"), field(json, "last_epoch")} end
    # --stop-at-epoch at or below the restored epoch (64)
    assert last.(run_args(d, "3", ["--stop-at-epoch", "2"])) == {64, "NC-E-USAGE", "2"}
    # input mismatch (65)
    File.write!(p(d, "in.bin"), List.replace_at(g, 4999, Enum.at(g, 4998)))
    assert last.(run_args(d, "3")) == {65, "NC-E-INPUT-MISMATCH", "2"}
    # sinks shorter than the committed offsets (65)
    File.write!(p(d, "in.bin"), g)
    egress = File.read!(p(d, "out.bin"))
    File.write!(p(d, "out.bin"), "")
    assert last.(run_args(d, "3")) == {65, "NC-E-SINK-SHORT", "2"}
    # a truncated tail after the cursor with no barrier before it (65)
    File.write!(p(d, "out.bin"), egress)
    File.write!(p(d, "in.bin"), [Enum.take(g, 5100), <<1, 2, 3>>])
    assert last.(run_args(d, "3")) == {65, "NC-E-INPUT-TRUNCATED", "2"}
  end
end
