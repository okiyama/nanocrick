defmodule Nanocrick.Error do
  @moduledoc """
  A runtime error: a stable string code (`NC-E-...`), its sysexits exit code (runtime-design §7), a
  detail message, and for operator protocol violations and traps the operator index, the record's
  `sequence_id` and the violation kind. `report` holds this run's counters up to the halt when the
  pipeline had started.
  """
  defexception code: "NC-E-INVARIANT",
               exit_code: 70,
               detail: "",
               op_index: nil,
               sequence_id: nil,
               violation: nil,
               report: nil

  @type t :: %__MODULE__{}

  @doc "The sysexits code of each stable error code."
  def exit_code_of("NC-OK"), do: 0
  def exit_code_of("NC-E-USAGE"), do: 64
  def exit_code_of(c) when c in ~w(NC-E-INPUT-TRUNCATED NC-E-INPUT-MISMATCH NC-E-SINK-SHORT NC-E-SAVEPOINT-INVALID), do: 65
  def exit_code_of("NC-E-INPUT-MISSING"), do: 66
  def exit_code_of("NC-E-IO"), do: 74

  def exit_code_of(c)
      when c in ~w(NC-E-SAVEPOINT-CONFIG NC-E-ABI-MISMATCH NC-E-PROFILE-MISMATCH NC-E-OWNERSHIP-OVERLAP NC-E-PARTITION),
      do: 78

  def exit_code_of(_), do: 70

  def new(code, detail, fields \\ []) do
    struct!(%__MODULE__{code: code, exit_code: exit_code_of(code), detail: detail}, fields)
  end

  @doc "`NC-E-IO` for a failed file operation on `what`."
  def io(what, reason), do: new("NC-E-IO", "#{what}: #{format_reason(reason)}")

  def format_reason(reason) when is_binary(reason), do: reason
  def format_reason(reason) when is_atom(reason), do: :file.format_error(reason) |> to_string()
  def format_reason(reason), do: inspect(reason)

  @impl true
  def message(%__MODULE__{} = e) do
    base = "#{e.code} (exit #{e.exit_code}): #{e.detail}"

    if e.op_index != nil and e.sequence_id != nil and e.violation != nil,
      do: base <> " [op_index #{e.op_index}, sequence_id #{e.sequence_id}, violation #{e.violation}]",
      else: base
  end
end

defmodule Nanocrick.RunReport do
  @moduledoc "This run's counters and stop reason (runtime-design §7)."
  defstruct records_in: 0,
            records_out: 0,
            records_dlq: 0,
            records_dropped: 0,
            records_control: 0,
            epochs_committed: 0,
            last_epoch: 0,
            stop: :error

  @type stop :: :end_of_input | :end_of_stream | :stop_at_epoch | :error
  @type t :: %__MODULE__{stop: stop()}
end
