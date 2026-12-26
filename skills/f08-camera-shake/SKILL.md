---
name: f08-camera-shake
description: "Add a faint handheld drift or a short, sharp shake on an impact. Use when 3D or tripod shots feel sterile, or when a hit, drop or punchline needs physical force."
---

# F08 · Camera shake

## Goal

Two separate things: life in a still shot, or weight in a hit. Never both at once.

## When to use it

- Drift: a locked-off or computer-made shot between handheld ones.
- Impact: a bass drop, a slam, a reveal, a comic hit.
- Not under text that must be read, and not on footage that already shakes.

## Look first

`listen` or `find_beats` to get the exact time of the hit. `look` at the clip's edges: a shake moves the picture, so there must be room to hide the edges.

## Steps

1. Choose the target. To shake everything, put the effect on recipe `adjustment_layer`, trimmed to the moment. To shake one picture, use its clip.
2. `effects.apply` with `camera_shake`, then set `amount`, `rotation`, `zoom` and `frequency` with `effects.setParam`.
3. For an impact, keyframe `amount`: full on the frame of the hit, then down to 0. The first frame is the strongest one.
4. For drift, use a low `frequency` and leave `amount` steady for the whole clip.
5. Enlarge the clip slightly with `motion` → `scale`, or use the effect's `zoom`, so no edge shows.
6. Add the low sound that belongs to the hit (F74) on the same frame. A shake without a sound feels like a fault.

## Starting values

| | Drift | Impact |
|---|---|---|
| `frequency` | 0.3 to 0.8 | 8 to 14 |
| `rotation` | 0 to 0.3 | 0.5 to 2 |
| Length | Whole shot | 0.2 to 0.5 s |
| Extra size | 2 to 3% | 4 to 8%, up to 18% for a very hard hit |
| How often, long-form | Any still shot that needs it | 1 or 2 in a chapter |
| How often, short-form | Rarely | 1 to 3 in a reel |

Begin `amount` at a low value, `look`, and raise it until the move reads at normal size.

## What separates good from poor

- An impact dies away. A shake that stops suddenly looks like a glitch.
- Captions stay still: put the shake below the caption track.
- `complexity` around 3 keeps it organic. One simple wave looks like a machine.
- Strong shaking and flashes can make some viewers feel ill. Keep them short.

## Check

`look` at the frame before the hit, the hit, and 3 moments after it. No empty edges, text readable, and the end back in its exact place.

## Limits today

You see single frames, so ask the person to play impact shakes once. The effect repeats the same way on every render.

## Done when

The hit lands on its exact frame, settles fully, and every frame is covered edge to edge.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
