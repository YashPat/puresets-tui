# PureSets

A minimalist gym tracker that counts weekly hard sets per muscle group.

## Language

**Tracker**:
Everything the user owns: their exercises, their logged sets and their preferences.
_Avoid_: store, state, model

**Target**:
The number of weekly sets the user aims to do for each tracked muscle.
_Avoid_: goal (the named preset a target comes from), quota

**Tracked muscle**:
A muscle that counts toward the target. Sets for an untracked muscle are still logged and totalled, but nobody judges them.
_Avoid_: enabled, active

**Standing**:
Where one muscle is in a week compared with the target: below it, on it, over it, or untracked.
_Avoid_: status, progress

**First week**:
The week the user chose a target and started tracking.

**Earliest week**:
The oldest week with any history, either the first week or the oldest week with logged sets, whichever is older. Users can't browse to a week before it, and growth and the heatmap start there.
_Avoid_: start week, first week (that is the onboarding week only)

**Growth level**:
A muscle's level, earned by hitting the target week after week starting from the earliest week.
_Avoid_: rank, streak
