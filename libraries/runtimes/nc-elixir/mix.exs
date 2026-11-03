defmodule Nanocrick.MixProject do
  use Mix.Project

  # nc-elixir: the Elixir host runtime (runtime-design §6.3). OTP and the Elixir standard library
  # only; no Hex dependencies, so the project builds and tests offline.
  def project do
    [
      app: :nanocrick,
      version: "0.1.0",
      elixir: "~> 1.15",
      start_permanent: false,
      deps: [],
      elixirc_paths: elixirc_paths(Mix.env()),
      escript: escript(Mix.env())
    ]
  end

  def application, do: [extra_applications: [:crypto]]

  defp elixirc_paths(:test), do: ["lib", "test/support"]
  defp elixirc_paths(_), do: ["lib"]

  # `mix escript.build` writes `nc-elixir`; `MIX_ENV=fault mix escript.build` writes the
  # fault-inject build `nc-elixir-fault` (runtime-design §6.3, conformance-design §6.2).
  # `+fnl`: the VM hands each argument to main/1 as its exact bytes (runtime-design §6.3, Arguments).
  defp escript(:fault), do: [main_module: Nanocrick.CLI, path: "nc-elixir-fault", emu_args: "+fnl"]
  defp escript(_), do: [main_module: Nanocrick.CLI, path: "nc-elixir", emu_args: "+fnl"]
end
