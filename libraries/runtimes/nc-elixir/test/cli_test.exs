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
