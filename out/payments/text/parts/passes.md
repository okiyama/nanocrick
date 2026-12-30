**Wrong programs that pass every invariant.** Planted in a model, each gave wrong results on drawn streams, and no invariant said so, not even with the ingress at hand. Only a second program or a worked example finds them.

| Wrong program | What finds it |
|---|---|
| The highest number carries the mark | P20 |
| The fee of the month before is capped by its own minimum alone | P22, P28 |
| The whole payment is held | P1, P8, P16, P30 |
| An open hold is not owed | P31 |
| New money is credited before the old is taken back | P8 |

The last three are one gap: `held` is written once, from what was owed at one moment of a step, and VY4 takes it as it stands. Two more programs keep state beside the table. They are right until a process ends, and VY7 and VY8 say so only of a table written after that.
