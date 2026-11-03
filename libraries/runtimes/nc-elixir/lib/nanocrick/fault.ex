defmodule Nanocrick.Fault do
  @moduledoc """
  Crash-harness hook (conformance-design §6.2): in the fault-inject build (`MIX_ENV=fault`, escript
  `nc-elixir-fault`; also `MIX_ENV=test`), when `NC_FAULT_POINT` names a commit point and
  `NC_FAULT_EPOCH` equals that commit's epoch, the VM sends itself `SIGKILL` there. Every other build
  compiles the hook to a no-op and ignores both variables.
  """

  @enabled Code.ensure_loaded?(Mix) and function_exported?(Mix, :env, 0) and Mix.env() in [:fault, :test]

  @doc "True in the fault-inject build."
  def enabled?, do: @enabled

  if @enabled do
    @doc "Kills the VM with `SIGKILL` when `point` at `epoch` is the selected fault point."
    # @spec NC-LIB-CONF-023
    def point(point, epoch) do
      with ^point <- System.get_env("NC_FAULT_POINT"),
           e when is_binary(e) <- System.get_env("NC_FAULT_EPOCH"),
           {^epoch, ""} <- Integer.parse(String.trim(e)) do
        System.cmd("kill", ["-9", System.pid()])
        Process.sleep(:infinity)
      else
        _ -> :ok
      end
    end

    @doc "Raises inside the command dispatch when `NC_FAULT_POINT=cli_panic` (runtime-design §7)."
    # @spec NC-LIB-RT-041
    def cli_panic do
      if System.get_env("NC_FAULT_POINT") == "cli_panic", do: raise("fault point cli_panic"), else: :ok
    end
  else
    def point(_point, _epoch), do: :ok
    def cli_panic, do: :ok
  end
end
