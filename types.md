
x? = optional x
$x = x-handler script

- glyph: char, rgb
- color: string, rgb
- bitfield: [bit]
- fixfield: [fix]
- lightfield: [lighting]
- datafield<T>: [T]

- terrain-kind: id, glyph, passable(normal,swim,fly), clear(channels), cost(entry,exit), light?, diggable
    - $on-entry?, $on-exit?
- terrain: id
- fixture-kind: id, glyph, passable(normal), clear(channels), activatable, light?, hp, pv, susceptibilities/immunities
    - $on-activate?, $on-kick?, $on-entry?
- fixture: fixture-kind, fixture-state

- light: intensity, tint, channels/special

- ai-kind: id, script
- creature-kind: id, glyph, creature-spec
  - $on-...
- creature: id, creature-kind, glyph, creature-spec, creature-state, ai-kind, ai-instance, ai-state

- item-kind: id,
  - $on-...
- item: id, item-kind, item-state





